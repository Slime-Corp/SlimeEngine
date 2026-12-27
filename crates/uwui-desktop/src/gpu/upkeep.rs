//! The rules of a window's surface, the same on every graphics interface, and without a call to any:
//! what its images are asked to be, when it is configured, when it is made again and when it is given
//! up (`docs/adr/0025-giving-up-a-lost-surface.md`). [`Surface`](super::Surface) has them kept on its
//! window's chain; the tests, on a stand-in that answers as they say.

use super::{Acquired, Configured, GpuError, Loss, Taken};

/// How many times in a row the surface is lost and made again without an image between before it
/// is given up: a surface lost at every frame is otherwise made again, with a warning, at every
/// frame (`docs/adr/0025-giving-up-a-lost-surface.md`).
const MAX_LOSSES_IN_A_ROW: u32 = 3;

/// A window's chain on its device, as the rules use it: each call as the chain's of the same name.
pub(super) trait Images {
    /// An image taken.
    type Image;

    /// Whether the device is lost.
    fn device_lost(&self) -> bool;

    fn configure(&mut self, size: [u32; 2], translucent: bool) -> Configured;

    fn take(&mut self) -> Taken<Self::Image>;

    fn discard(&mut self, image: Self::Image) -> bool;

    fn remake(&mut self) -> Result<(), GpuError>;
}

/// What a window's surface is asked to be, and what became of it.
#[derive(Debug)]
pub(super) struct Upkeep {
    /// The images' size asked, in physical pixels: one at least each way.
    size: [u32; 2],
    /// Whether the window's images show what lies behind it: premultiplied.
    translucent: bool,
    /// Whether the surface is given up, until it is made again.
    given_up: bool,
    /// The surface's losses since it last gave an image.
    losses_in_a_row: u32,
    /// Whether the surface is configured before its next image is taken: after it is resized, made
    /// again, outdated, suboptimal, or an image that could not be given back. No interface configures
    /// a surface while one of its images is held, so it waits for the next image.
    unconfigured: bool,
}

impl Upkeep {
    /// That of a surface just made, whose images are of `size` and opaque: to be configured.
    pub(super) fn new(size: [u32; 2]) -> Self {
        Self {
            size: size.map(|side| side.max(1)),
            translucent: false,
            given_up: false,
            losses_in_a_row: 0,
            unconfigured: true,
        }
    }

    /// Sizes the images at `size`, in physical pixels, from the next one.
    pub(super) fn resize(&mut self, size: [u32; 2]) {
        let size = size.map(|side| side.max(1));
        if size != self.size {
            self.size = size;
            self.unconfigured = true;
        }
    }

    /// Whether the surface is given up.
    pub(super) fn given_up(&self) -> bool {
        self.given_up
    }

    /// Gives the surface up, for `reason`: it gives no image until it is [made again](Self::make_again).
    pub(super) fn give_up(&mut self, reason: &str) {
        tracing::error!(%reason, "the window's surface is given up");
        self.given_up = true;
    }

    /// Makes the surface of `chain` again where it is given up, to be configured before its next image,
    /// its losses counted anew.
    ///
    /// # Errors
    ///
    /// When the graphics interface cannot make it: it stays given up.
    pub(super) fn make_again(&mut self, chain: &mut impl Images) -> Result<(), GpuError> {
        if !self.given_up {
            return Ok(());
        }
        chain.remake()?;
        tracing::warn!("the window's surface, given up, is made again");
        *self = Self {
            size: self.size,
            translucent: self.translucent,
            ..Self::new(self.size)
        };
        Ok(())
    }

    /// Configures the surface of `chain`, as it was last asked.
    pub(super) fn configure(&mut self, chain: &mut impl Images) -> Configured {
        let configured = chain.configure(self.size, self.translucent);
        self.unconfigured = !matches!(configured, Configured::Done);
        configured
    }

