//! One step of a world.
//!
//! Each part of it is cut in blocks, which the threads take as they are free. The blocks' size never follows the count of threads, a block writes
//! what no other of its time reads or writes, and what several found is put together in the blocks' order: the result is that
//! of one thread, to the last bit.

use std::ops::Range;
use std::sync::Mutex;

use slime_math::{DQuat, DVec3, Mat3, Quat, Quaternion, Real, Vec3, Vector3};
use slime_tasks::{Priority, Team};

use crate::bearing::{Pressing, Struck};
use crate::body::{Surface, bounded_spin, bounded_velocity};
use crate::collide::{Chosen, Flat, Point, Whole, boxes, four_of};
use crate::colours::{Colours, NO_CONTACT};
use crate::contact::{Contact, Kind, Link, Touch};
use crate::crossing::Crossing;
use crate::faceted::Comparing;
use crate::footing::Footings;
use crate::joined::{Block, Patch, Several};
use crate::matter::Matter;
use crate::near::{Other, Placed, REACH, Search};
use crate::round::round;
use crate::solve::{
    BOUNCE_PASSES, Batch, Meeting, Moved, Moving, Pair, Prepared, SUB_STEPS, Side, Softness,
};
use crate::state::{Pose, State, Velocity};
use crate::walls::Walls;
use crate::wide::LANES;

/// How far, in metres, a point where two boxes touch may be from where they touched at the last step and be the same one.
pub(crate) const SAME_POINT: f32 = 0.02;

/// In how many parts a body makes its turn of a step, at most, and how far its axis wanders in each, in radians. One that wanders less than
/// `TURN_WHOLE` makes it at once; the others, in two parts at least.
const TURN_PARTS: f64 = 32.0;
const TURN_PART: f64 = 0.5;
const TURN_WHOLE: f64 = 0.05;

/// How many bodies or parts, and how many contacts, a thread takes at once: some microseconds of work. They never follow the count of threads.
pub(crate) const BLOCK: usize = 64;
const CONTACTS: usize = 32;

/// How many parts are worth one more thread: with fewer, the threads would wait for each other longer than they work.
const PARTS_A_THREAD: usize = 64;

/// On how many threads a step of bodies of so many parts in all runs, `most` at most.
fn threads_for(parts: usize, most: usize) -> usize {
    parts.div_ceil(PARTS_A_THREAD).min(most).max(1)
}

/// What a step works out and no other reads: kept only so that its memory is.
#[derive(Debug, Default)]
pub(crate) struct Scratch {
    search: Search,
    /// By rank of body, the axes of the bodies as the step begins, and the inverse of their inertia along the world's.
    axes: Vec<Mat3>,
    inverse_inertias: Vec<Mat3>,
    /// By rank of part.
    placed: Vec<Placed>,
    footings: Footings,
    crossing: Crossing,
    /// By contact of the state's, what is there if its shapes touch or are about to; then by footing.
    met: Vec<Option<Met>>,
    /// How the state's contacts are cut in blocks: those between the same two bodies are in one.
    blocks: Vec<Range<usize>>,
    /// By block, those of its contacts that are solved as one.
    patches: Vec<Vec<Patch>>,
    /// The contacts that are there: the rank of each in `met`.
    touching: Vec<u32>,
    /// By block of the state's contacts, how many of those before it are there.
    touching_before: Vec<usize>,
    /// What each is between.
    links: Vec<Link>,
    colours: Colours,
    batches: Vec<Batch>,
    moving: Moving,
    /// By rank of body, whether something touches it or is about to.
    met_something: Vec<bool>,
}

/// A contact whose shapes touch or are about to.
#[derive(Clone, Debug)]
pub(crate) struct Met {
    /// From the part to the other.
    pub normal: Vec3,
    /// Where they touch, and the push that begins each point.
    pub points: [Option<(Point, f32)>; 4],
    /// From the centre of the part to that of the other, as they touch.
    pub offset: Vec3,
    /// From the centre of mass of each one's body to its own centre.
    pub arms: [Vec3; 2],
    /// Of the two surfaces together.
    pub surface: Surface,
    /// The radius of what rolls, the smaller of two, 0 for boxes.
    pub radius: f32,
}

/// What the threads do at once in the sub-steps, one stage after the other. Each is cut in blocks that share no body.
#[derive(Clone, Debug)]
enum Stage {
    /// Moves the bodies by their speeds, or pulls them, or both in that order.
    Bodies { moves: bool, pulls: bool },
    /// Goes through these blocks of [`Colours`].
    Contacts(Work, Range<usize>),
}

/// What is done with a batch.
#[derive(Clone, Copy, Debug)]
enum Work {
    Repeat,
    Press,
    Bounce,
    EndBounce,
}

impl Scratch {
    /// Moves the bodies of `state` by one step, on so many threads at most.
    pub fn step(&mut self, state: &mut State, walls: &Walls, threads: usize) {
        let threads = threads_for(state.pieces.len(), threads);
        slime_tasks::team(Priority::Frame, threads, |team| {
            self.begin(team, state);
            self.search.update(team, state, walls, &self.placed);
            self.meet(team, state, walls);
            self.prepare(team, state);
            self.solve(team, state);
            self.keep(team, state);
            self.move_bodies(team, state);
            if !walls.grounds().is_empty() {
                self.crossing.end(team, state, walls);
            }
        });
    }

