//! The order of all that reaches the GPU: the numbers of the submissions, the states and the writes
//! that each takes, and when what was dropped can be destroyed.

use std::collections::{BTreeSet, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::Handles;
use super::staging::{Place, Staging};
use super::states::{Barrier, Recorded, States, Use};
use super::writes::{Blank, Command, Copied, Writes};

/// The number of a submission: each is higher than those before it, and the fence of the driver
/// reads the number of the last that ended. A type of its own, to which a second queue adds its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Number(pub(crate) u64);

/// The device is lost: nothing more is submitted, and nothing that it held is to be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lost;

/// The last submission that ended. Reads the fence, then asks whether the device is lost, never the
/// other way round: the fence of a device that Direct3D 12 removed reads as the highest number, so that
/// all would seem ended.
///
/// # Errors
///
/// [`Lost`] if the device is lost: the caller [says so](Submissions::lose).
pub(crate) fn ended(
    fence: impl FnOnce() -> u64,
    is_lost: impl FnOnce() -> bool,
) -> Result<Number, Lost> {
    let ended = Number(fence());
    if is_lost() { Err(Lost) } else { Ok(ended) }
}

/// Whether the caller must submit the writes waiting, by a recording of its own that holds nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub(crate) enum Next {
    /// They can wait for the next submission.
    Wait,
    /// They are many: a program that only loads would otherwise pile them up.
    Submit,
}

/// The queue, for the one thread that is in it: nobody else submits, shows a window's image or waits for all
/// the work until this is dropped. What takes it, as [`Submissions::lose`], is not to be called meanwhile.
#[derive(Debug)]
#[must_use]
pub(crate) struct Alone<'a>(#[expect(dead_code, reason = "held, never read")] MutexGuard<'a, ()>);

/// How much waits, and in what.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sizes {
    /// A chunk of the memory that small writes share.
    pub(crate) chunk: u64,
    /// The bytes written, zeros included, or dropped since the first write, past which the writes no
    /// longer wait.
    pub(crate) waiting: u64,
}

impl Default for Sizes {
    fn default() -> Self {
        Self {
            chunk: 1 << 20,
            waiting: 16 << 20,
        }
    }
}

/// What the GPU no longer uses, to destroy at once, outside any lock.
#[derive(Debug)]
pub(crate) struct Released<H: Handles> {
    pub(crate) objects: Vec<H::Object>,
    /// Chunks that no write needs any more.
    pub(crate) chunks: Vec<H::Buffer>,
    /// Whether the writes waiting are to be submitted, as much was dropped since the first of them,
    /// which they hold.
    pub(crate) next: Next,
}

/// The one way to the GPU's queue, which threads share.
///
/// Two locks. The first is that of the queue: held while the driver receives a submission or shows a
/// window's image, which can wait for the display. The second guards the rest for a few instants, and
/// is taken under the first or alone, so that a thread that writes or drops something does not wait for
/// a window, but to submit what [must no longer wait](Next::Submit).
#[derive(Debug)]
pub(crate) struct Submissions<H: Handles> {
    queue: Mutex<()>,
    order: Mutex<Order<H>>,
}

#[derive(Debug)]
struct Order<H: Handles> {
    states: States<H::Image>,
    writes: Writes<H>,
    /// The bytes that the writes hold: theirs, and those of what was dropped since the first.
    waiting: u64,
    sizes: Sizes,
    staging: Staging<H::Buffer>,
    recordings: Recordings,
    /// The recording that the writes waiting stand for: what they name is in use from the first of
    /// them until their submission ends.
    writing: Option<u64>,
    dropped: Dropped<H>,
    /// The last number taken.
    last: Number,
    ended: Number,
    lost: bool,
    /// Whether a lost device was waited for: it does nothing any more.
    idle: bool,
}

/// The recordings open, numbered in the order in which they began.
#[derive(Debug, Default)]
struct Recordings {
    begun: u64,
    open: BTreeSet<u64>,
}

impl Recordings {
    fn begin(&mut self) -> u64 {
        self.begun += 1;
        self.open.insert(self.begun);
        self.begun
    }
}

/// An object dropped, and the image that it is, if it is one.
type Dropping<H> = (Option<<H as Handles>::Image>, <H as Handles>::Object);