    /// Takes the next image of `chain`, premultiplied where `translucent`, if it gives one now, as
    /// [`Surface::acquire`](super::Surface::acquire) says.
    pub(super) fn acquire<C: Images>(
        &mut self,
        chain: &mut C,
        translucent: bool,
    ) -> Result<Acquired<C::Image>, Loss> {
        if translucent != self.translucent {
            self.translucent = translucent;
            self.unconfigured = true;
        }
        for _ in 0..2 {
            if chain.device_lost() {
                return Err(Loss::Device);
            }
            if self.given_up {
                return Err(Loss::Surface);
            }
            if self.unconfigured {
                match self.configure(chain) {
                    Configured::Done => {}
                    // Configuring waits for the GPU, which may find the loss.
                    _ if chain.device_lost() => return Err(Loss::Device),
                    Configured::Late => break,
                    Configured::Refused(refused) => {
                        tracing::warn!(%refused, "the window's surface cannot be configured");
                        self.lost(chain, Some(refused));
                        continue;
                    }
                }
            }
            let image = match chain.take() {
                Taken::Image(image) => image,
                Taken::Suboptimal(image) => {
                    // Drawn as it is; the surface is configured again before the next image.
                    self.unconfigured = true;
                    image
                }
                Taken::Outdated => {
                    self.unconfigured = true;
                    continue;
                }
                Taken::Lost => {
                    self.lost(chain, None);
                    continue;
                }
                Taken::Hidden => return Ok(Acquired::Hidden),
                Taken::Late => break,
            };
            self.losses_in_a_row = 0;
            return Ok(Acquired::Image(image));
        }
        if chain.device_lost() {
            return Err(Loss::Device);
        }
        Ok(Acquired::Late)
    }

    /// The surface was lost, or its configuration `refused`: it is made again, or given up when it
    /// cannot be, or when the losses follow one another without an image between.
    fn lost(&mut self, chain: &mut impl Images, refused: Option<String>) {
        self.losses_in_a_row += 1;
        if self.losses_in_a_row > MAX_LOSSES_IN_A_ROW {
            let mut reason =
                format!("it was lost again {MAX_LOSSES_IN_A_ROW} times after being made again");
            if let Some(refused) = refused {
                reason.push_str(&format!(
                    ", the last because its configuration was refused: {refused}"
                ));
            }
            self.give_up(&reason);
            return;
        }
        match chain.remake() {
            Ok(()) => {
                self.unconfigured = true;
                tracing::warn!("the window's surface was lost; it is made again");
            }
            Err(cause) => self.give_up(&format!("it cannot be made again: {cause}")),
        }
    }