    /// Works out what a step reads of each body, then of each part.
    fn begin(&mut self, team: &Team, state: &State) {
        let count = state.poses.len();
        self.axes.resize(count, Mat3::IDENTITY);
        self.inverse_inertias.resize(count, Mat3::IDENTITY);
        self.moving.speeds.resize_with(count + 1, Pair::default);
        self.moving.ways.resize_with(count + 1, Pair::default);
        // The walls' own, which nothing writes afterwards.
        self.moving.speeds[count] = Pair::default();
        self.moving.ways[count] = Pair::default();
        let axes = self.axes.chunks_mut(BLOCK);
        let inertias = self.inverse_inertias.chunks_mut(BLOCK);
        let speeds = self.moving.speeds[..count].chunks_mut(BLOCK);
        let ways = self.moving.ways[..count].chunks_mut(BLOCK);
        let blocks = axes.zip(inertias).zip(speeds.zip(ways)).enumerate();
        team.map(blocks, |(block, ((axes, inertias), (speeds, ways)))| {
            for (place, rank) in (block * BLOCK..).take(axes.len()).enumerate() {
                let velocity = &state.velocities[rank];
                axes[place] = Mat3::from_quat(state.poses[rank].rotation);
                let matter = &state.matters[rank];
                inertias[place] = if matter.own.is_none() {
                    matter.inverse_inertia(&axes[place])
                } else {
                    let own = matter.own_rotation(state.poses[rank].rotation.as_dquat());
                    matter.inverse_inertia(&Mat3::from_quat(own.as_quat()))
                };
                speeds[place] = Pair::new(velocity.linear.as_vec3(), velocity.angular);
                ways[place] = Pair::default();
            }
        });
        self.placed.resize(state.pieces.len(), Placed::default());
        let (axes, seconds) = (&self.axes, state.duration as f32);
        let blocks = self.placed.chunks_mut(BLOCK);
        team.map(
            blocks.zip(state.pieces.chunks(BLOCK)),
            |(placed, pieces)| {
                for (placed, piece) in placed.iter_mut().zip(pieces) {
                    *placed = Placed::new(piece, state, axes, seconds);
                }
            },
        );
    }

    /// Finds where the shapes near each other touch.
    fn meet(&mut self, team: &Team, state: &mut State, walls: &Walls) {
        let mut contacts = std::mem::take(&mut state.contacts);
        cut(&contacts, state, &mut self.blocks);
        self.met.resize(contacts.len(), None);
        let found = team.map(
            blocks(&mut contacts, &self.blocks)
                .into_iter()
                .zip(blocks(&mut self.met, &self.blocks)),
            |(contacts, met)| {
                let block = Block {
                    contacts,
                    met,
                    placed: &self.placed,
                };
                meet_block(block, state, walls, &self.inverse_inertias)
            },
        );
        state.contacts = contacts;

        self.patches.clear();
        self.touching.clear();
        self.touching_before.clear();
        self.links.clear();
        self.met_something.clear();
        self.met_something.resize(state.poses.len(), false);
        for (block, (links, patches)) in self.blocks.iter().zip(found) {
            self.patches.push(patches);
            self.touching_before.push(self.touching.len());
            for (rank, link) in links {
                self.touching.push(block.start as u32 + rank);
                self.links.push(link);
                self.met_something[link.body as usize] = true;
                if let Some(other) = link.other {
                    self.met_something[other as usize] = true;
                }
            }
        }
        self.stand(team, state, walls);
        self.colours.group(&self.links, state.poses.len());
    }

    /// Finds where the bodies stand on grounds, and adds it after the contacts.
    fn stand(&mut self, team: &Team, state: &mut State, walls: &Walls) {
        if walls.grounds().is_empty() {
            state.footings.clear();
            return;
        }
        let found = self
            .footings
            .find(team, state, walls, &self.placed, &self.inverse_inertias);
        state.footings.clear();
        self.crossing.begin(state);
        for found in found {
            self.crossing.clear.extend(found.clear);
            state.footings.extend(found.footings);
            for (link, met) in found.links.into_iter().zip(found.met) {
                self.touching.push(self.met.len() as u32);
                self.met.push(met);
                self.links.push(link);
                self.met_something[link.body as usize] = true;
            }
        }
    }