/// What was dropped and may still be in use, in the order of the drops.
#[derive(Debug)]
struct Dropped<H: Handles> {
    /// Those that a recording open at the drop may name, each with the last recording begun then.
    recorded: VecDeque<(u64, Dropping<H>)>,
    /// Those that only submissions may name, each with the last number taken since.
    submitted: VecDeque<(Number, Dropping<H>)>,
}

impl<H: Handles> Submissions<H> {
    pub(crate) fn new(sizes: Sizes) -> Self {
        Self {
            queue: Mutex::default(),
            order: Mutex::new(Order {
                states: States::default(),
                writes: Writes::default(),
                waiting: 0,
                sizes,
                // As many as the writes of four submissions, more than are usually on their way.
                staging: Staging::new(sizes.chunk, 4 * sizes.waiting),
                recordings: Recordings::default(),
                writing: None,
                dropped: Dropped {
                    recorded: VecDeque::new(),
                    submitted: VecDeque::new(),
                },
                last: Number(0),
                ended: Number(0),
                lost: false,
                idle: false,
            }),
        }
    }

    /// Waits until no other thread is in the queue, and keeps them out.
    pub(crate) fn alone(&self) -> Alone<'_> {
        // Nothing is guarded but the order of the calls: a lock poisoned is as good as whole.
        Alone(self.queue.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn order(&self) -> MutexGuard<'_, Order<H>> {
        // A panic under it, a bug, leaves a write undone, or loses the device: `Recording::submit`.
        // What a caller gives to run there is the filling of a small write alone.
        self.order.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins a recording. Nothing dropped from now on is destroyed while it lives.
    pub(crate) fn record(&self) -> Recording<'_, H> {
        Recording {
            submissions: self,
            id: self.order().recordings.begin(),
            images: Recorded::default(),
        }
    }

    /// Follows the state of `image`, just created. A target needs no more: it is filled with zeros at
    /// its first use, unless this one replaces what it holds. A texture is [written](Self::write)
    /// whole, or zeros first.
    pub(crate) fn follow(&self, image: H::Image) {
        self.order().states.follow(image);
    }

    /// Forgets `image`, that of a window, which took it back: no submission uses it any more. Its memory is
    /// the window's: nothing is destroyed.
    pub(crate) fn forget(&self, image: H::Image) {
        self.order().states.forget(image);
    }

    /// Fills `blanks` with zeros, `size` bytes in all, then runs `copies` of as many, before the next
    /// recording submitted and after all those before it. The buffers that they read are the caller's,
    /// who may [drop](Self::drop_later) them at once.
    ///
    /// # Errors
    ///
    /// [`Lost`] once the device is lost: nothing will be written.
    pub(crate) fn write(
        &self,
        size: u64,
        blanks: Vec<Blank<H>>,
        copies: Vec<Copied<H>>,
    ) -> Result<Next, Lost> {
        let mut order = self.order();
        if order.lost {
            return Err(Lost);
        }
        // First: what the writes name is held before any of them is there.
        let next = order.wait_for(size);
        for blank in blanks {
            order.writes.zero(blank);
        }
        for copied in copies {
            order.writes.copy(copied);
        }
        Ok(next)
    }

    /// Writes `size` bytes into `to` from byte `offset`, in their place among the submissions as
    /// [`write`](Self::write) does. `fill` puts them where it is told, under the lock, as small writes
    /// allow; `create` makes a chunk of so many bytes that the CPU can write, outside of it.
    ///
    /// # Errors
    ///
    /// [`Lost`] once the device is lost, or the error of `create`: nothing is written.
    pub(crate) fn write_bytes<E: From<Lost>>(
        &self,
        (to, offset, size): (H::Buffer, u64, u64),
        mut create: impl FnMut(u64) -> Result<H::Buffer, E>,
        fill: impl FnOnce(Place<H::Buffer>),
    ) -> Result<Next, E> {
        let mut order = self.order();
        loop {
            if order.lost {
                return Err(Lost.into());
            }
            if let Some(place) = order.staging.place(size) {
                fill(place);
                let next = order.wait_for(size);
                order.writes.copy(Copied::Range {
                    from: place.buffer,
                    start: place.offset,
                    to,
                    offset,
                    size,
                });
                return Ok(next);
            }
            let mut chunk = order.staging.chunk_for(size);
            drop(order);
            let buffer = match create(chunk) {
                // Larger than the write, it may pass the largest block of the driver, or what is left.
                // A chunk to share too: most callers of a small write hear of no error, and a write
                // not made loses the device.
                Err(_) if chunk > size => {
                    chunk = size;
                    create(chunk)?
                }
                created => created?,
            };
            // Held until it is filled: no other thread takes it, nor finds it unused.
            order = self.order();
            let last = order.last;
            order.staging.add(buffer, chunk, last);
        }
    }

