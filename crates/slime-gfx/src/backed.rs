//! What each object of this crate is made of, while two ways of drawing live side by side: wgpu, and
//! the engine's own backend, which replaces it step by step (`docs/plan/n.md`).

/// Something that wgpu holds, `W`, or the engine's own backend, `O`. A [`Gpu`](crate::Gpu) is one or the
/// other for as long as it lives, and so is all that it creates, since each use of an object first checks
/// that it belongs to the `Gpu` ([`GpuId::owns`](crate::GpuId::owns)).
#[derive(Clone, Debug)]
pub(crate) enum Backed<W, O> {
    Wgpu(W),
    Own(O),
}

impl<W, O> Backed<W, O> {
    /// What wgpu holds, for what the engine's own backend does not do yet.
    ///
    /// # Panics
    ///
    /// If the engine's own backend holds it: only tests and measures open one until it does all.
    #[track_caller]
    pub(crate) fn wgpu(&self) -> &W {
        match self {
            Self::Wgpu(held) => held,
            Self::Own(_) => {
                panic!("the engine's own backend does not do this yet: docs/plan/n.md says when")
            }
        }
    }

    /// What the engine's own backend holds, for an object used with a `Gpu` that is known to be its.
    ///
    /// # Panics
    ///
    /// If wgpu holds it, which the check of its owner excludes.
    #[track_caller]
    pub(crate) fn own(&self) -> &O {
        match self {
            Self::Own(held) => held,
            Self::Wgpu(_) => unreachable!("an object of wgpu's passed for the own backend's"),
        }
    }

    /// As [`own`](Self::own), for an object that ends here.
    ///
    /// # Panics
    ///
    /// As [`own`](Self::own).
    #[track_caller]
    pub(crate) fn into_own(self) -> O {
        match self {
            Self::Own(held) => held,
            Self::Wgpu(_) => unreachable!("an object of wgpu's passed for the own backend's"),
        }
    }
}