    /// Fills the batches with what the contacts are as the step begins.
    fn prepare(&mut self, team: &Team, state: &State) {
        let walls = state.poses.len() as u32;
        self.batches
            .resize_with(self.colours.groups.len(), Batch::default);
        let on_walls = self.colours.between_bodies;
        let blocks = blocks(&mut self.batches, &self.colours.blocks);
        let groups = self.colours.blocks.iter().zip(blocks);
        let (touching, links, met) = (&self.touching, &self.links, &self.met);
        let (speeds, inverse_inertias) = (&self.moving.speeds, &self.inverse_inertias);
        let side = |rank: u32| {
            let (linear, angular) = speeds[rank as usize].vectors();
            Side {
                rank,
                inverse_mass: state.matters[rank as usize].inverse_mass,
                inverse_inertia: inverse_inertias[rank as usize],
                turns_most: state.matters[rank as usize].turns_most(),
                linear,
                angular,
            }
        };
        let contact_of = |rank: usize| match state.contacts.get(rank) {
            Some(contact) => contact,
            None => &state.footings[rank - state.contacts.len()].contact,
        };
        team.map(groups, |(ranks, batches)| {
            for (rank, batch) in ranks.clone().zip(batches) {
                *batch = Batch::new(walls, self.colours.kinds[rank]);
                for (lane, &place) in self.colours.groups[rank].iter().enumerate() {
                    if place == NO_CONTACT {
                        continue;
                    }
                    let rank_met = touching[place as usize] as usize;
                    let contact = contact_of(rank_met);
                    let Link { body, other, .. } = links[place as usize];
                    let met = met[rank_met].as_ref().expect("a contact that is there");
                    let wall = || Side {
                        rank: walls,
                        inverse_mass: 0.0,
                        inverse_inertia: Mat3::ZERO,
                        turns_most: 0.0,
                        linear: Vec3::ZERO,
                        angular: Vec3::ZERO,
                    };
                    // From the bodies' centres of mass, where the points are from those of the parts.
                    let [arm, other_arm] = met.arms;
                    let mut points = [const { None }; 4];
                    for (point, met_there) in points.iter_mut().zip(&met.points) {
                        if let Some((Point { at, gap }, push)) = *met_there {
                            // An arm of nothing is of −0, which changes no bit of what it is added to.
                            *point = Some(Meeting {
                                arms: [at + arm, at - met.offset + other_arm],
                                gap,
                                push,
                            });
                        }
                    }
                    batch.set(
                        lane,
                        &Prepared {
                            sides: [side(body), other.map_or_else(wall, side)],
                            offset: farther(met.offset, arm - other_arm),
                            normal: met.normal,
                            points,
                            friction: met.surface.friction,
                            restitution: met.surface.restitution,
                            rolling: met.surface.rolling * met.radius,
                            // Two bodies are pulled alike.
                            closing: if rank >= on_walls {
                                state.pull.dot(met.normal)
                            } else {
                                0.0
                            },
                            hold: contact.hold,
                            usual: contact.usual,
                            held: contact.rolling,
                        },
                    );
                }
            }
        });
    }

    /// Works out the speeds that the contacts leave to the bodies, and how far they move meanwhile.
    fn solve(&mut self, team: &Team, state: &State) {
        if self.batches.is_empty() {
            return;
        }
        let seconds = state.duration as f32 / SUB_STEPS as f32;
        let (pull, softness) = (state.pull * seconds, Softness::new(seconds));
        let stages = self.stages();
        let bodies = state.poses.len();
        let counts: Vec<usize> = stages
            .iter()
            .map(|stage| match stage {
                Stage::Bodies { .. } => bodies.div_ceil(BLOCK),
                Stage::Contacts(_, blocks) => blocks.len(),
            })
            .collect();
        // One thread at a time has a block: none waits for these locks.
        let blocks: Vec<_> = blocks(&mut self.batches, &self.colours.blocks)
            .into_iter()
            .map(Mutex::new)
            .collect();
        let (moving, met_something) = (&self.moving, &self.met_something);
        team.rounds(&counts, |stage, block| match &stages[stage] {
            &Stage::Bodies { moves, pulls } => {
                for rank in (block * BLOCK..bodies).take(BLOCK) {
                    if met_something[rank] {
                        moving.advance(rank, moves.then_some(seconds), pulls.then_some(pull));
                    }
                }
            }
            Stage::Contacts(work, range) => {
                let mut batches = blocks[range.start + block]
                    .lock()
                    .expect("no thread panicked with it");
                for batch in batches.iter_mut() {
                    match work {
                        Work::Repeat => batch.repeat(&moving.speeds),
                        Work::Press => batch.press(moving, softness, seconds),
                        Work::Bounce if batch.bounces => batch.bounce(&moving.speeds),
                        Work::EndBounce if batch.bounces => batch.end_bounce(),
                        Work::Bounce | Work::EndBounce => {}
                    }
                }
            }
        });
    }

    /// All that the sub-steps do, in order.
    fn stages(&self) -> Vec<Stage> {
        let bounces = self.batches.iter().any(|batch| batch.bounces);
        let rounds = &self.colours.rounds;
        let mut stages = vec![Stage::Bodies {
            moves: false,
            pulls: true,
        }];
        let all = |stages: &mut Vec<Stage>, work: Work| {
            stages.extend(
                rounds
                    .iter()
                    .map(|round| Stage::Contacts(work, round.clone())),
            );
        };
        for sub_step in 1..=SUB_STEPS {
            all(&mut stages, Work::Repeat);
            all(&mut stages, Work::Press);
            // The pull of the next sub-step, at once if nothing comes between.
            let pulls = sub_step < SUB_STEPS;
            stages.push(Stage::Bodies {
                moves: true,
                pulls: pulls && !bounces,
            });
            if bounces {
                for _ in 0..BOUNCE_PASSES {
                    all(&mut stages, Work::Bounce);
                }
                stages.push(Stage::Contacts(
                    Work::EndBounce,
                    0..self.colours.blocks.len(),
                ));
                if pulls {
                    stages.push(Stage::Bodies {
                        moves: false,
                        pulls,
                    });
                }
            }
        }
        stages
    }