    /// Takes `object` of `size` bytes, dropped, and `image` if it is one, until the GPU has finished
    /// with it: until each recording open now has ended, and each submission sent by then. Nothing is
    /// counted at each draw. [`collect`](Self::collect) gives it back.
    ///
    /// `size` counts towards the submission of the writes waiting, which hold the object: one without
    /// memory of its own, as a group of bindings, gives what the driver keeps for it, never 0.
    pub(crate) fn drop_later(&self, object: H::Object, size: u64, image: Option<H::Image>) {
        let mut order = self.order();
        if order.writing.is_some() {
            order.waiting += size;
        }
        let begun = order.recordings.begun;
        order.dropped.recorded.push_back((begun, (image, object)));
        order.settle();
    }

    /// Whether the submission `number` has ended, as of the last [`collect`](Self::collect), so that
    /// what it copied for the CPU can be read.
    ///
    /// # Errors
    ///
    /// [`Lost`] once the device is lost, whatever had ended: what it wrote is not trusted.
    pub(crate) fn has_ended(&self, number: Number) -> Result<bool, Lost> {
        let order = self.order();
        if order.lost {
            return Err(Lost);
        }
        Ok(number <= order.ended)
    }

    /// Notes that the submissions up to [`ended`] have ended, and gives what the GPU no longer uses.
    /// Called after a submission, before memory is asked for, and after a wait. Threads may bring
    /// their numbers in any order.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is, though the driver may not say so, as when it refused a submission: the
    /// caller then calls [`lose`](Self::lose), and nothing is given before.
    pub(crate) fn collect(&self, ended: Number) -> Result<Released<H>, Lost> {
        let mut order = self.order();
        if ended <= order.last {
            order.ended = order.ended.max(ended);
        } else {
            // No submission took it: the device was removed once the caller had asked.
            order.lose();
        }
        if order.lost && !order.idle {
            return Err(Lost);
        }
        Ok(order.release())
    }

    /// Notes that the device is lost, and gives what it no longer uses once `wait`, a wait for all its
    /// work, says that this is over, as a loss makes it be. Where it could not wait, only what ended before
    /// is given, and the next [`collect`](Self::collect) asks for another try. What a recording still open
    /// names is given by a later one too.
    ///
    /// No other thread is in the driver's queue meanwhile, which the wait asks, nor on its way to give
    /// it what is destroyed here.
    pub(crate) fn lose(&self, wait: impl FnOnce() -> bool) -> Released<H> {
        let _alone = self.alone();
        self.order().lose();
        let over = wait();
        let mut order = self.order();
        order.idle |= over;
        order.release()
    }

    /// How many images are followed.
    #[cfg(all(test, not(windows)))]
    pub(crate) fn followed(&self) -> usize {
        self.order().states.followed()
    }

    /// The last number taken.
    #[cfg(all(test, not(windows)))]
    pub(crate) fn last(&self) -> Number {
        self.order().last
    }

    /// The chunks that no write uses, to destroy when memory lacks, once [`collect`](Self::collect) has
    /// been called: they would make the next writes faster.
    pub(crate) fn take_free_chunks(&self) -> Vec<H::Buffer> {
        self.order().staging.take_all_free()
    }

    /// All that is left, to destroy with the device, all of whose work has ended. No recording is open:
    /// each borrows this.
    pub(crate) fn close(&mut self) -> Released<H> {
        let order = (self.order.get_mut()).unwrap_or_else(PoisonError::into_inner);
        order.lose();
        order.idle = true;
        let mut released = order.release();
        released.chunks.extend(order.staging.take_all());
        released
    }
}

impl<H: Handles> Order<H> {
    /// Notes that writes of `size` bytes wait: they hold what they name as a recording does.
    fn wait_for(&mut self, size: u64) -> Next {
        if self.writing.is_none() {
            self.writing = Some(self.recordings.begin());
        }
        self.waiting += size;
        self.next()
    }

    fn next(&self) -> Next {
        if self.waiting < self.sizes.waiting {
            Next::Wait
        } else {
            Next::Submit
        }
    }