    /// Gives `image` back to `chain` without showing it. Where the chain cannot take it, the surface is
    /// configured again before the next image, which gives the chain its images back; not on a lost
    /// device, which the host replaces.
    pub(super) fn discard<C: Images>(&mut self, chain: &mut C, image: C::Image) {
        if !chain.device_lost() {
            self.unconfigured |= chain.discard(image);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::*;

    /// A chain that answers what its test tells it, an image and no more where it tells nothing, and
    /// keeps what it is asked.
    #[derive(Default)]
    struct StandIn {
        takes: VecDeque<Taken<u32>>,
        configures: VecDeque<Configured>,
        /// Whether its surface cannot be made again.
        gone: bool,
        /// Whether an image cannot be given back.
        keeps: bool,
        device_lost: bool,
        /// Whether configuring finds the device lost.
        loses: bool,
        asked: Vec<String>,
        images: u32,
    }

    impl Images for StandIn {
        type Image = u32;

        fn device_lost(&self) -> bool {
            self.device_lost
        }

        fn configure(&mut self, [width, height]: [u32; 2], translucent: bool) -> Configured {
            let alpha = if translucent { " translucent" } else { "" };
            self.asked.push(format!("{width}x{height}{alpha}"));
            self.device_lost |= self.loses;
            self.configures.pop_front().unwrap_or(Configured::Done)
        }

        fn take(&mut self) -> Taken<u32> {
            self.asked.push("image".to_owned());
            self.takes.pop_front().unwrap_or_else(|| {
                self.images += 1;
                Taken::Image(self.images)
            })
        }

        fn discard(&mut self, _: u32) -> bool {
            self.asked.push("back".to_owned());
            self.keeps
        }

        fn remake(&mut self) -> Result<(), GpuError> {
            self.asked.push("remade".to_owned());
            match self.gone {
                true => Err(GpuError("no window is there".to_owned())),
                false => Ok(()),
            }
        }
    }

    impl StandIn {
        fn telling(takes: impl IntoIterator<Item = Taken<u32>>) -> Self {
            Self {
                takes: takes.into_iter().collect(),
                ..Self::default()
            }
        }

        /// What it was asked since the last call.
        fn asked(&mut self) -> String {
            std::mem::take(&mut self.asked).join(", ")
        }
    }

    /// The image that `upkeep` takes of `chain`.
    fn image(upkeep: &mut Upkeep, chain: &mut StandIn) -> u32 {
        match upkeep.acquire(chain, false) {
            Ok(Acquired::Image(image)) => image,
            other => panic!("an image was to be given, not {other:?}"),
        }
    }

    #[test]
    fn a_surface_is_configured_once_before_its_first_image_then_as_it_is_resized() {
        let (mut upkeep, mut chain) = (Upkeep::new([8, 0]), StandIn::default());
        image(&mut upkeep, &mut chain);
        image(&mut upkeep, &mut chain);
        assert_eq!(chain.asked(), "8x1, image, image");
        upkeep.resize([8, 1]);
        image(&mut upkeep, &mut chain);
        assert_eq!(chain.asked(), "image", "the size that it has");
        upkeep.resize([9, 6]);
        image(&mut upkeep, &mut chain);
        image(&mut upkeep, &mut chain);
        assert_eq!(chain.asked(), "9x6, image, image");
    }

    #[test]
    fn a_surface_is_configured_again_as_its_window_starts_or_stops_showing_what_lies_behind() {
        let (mut upkeep, mut chain) = (Upkeep::new([8, 8]), StandIn::default());
        for translucent in [true, true, false, false] {
            let taken = upkeep.acquire(&mut chain, translucent);
            assert!(matches!(taken, Ok(Acquired::Image(_))));
        }
        assert_eq!(
            chain.asked(),
            "8x8 translucent, image, image, 8x8, image, image"
        );
    }

    #[test]
    fn a_suboptimal_image_is_drawn_and_the_surface_configured_before_the_next() {
        let (mut upkeep, mut chain) = (
            Upkeep::new([8, 8]),
            StandIn::telling([Taken::Suboptimal(7)]),
        );
        assert_eq!(image(&mut upkeep, &mut chain), 7);
        assert_eq!(chain.asked(), "8x8, image");
        image(&mut upkeep, &mut chain);
        image(&mut upkeep, &mut chain);
        assert_eq!(chain.asked(), "8x8, image, image");
    }

    /// The chain takes it back, which does not make its size right.
    #[test]
    fn a_suboptimal_image_not_shown_has_the_surface_configured_before_the_next_too() {
        let (mut upkeep, mut chain) = (
            Upkeep::new([8, 8]),
            StandIn::telling([Taken::Suboptimal(7)]),
        );
        let unshown = image(&mut upkeep, &mut chain);
        chain.asked();
        upkeep.discard(&mut chain, unshown);
        image(&mut upkeep, &mut chain);
        assert_eq!(chain.asked(), "back, 8x8, image");
    }

    #[test]
    fn an_outdated_surface_is_configured_again_at_once() {
        let (mut upkeep, mut chain) = (Upkeep::new([8, 8]), StandIn::telling([Taken::Outdated]));
        image(&mut upkeep, &mut chain);
        assert_eq!(chain.asked(), "8x8, image, 8x8, image");
        // Outdated each time it is asked: the frame is tried again later, no loss counted.
        chain.takes.extend((0..20).map(|_| Taken::Outdated));
        for _ in 0..10 {
            assert!(matches!(
                upkeep.acquire(&mut chain, false),
                Ok(Acquired::Late)
            ));
        }
        image(&mut upkeep, &mut chain);
    }

    #[test]
    fn an_image_that_cannot_be_given_back_has_the_surface_configured_before_the_next() {
        let (mut upkeep, mut chain) = (Upkeep::new([8, 8]), StandIn::default());
        for (keeps, asked) in [
            (false, "back, image"),
            (true, "back, 8x8, image"),
            (false, "back, image"),
        ] {
            chain.keeps = keeps;
            let unshown = image(&mut upkeep, &mut chain);
            chain.asked();
            upkeep.discard(&mut chain, unshown);
            image(&mut upkeep, &mut chain);
            assert_eq!(chain.asked(), asked);
        }
        // The host replaces a lost device: nothing is asked of its chain.
        chain.device_lost = true;
        upkeep.discard(&mut chain, 0);
        assert_eq!(chain.asked(), "");
    }

    #[test]
    fn a_surface_lost_is_made_again_at_once_and_given_up_at_its_fourth_loss_in_a_row() {
        let lost = |times| (0..times).map(|_| Taken::Lost);
        let (mut upkeep, mut chain) = (Upkeep::new([8, 8]), StandIn::telling(lost(1)));
        image(&mut upkeep, &mut chain);
        assert_eq!(chain.asked(), "8x8, image, remade, 8x8, image");
        // Three in a row, then an image: they count no more.
        for _ in 0..2 {
            chain.takes.extend(lost(3));
            assert!(matches!(
                upkeep.acquire(&mut chain, false),
                Ok(Acquired::Late)
            ));
            image(&mut upkeep, &mut chain);
            assert!(!upkeep.given_up());
        }
        chain.takes.extend(lost(4));
        for _ in 0..2 {
            assert!(!upkeep.given_up());
            let _ = upkeep.acquire(&mut chain, false);
        }
        assert!(upkeep.given_up());
        // It gives nothing, and is asked nothing.
        chain.asked();
        assert!(matches!(
            upkeep.acquire(&mut chain, false),
            Err(Loss::Surface)
        ));
        assert_eq!(chain.asked(), "");
    }

    #[test]
    fn a_configuration_refused_counts_as_a_loss() {
        let (mut upkeep, mut chain) = (Upkeep::new([8, 8]), StandIn::default());
        let refused = || Configured::Refused("no memory".to_owned());
        chain.configures.push_back(refused());
        image(&mut upkeep, &mut chain);
        assert_eq!(chain.asked(), "8x8, remade, 8x8, image");
        upkeep.resize([9, 9]);
        chain.configures.extend((0..4).map(|_| refused()));
        for _ in 0..2 {
            assert!(matches!(
                upkeep.acquire(&mut chain, false),
                Ok(Acquired::Late)
            ));
        }
        assert!(upkeep.given_up());
        assert_eq!(
            chain.asked(),
            "9x9, remade, 9x9, remade, 9x9, remade, 9x9",
            "the fourth is not made again"
        );
    }

    #[test]
    fn a_surface_given_up_is_made_again_as_it_was_its_losses_counted_anew() {
        let (mut upkeep, mut chain) = (Upkeep::new([8, 8]), StandIn::default());
        assert!(upkeep.acquire(&mut chain, true).is_ok());
        chain.asked();
        // Nothing to do for one that is not given up.
        upkeep.make_again(&mut chain).expect("nothing to make");
        assert_eq!(chain.asked(), "");
        // It cannot be made again: given up, and kept so by an attempt that fails too.
        chain.gone = true;
        chain.takes.push_back(Taken::Lost);
        let taken = upkeep.acquire(&mut chain, true);
        assert!(matches!(taken, Err(Loss::Surface)));
        upkeep.make_again(&mut chain).expect_err("still gone");
        assert!(upkeep.given_up());
        chain.gone = false;
        chain.asked();
        upkeep.make_again(&mut chain).expect("made");
        // Its size and its alpha are its window's still; three losses more do not give it up.
        chain.takes.extend((0..3).map(|_| Taken::Lost));
        let _ = upkeep.acquire(&mut chain, true);
        assert!(matches!(
            upkeep.acquire(&mut chain, true),
            Ok(Acquired::Image(_))
        ));
        assert!(!upkeep.given_up());
        assert!(chain.asked().starts_with("remade, 8x8 translucent, image"));
    }

    #[test]
    fn a_device_lost_is_told_first_and_a_wait_counts_no_loss() {
        let (mut upkeep, mut chain) = (Upkeep::new([8, 8]), StandIn::default());
        for _ in 0..10 {
            chain.configures.push_back(Configured::Late);
            assert!(matches!(
                upkeep.acquire(&mut chain, false),
                Ok(Acquired::Late)
            ));
        }
        assert!(!chain.asked().contains("image"), "never without its size");
        chain.takes.push_back(Taken::Hidden);
        chain.takes.push_back(Taken::Late);
        let hidden = upkeep.acquire(&mut chain, false);
        assert!(matches!(hidden, Ok(Acquired::Hidden)));
        let late = upkeep.acquire(&mut chain, false);
        assert!(matches!(late, Ok(Acquired::Late)));
        image(&mut upkeep, &mut chain);
        // Configuring finds the loss: the surface is not at fault.
        chain.loses = true;
        chain
            .configures
            .push_back(Configured::Refused("lost".to_owned()));
        upkeep.resize([9, 9]);
        chain.asked();
        let lost = upkeep.acquire(&mut chain, false);
        assert!(matches!(lost, Err(Loss::Device)));
        assert_eq!(chain.asked(), "9x9");
        // Even where the surface is given up too: another device makes it anew.
        upkeep.give_up("the test asks it");
        let lost = upkeep.acquire(&mut chain, false);
        assert!(matches!(lost, Err(Loss::Device)));
    }
}