    /// Writes in the contacts what held them.
    fn keep(&mut self, team: &Team, state: &mut State) {
        let contacts = blocks(&mut state.contacts, &self.blocks).into_iter();
        let met = blocks(&mut self.met, &self.blocks).into_iter();
        let its = self.patches.iter().zip(&self.touching_before);
        let (parts, placed) = (&state.parts, &self.placed);
        let part_of = |contact: &Contact| parts.rank(contact.part);
        let keep_one = |contact: &mut Contact, met: &Met, place: u32| {
            let kept = self.batches[place as usize / LANES].kept(place as usize % LANES);
            let to_part = placed[part_of(contact)].shape.axes.transpose();
            contact.touches = [0, 1, 2, 3].map(|rank| {
                met.points[rank].map_or(Touch::default(), |(point, _)| {
                    Touch::new(to_part * point.at, kept.pushes[rank])
                })
            });
            contact.rolling = kept.rolling;
            contact.hold = kept.hold;
            contact.usual = contact.usual.after(kept.hold);
        };
        team.map(contacts.zip(met).zip(its), |((contacts, met), its)| {
            let (patches, &before) = its;
            // Each that is there has a place, in their order.
            let mut places = self.colours.places[before..].iter();
            for (contact, met) in contacts.iter_mut().zip(&*met) {
                let Some(met) = met else {
                    continue;
                };
                let Some(&place) = places.next() else {
                    break;
                };
                keep_one(contact, met, place);
            }
            for patch in patches {
                patch.share(contacts, met, placed, part_of);
            }
        });
        // The footings are all there, after the contacts that are.
        let before = self.touching.len() - state.footings.len();
        let footings = state.footings.chunks_mut(BLOCK);
        let places = self.colours.places[before..].chunks(BLOCK);
        let met = self.met[state.contacts.len()..].chunks(BLOCK);
        team.map(
            footings.zip(places).zip(met),
            |((footings, places), met)| {
                for ((footing, &place), met) in footings.iter_mut().zip(places).zip(met) {
                    if let Some(met) = met {
                        keep_one(&mut footing.contact, met, place);
                    }
                }
            },
        );
    }

    /// Moves the bodies: those that met something by what the contacts left them, the others along their parabola.
    fn move_bodies(&self, team: &Team, state: &mut State) {
        let (seconds, pull) = (state.duration, state.pull.as_dvec3());
        let matters = &state.matters;
        let blocks = state
            .poses
            .chunks_mut(BLOCK)
            .zip(state.velocities.chunks_mut(BLOCK))
            .enumerate();
        team.map(blocks, |(block, (poses, velocities))| {
            let bodies = poses.iter_mut().zip(velocities);
            for (rank, (pose, velocity)) in (block * BLOCK..).zip(bodies) {
                let held = self.met_something[rank].then(|| self.moving.of(rank));
                move_body(pose, velocity, &matters[rank], held, pull, seconds);
            }
        });
    }
}

/// Cuts these in blocks, which hold them all, in order.
fn blocks<'a, T>(mut all: &'a mut [T], blocks: &[Range<usize>]) -> Vec<&'a mut [T]> {
    let cut = blocks.iter().map(|block| {
        all.split_off_mut(..block.len())
            .expect("as many as the blocks hold")
    });
    cut.collect()
}

/// Cuts the contacts in blocks of [`CONTACTS`], and more where the last ones are between the same two bodies.
fn cut(contacts: &[Contact], state: &State, blocks: &mut Vec<Range<usize>>) {
    blocks.clear();
    let mut start = 0;
    while start < contacts.len() {
        let mut end = (start + CONTACTS).min(contacts.len());
        while end < contacts.len()
            && state
                .name(&contacts[end])
                .is_beside(state.name(&contacts[end - 1]))
        {
            end += 1;
        }
        blocks.push(start..end);
        start = end;
    }
}