    /// Takes a number for the recording `id`, which uses `images`, and for the writes waiting: gives
    /// what the driver records before it.
    fn submit(&mut self, id: u64, images: Recorded<H::Image>) -> (Number, Vec<Command<H>>) {
        self.last = Number(self.last.0 + 1);
        debug_assert!(
            !images
                .images()
                .any(|image| self.writes.writes_texture(image)),
            "a texture, which only writes change, is declared as a target is"
        );
        let opening = self.states.open(images);
        let writes = std::mem::take(&mut self.writes);
        let commands = writes.before(opening, &mut self.states);
        self.staging.submitted(self.last);
        self.end_writes();
        self.end(id);
        (self.last, commands)
    }

    /// The writes that waited are submitted, or never will be.
    fn end_writes(&mut self) {
        self.waiting = 0;
        if let Some(id) = self.writing.take() {
            self.end(id);
        }
    }

    /// The recording `id` is submitted, as `last`, or never will be.
    fn end(&mut self, id: u64) {
        self.recordings.open.remove(&id);
        self.settle();
    }

    /// Hands to the submissions the objects that no open recording may name any more.
    fn settle(&mut self) {
        let oldest = self.recordings.open.first().copied().unwrap_or(u64::MAX);
        let Dropped {
            recorded,
            submitted,
        } = &mut self.dropped;
        while let Some((_, object)) = recorded.pop_front_if(|(begun, _)| *begun < oldest) {
            submitted.push_back((self.last, object));
        }
    }

    /// The device is lost: no write will be done, and no other is taken.
    fn lose(&mut self) {
        if !self.lost {
            self.lost = true;
            self.writes = Writes::default();
            self.staging.submitted(self.last);
            self.end_writes();
        }
    }

    /// Gives what only submissions that ended named: all of them, on a lost device that is idle.
    fn release(&mut self) -> Released<H> {
        if self.idle {
            self.ended = self.last;
        }
        let mut objects = Vec::new();
        let submitted = &mut self.dropped.submitted;
        while let Some((_, (image, object))) =
            submitted.pop_front_if(|(number, _)| *number <= self.ended)
        {
            if let Some(image) = image {
                self.states.forget(image);
            }
            objects.push(object);
        }
        Released {
            objects,
            chunks: self.staging.finished(self.ended),
            next: self.next(),
        }
    }
}

/// What a thread records, beside those of the others, from [`Submissions::record`]. Dropped without
/// being submitted, as by a panic, it leaves no trace.
#[derive(Debug)]
pub(crate) struct Recording<'a, H: Handles> {
    submissions: &'a Submissions<H>,
    id: u64,
    images: Recorded<H::Image>,
}

impl<H: Handles> Recording<'_, H> {
    /// Adds what a pass or a copy uses, and gives the barriers to record just before it.
    pub(crate) fn uses(&mut self, uses: &[Use<H::Image>]) -> Vec<Barrier<H::Image>> {
        self.images.add(uses)
    }

    /// Submits it, by `send`, which gives the driver the commands that come first, then the recording,
    /// and asks it to bring its fence to the number. The caller is [`Alone`] in the queue, so that they come
    /// in the order of the numbers.
    ///
    /// # Errors
    ///
    /// [`Lost`] if the device is lost already, or if `send` fails, whatever the reason: its number was
    /// taken and will never come, so that nothing could follow it.
    pub(crate) fn submit(
        mut self,
        _alone: &Alone<'_>,
        send: impl FnOnce(Number, Vec<Command<H>>) -> Result<(), Lost>,
    ) -> Result<Number, Lost> {
        /// Loses the device unless the driver took the submission: after a panic too, which leaves a
        /// number that never comes.
        struct Sending<'a, H: Handles> {
            submissions: &'a Submissions<H>,
            sent: bool,
        }
        impl<H: Handles> Drop for Sending<'_, H> {
            fn drop(&mut self) {
                if !self.sent {
                    self.submissions.order().lose();
                }
            }
        }

        let submissions = self.submissions;
        let mut sending = Sending {
            submissions,
            sent: false,
        };
        let (number, commands) = {
            let mut order = submissions.order();
            if order.lost {
                return Err(Lost);
            }
            order.submit(self.id, std::mem::take(&mut self.images))
        };
        send(number, commands)?;
        sending.sent = true;
        Ok(number)
    }
}

impl<H: Handles> Drop for Recording<'_, H> {
    fn drop(&mut self) {
        // Nothing to end once it is submitted.
        self.submissions.order().end(self.id);
    }
}