/// Finds where the shapes of these contacts touch: the ranks in the block of those that are there, in order, each with what it is between, then those
/// that are solved as one.
fn meet_block(
    mut block: Block,
    state: &State,
    walls: &Walls,
    inverse_inertias: &[Mat3],
) -> (Vec<(u32, Link)>, Vec<Patch>) {
    let mut links = Vec::with_capacity(block.contacts.len());
    let mut patches = Vec::new();
    let mut several = Several::default();
    let mut any_several = false;
    // One for all, so that their memory is kept.
    let (mut flat, mut comparing) = (Flat::default(), Comparing::default());
    for rank in 0..block.contacts.len() {
        let contact = &mut block.contacts[rank];
        let part = state.parts.rank(contact.part);
        let here = &block.placed[part];
        let other = Other::of(contact, here, state, walls, block.placed);
        let its = &state.pieces[part].part;
        let surface = its.surface.meet(&other.surface);
        let whole = Whole {
            turned: &here.shape,
            solid: its.shape.solid(),
        };
        let reach = reach(state, here, &other);
        let link = Link {
            body: here.body,
            other: other.placed.map(|other| other.body),
            kind: Kind::of(&here.shape, &other.shape),
        };
        block.met[rank] = None;
        let mut touch = |flat: &mut Flat| match (whole.solid, other.solid) {
            (None, None) => boxes(&here.shape, &other.shape, other.offset, reach, flat),
            _ => comparing.touch(whole, other.whole(), other.offset, reach, flat),
        };
        let met = if link.kind != Kind::Flat {
            Met::round(contact, (here, whole), &other, state, reach, surface)
        } else if touch(&mut flat) {
            let wall = contact.wall();
            let is_hull = whole.solid.is_some() || other.solid.is_some();
            let pressing = is_hull.then(|| Pressing {
                bodies: [
                    Struck::body(state, here.body as usize, inverse_inertias, here.arm),
                    other.placed.map_or(Struck::wall(), |placed| {
                        let arm = placed.arm - other.offset;
                        Struck::body(state, placed.body as usize, inverse_inertias, arm)
                    }),
                ],
                seconds: state.duration as f32,
                reach,
            });
            if !here.alone || other.placed.is_some_and(|other| !other.alone) {
                if several.are_others(&link, wall) {
                    several.join(&mut block, &mut links, &mut patches);
                }
                several.add(
                    (rank, part),
                    (link, wall),
                    (here, whole),
                    &other,
                    &flat,
                    (surface, pressing),
                );
                any_several = true;
                continue;
            }
            Met::flat(
                contact,
                &here.shape.axes,
                (flat.normal, flat.points(), pressing.as_ref()),
                other.offset,
                [here.arm, other.arm()],
                surface,
            )
        } else {
            None
        };
        if met.is_some() {
            block.met[rank] = met;
            links.push((rank as u32, link));
        } else {
            // What pressed them is over.
            *contact = Contact::new(contact.part, contact.other);
        }
    }
    if any_several {
        several.join(&mut block, &mut links, &mut patches);
        links.sort_unstable_by_key(|(rank, _)| *rank);
    }
    (links, patches)
}

/// `at`, and `by` more. To add nothing would turn a −0 into 0.
pub(crate) fn farther(at: Vec3, by: Vec3) -> Vec3 {
    if by == Vec3::ZERO { at } else { at + by }
}

/// Moves a body by one step: by what the contacts left it, its speeds and its way, if it met something; along its parabola otherwise.
fn move_body(
    pose: &mut Pose,
    velocity: &mut Velocity,
    matter: &Matter,
    held: Option<Moved>,
    pull: DVec3,
    seconds: f64,
) {
    let way = if let Some(mut held) = held {
        if !held.is_finite() {
            // A tonne thrown at 100 km/s on a speck: the pushes are past what an `f32` holds. The body stops where it is.
            held = Moved::default();
        }
        velocity.linear = held.linear.as_dvec3();
        let before = pose.rotation;
        pose.rotation = turned(before, held.turn);
        velocity.angular = spin_held(before, pose.rotation, held.angular, matter, seconds);
        held.way.as_dvec3()
    } else {
        let way = velocity.linear * seconds + pull * (0.5 * seconds * seconds);
        velocity.linear += pull * seconds;
        spin_freely(pose, &mut velocity.angular, matter, seconds);
        way
    };
    pose.advance(way);
    velocity.linear = bounded_velocity(velocity.linear);
    velocity.angular = bounded_spin(velocity.angular);
}

impl Met {
    /// What two flat shapes meet by, that touch at these points along this normal, if any of these holds them. The part has these axes.
    pub fn flat(
        contact: &Contact,
        axes: &Mat3,
        (normal, points, pressing): (Vec3, &[Point], Option<&Pressing>),
        offset: Vec3,
        arms: [Vec3; 2],
        surface: Surface,
    ) -> Option<Self> {
        let before = || {
            let place = |touch: Touch| touch.touched.then(|| *axes * touch.at);
            contact.touches.map(place)
        };
        let chosen = match pressing {
            Some(pressing) => pressing.hold(points, before().into_iter().flatten(), normal, axes),
            None => four_of(points, before, normal),
        };
        if chosen.ranks().is_empty() {
            return None;
        }
        let again = again(&contact.touches, points, &chosen, axes);
        Some(Self {
            normal,
            points: pushed(points, &again),
            offset,
            arms,
            surface,
            radius: 0.0,
        })
    }

    /// Where two shapes touch or are about to, one of which is round, if they are.
    fn round(
        contact: &Contact,
        (here, whole): (&Placed, Whole),
        other: &Other,
        state: &State,
        reach: f32,
        surface: Surface,
    ) -> Option<Self> {
        let (first, second) = (&here.shape, &other.shape);
        let way = -(closing(state, here, other) * state.duration).as_vec3();
        // The bodies' spins take the two parts along too.
        let way = farther(way, other.placed.map_or(Vec3::ZERO, |other| other.way));
        let way = farther(way, -here.way);
        let round = round(whole, other.whole(), other.offset, way, reach)?;
        let mut points = [None; 4];
        for (rank, point) in round.points.into_iter().enumerate() {
            points[rank] = point.map(|point| (point, contact.touches[rank].push));
        }
        let radius = if first.radius == 0.0 || (0.0 < second.radius && second.radius < first.radius)
        {
            second.radius
        } else {
            first.radius
        };
        Some(Self {
            normal: round.normal,
            points,
            offset: if other.arm() == Vec3::ZERO {
                round.offset
            } else {
                round.offset + round.aside
            },
            arms: [here.arm, other.arm()],
            surface,
            radius,
        })
    }
}

/// How fast the body of a part comes to that of the other of its contacts.
fn closing(state: &State, here: &Placed, other: &Other) -> DVec3 {
    let velocity = state.velocities[here.body as usize].linear;
    match other.placed {
        Some(other) => velocity - state.velocities[other.body as usize].linear,
        None => velocity,
    }
}

/// How far apart two shapes may be and still touch within the step.
fn reach(state: &State, here: &Placed, other: &Other) -> f32 {
    let turns = here.turn + other.placed.map_or(0.0, |other| other.turn);
    reach_of(state, closing(state, here, other), turns)
}

/// As [`reach`], for two that come so fast to each other, and that their spins take so far.
pub(crate) fn reach_of(state: &State, closing: DVec3, turns: f32) -> f32 {
    let seconds = state.duration as f32;
    let fall = state.pull.length() * seconds * seconds;
    REACH + closing.as_vec3().length() * seconds + fall + turns
}

/// By place in a contact, the rank of its point among those found, and the push that it begins with.
type Again = [Option<(usize, f32)>; 4];

/// Those points of `all`, each with its push.
fn pushed(all: &[Point], again: &Again) -> [Option<(Point, f32)>; 4] {
    let mut points = [None; 4];
    for (point, again) in points.iter_mut().zip(again) {
        if let Some((rank, push)) = *again {
            *point = Some((all[rank], push));
        }
    }
    points
}

/// The ranks of the points `chosen`, each with the push that it begins with: that of the nearest point of the last step, given once.
///
/// Each also takes the place of the one that it was. The points are pushed one after the other, and a pile shakes when their order
/// changes from one step to the next.
fn again(touches: &[Touch; 4], all: &[Point], chosen: &Chosen<4>, axes: &Mat3) -> Again {
    let mut points = [None; 4];
    // Those that were not there, which take what places are left.
    let (mut others, mut new) = ([0; 4], 0);
    let to_part = axes.transpose();
    for &point in chosen.ranks() {
        let at = to_part * all[point].at;
        let mut nearest = SAME_POINT * SAME_POINT;
        let mut found = None;
        for (rank, touch) in touches.iter().enumerate() {
            let distance = touch.at.distance_squared(at);
            if distance < nearest && touch.touched && points[rank].is_none() {
                nearest = distance;
                found = Some(rank);
            }
        }
        if let Some(rank) = found {
            points[rank] = Some((point, touches[rank].push));
        } else {
            others[new] = point;
            new += 1;
        }
    }
    // There are four places for four points at most.
    let free = points.iter_mut().filter(|point| point.is_none());
    for (free, &other) in free.zip(&others[..new]) {
        *free = Some((other, 0.0));
    }
    points
}

/// `rotation`, then the turn around a vector by its length.
fn turned<T: Real>(rotation: Quaternion<T>, turn: Vector3<T>) -> Quaternion<T> {
    (Quaternion::from_scaled_axis(turn) * rotation).normalize()
}

/// How a body that no torque turns goes on turning, by itself.
struct Turning {
    /// The turn, along the body's own axes, that is not around its angular momentum.
    own: DQuat,
    /// Its angular momentum along its axes, as the time begins.
    momentum: DVec3,
    /// How hard it is to turn around its middle axis.
    middle: f64,
    inertia: DVec3,
}

impl Turning {
    /// For a body that spins so, along its own axes, during `seconds`.
    ///
    /// The energy is parted in three, whose motions are each known exactly: a turn around the angular momentum, as if the body were as hard to
    /// turn around every axis as around its middle one, and one around each of the two others for what these differ by. They are made one
    /// after the other, the first of the last two in two halves (Dullweber, Leimkuhler and McLachlan, "Symplectic splitting methods for
    /// rigid body molecular dynamics", 1997). The momentum is kept, and the energy does not run away, up to some 30 radians
    /// a step. A turn made with one
    /// spin for the whole step, and the spin worked out again from the momentum, throws a long beam away: its thin axis is hundreds of times
    /// easier to turn around, and multiplies the least error.
    fn new(matter: &Matter, spin: DVec3, seconds: f64) -> Self {
        let inertia = matter.inertia.as_dvec3();
        let momentum = spin * inertia;
        let [x, y, z] = inertia.to_array();
        // The two axes other than the middle one, each with the turn around it.
        type Around = fn(f64) -> DQuat;
        let along_x: (DVec3, Around) = (DVec3::X, DQuat::from_rotation_x);
        let along_y: (DVec3, Around) = (DVec3::Y, DQuat::from_rotation_y);
        let along_z: (DVec3, Around) = (DVec3::Z, DQuat::from_rotation_z);
        let (one, other, middle) = if (x - y) * (y - z) >= 0.0 {
            (along_x, along_z, y)
        } else if (y - x) * (x - z) >= 0.0 {
            (along_y, along_z, x)
        } else {
            (along_x, along_y, z)
        };
        let rate = |axis: DVec3| 1.0 / inertia.dot(axis) - 1.0 / middle;
        let (rate_one, rate_other) = (rate(one.0), rate(other.0));
        // How fast the axis leaves the middle one. It follows from the momentum, which stays: with a count of parts that changed from step to
        // step, the energy would drift.
        let wandering = momentum.length() * (rate_one * rate_other).abs().sqrt();
        let wandering = wandering * seconds;
        let parts = if wandering <= TURN_WHOLE {
            1.0
        } else {
            (wandering / TURN_PART).ceil().clamp(2.0, TURN_PARTS)
        };
        let part = seconds / parts;
        let mut own = DQuat::IDENTITY;
        for _ in 0..parts as usize {
            for ((axis, around), by) in [
                (one, 0.5 * part * rate_one),
                (other, part * rate_other),
                (one, 0.5 * part * rate_one),
            ] {
                let along = (own.inverse() * momentum).dot(axis);
                own = own * around(along * by);
            }
        }
        Self {
            own: own.normalize(),
            momentum,
            middle,
            inertia,
        }
    }

    /// The spin that it ends with, along its own axes.
    fn spin(&self) -> DVec3 {
        self.own.inverse() * self.momentum / self.inertia
    }
}

/// Turns a body that nothing touches: its angular momentum stays, and the axis of what is not a cube wanders around it. In `f64`: the
/// roundings of an `f32` go one way, and would take a thousandth of the momentum in a minute.
fn spin_freely(pose: &mut Pose, angular: &mut Vec3, matter: &Matter, seconds: f64) {
    if *angular == Vec3::ZERO {
        return;
    }
    let (rotation, spin) = (pose.rotation.as_dquat().normalize(), angular.as_dvec3());
    if matter.turns_alike() {
        pose.rotation = turned(rotation, spin * seconds).as_quat();
        return;
    }
    let own = matter.own_rotation(rotation);
    let turning = Turning::new(matter, own.inverse() * spin, seconds);
    let around = own * turning.momentum * (seconds / turning.middle);
    let after = (turned(own, around) * turning.own).normalize();
    pose.rotation = matter.body_rotation(after).as_quat();
    *angular = (after * turning.spin()).as_vec3();
}

/// The spin of a body that something touches, once it turned from `before` to `after` spinning so: along its own axes, it changes as if
/// it were alone, which keeps its energy and how much angular momentum it has. What touches it already turned it otherwise, in the sub-steps.
fn spin_held(before: Quat, after: Quat, angular: Vec3, matter: &Matter, seconds: f64) -> Vec3 {
    if angular == Vec3::ZERO || matter.turns_alike() {
        return angular;
    }
    let [before, after] = [before, after].map(|rotation| matter.own_rotation(rotation.as_dquat()));
    let spin = before.inverse() * angular.as_dvec3();
    (after * Turning::new(matter, spin, seconds).spin()).as_vec3()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Body, Part, Wall};
    use crate::ground::Ground;
    use crate::shape::Shape;
    use crate::triangles::Triangles;

    #[test]
    fn a_large_world_takes_every_thread_and_a_small_one_the_callers_alone() {
        let threads = |parts| threads_for(parts, 8);
        assert_eq!([0, 1, 64, 65, 2_000].map(threads), [1, 1, 1, 2, 8]);
        assert_eq!(threads_for(2_000, 0), 1);
    }

    #[test]
    fn contacts_solved_as_one_share_its_points_and_what_holds_it() {
        let wall = Wall {
            position: DVec3::NEG_Y,
            rotation: Quat::IDENTITY,
            shape: Shape::Box {
                half_size: Vec3::new(50.0, 1.0, 50.0),
            },
            surface: Surface::default(),
            ..Wall::default()
        };
        let walls = Walls::new([wall]).expect("a floor");
        // A beam cut in three, which comes down by one end: its middle bears it with that end, then only its two ends do.
        let parts = [-1.0, 0.0, 1.0].map(|x| Part {
            position: Vec3::new(x, 0.25, 0.0),
            shape: Shape::Box {
                half_size: Vec3::new(0.5, 0.25, 0.25),
            },
            mass: 10.0,
            ..Part::default()
        });
        let mut body = Body {
            position: DVec3::Y * 0.16,
            rotation: Quat::from_rotation_z(0.1),
            linear_velocity: DVec3::Z * 8.0,
            ..Body::default()
        };
        let mut state = State::new(Vec3::Y * -10.0, 1.0 / 60.0);
        state.add(&body, &parts).expect("a beam");
        let mut scratch = Scratch::default();
        for _ in 0..60 {
            scratch.step(&mut state, &walls, 1);
            let touches = state.contacts.iter().flat_map(|contact| contact.touches);
            assert!(touches.filter(|touch| touch.touched).count() <= 4);
        }
        let usual = |state: &State| {
            let usual = state.contacts.iter().map(|contact| contact.usual.friction);
            usual.fold(Vec3::ZERO, |all, one| all + one).length()
        };
        let held = usual(&state);
        assert!(held > 0.1, "it slides: {held}");
        // It leaves the floor, slowly: what usually holds goes as slowly.
        body = Body {
            linear_velocity: DVec3::Y * 0.5,
            ..state.body(0)
        };
        state.set(0, &body, &body);
        scratch.step(&mut state, &walls, 1);
        assert!(usual(&state) > 0.5 * held, "{} of {held}", usual(&state));
    }

    #[test]
    fn the_hash_sees_all_that_a_ground_holds_by() {
        let heights = Triangles::from_heights(2, 10.0, &[0.0; 4]).expect("a square");
        let ground = Ground {
            position: DVec3::new(-5.0, 0.0, -5.0),
            ..heights.into()
        };
        let none = Walls::new([]).expect("no wall");
        let walls = none.with_grounds([ground]).expect("a level ground");
        let body = Body {
            position: DVec3::Y * 0.499,
            ..Body::default()
        };
        let changes: [fn(&mut State); 4] = [
            |_| (),
            |state| state.footings[0].normal = Vec3::X,
            |state| state.footings[0].contact.touches[0].push += 1.0,
            |state| state.footings.clear(),
        ];
        let mut hashes = changes.map(|change| {
            let mut state = State::new(Vec3::Y * -10.0, 1.0 / 60.0);
            state.add(&body, &[Part::default()]).expect("a crate");
            Scratch::default().step(&mut state, &walls, 1);
            assert_eq!(state.footings.len(), 1, "it stands on the ground");
            change(&mut state);
            state.hash()
        });
        hashes.sort_unstable();
        assert!(hashes.windows(2).all(|two| two[0] != two[1]), "{hashes:?}");
    }

    #[test]
    fn a_part_is_held_along_sixteen_directions_at_most() {
        // Spikes, each of another height: a crate that is in them touches the sides of some four hundred.
        let heights: Vec<f32> = (0..33 * 33)
            .map(|rank: u64| (rank * rank * 7919 % 1009) as f32 * 1e-4)
            .collect();
        let ground = Ground {
            position: DVec3::new(-0.8, 0.0, -0.8),
            ..Triangles::from_heights(33, 0.05, &heights)
                .expect("spikes")
                .into()
        };
        let none = Walls::new([]).expect("no wall");
        let walls = none.with_grounds([ground]).expect("a ground of spikes");
        let mut state = State::new(Vec3::Y * -10.0, 1.0 / 60.0);
        let body = Body {
            position: DVec3::Y * 0.5,
            ..Body::default()
        };
        state.add(&body, &[Part::default()]).expect("a crate");
        Scratch::default().step(&mut state, &walls, 1);
        // One that four points do not hold is two footings.
        let mut directions: Vec<_> = state.footings.iter().map(|one| one.normal).collect();
        directions.dedup();
        assert_eq!(directions.len(), 16);
    }

    /// Two crates side by side in one body, a little pushed aside, once they rest on ground that rises by as little as counts as level under the second; then the footing
    /// that holds them, changed so; then how they go after a step.
    fn go_on(change: fn(&mut State)) -> (DVec3, Vec3) {
        let heights = [0.0, 0.0, 0.015].repeat(3);
        let heights = Triangles::from_heights(3, 5.0, &heights).expect("a bent square");
        let ground = Ground {
            position: DVec3::new(-5.0, 0.0, -5.0),
            ..heights.into()
        };
        let none = Walls::new([]).expect("no wall");
        let walls = none.with_grounds([ground]).expect("a bent ground");
        let mut state = State::new(Vec3::new(2.0, -10.0, 0.0), 1.0 / 60.0);
        let body = Body {
            position: DVec3::Y * 0.5,
            ..Body::default()
        };
        let parts = [-1.0, 1.0].map(|x| Part {
            position: Vec3::X * x,
            ..Part::default()
        });
        state.add(&body, &parts).expect("two crates");
        let mut scratch = Scratch::default();
        for _ in 0..60 {
            scratch.step(&mut state, &walls, 1);
        }
        assert_eq!(state.footings.len(), 1, "one floor");
        change(&mut state);
        scratch.step(&mut state, &walls, 1);
        let after = state.velocities[0];
        (after.linear, after.angular)
    }

    #[test]
    fn a_footing_goes_on_whichever_part_it_is_told_from() {
        let (linear, angular) = go_on(|_| ());
        let off = |change| {
            let (its, others) = go_on(change);
            (its - linear).length() as f32 + (others - angular).length()
        };
        let from_the_other = off(|state| {
            let contact = &mut state.footings[0].contact;
            contact.part = state.parts.slot(1);
            for touch in &mut contact.touches {
                touch.at -= Vec3::X * 2.0;
            }
        });
        // That of the ground under the second crate, which is one with that under the first.
        let along_the_other =
            off(|state| state.footings[0].normal = Vec3::new(-0.003, 1.0, 0.0).normalize());
        let lost = off(|state| state.footings.clear());
        assert!(
            from_the_other < 0.1 * lost && along_the_other < 0.1 * lost,
            "{from_the_other}, {along_the_other}, {lost} without any"
        );
    }
}
