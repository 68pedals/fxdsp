//! Mute — the simplest effect: passes the input through, or silences it.
//!
//! When muted, every output sample is `0.0`; when un-muted, the input is
//! passed through unchanged.

/// A mute effect: passes the input through unchanged, or outputs silence
/// when muted. See the methods below for usage examples.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mute {
    muted: bool,
}

impl Mute {
    /// Create a new, un-muted effect.
    ///
    /// ```
    /// use fxdsp::Mute;
    ///
    /// let mute = Mute::new();
    /// assert!(!mute.is_muted());
    /// ```
    pub fn new() -> Self {
        Self { muted: false }
    }

    /// Set the mute state.
    ///
    /// ```
    /// use fxdsp::Mute;
    ///
    /// let mut mute = Mute::new();
    /// mute.set_muted(true);
    /// assert!(mute.is_muted());
    /// ```
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// Toggle the mute state, returning the new state.
    ///
    /// ```
    /// use fxdsp::Mute;
    ///
    /// let mut mute = Mute::new();
    /// assert!(mute.toggle());   // now muted
    /// assert!(!mute.toggle());  // back to un-muted
    /// ```
    pub fn toggle(&mut self) -> bool {
        self.muted = !self.muted;
        self.muted
    }

    /// Whether the effect is currently muted.
    ///
    /// ```
    /// use fxdsp::Mute;
    ///
    /// let mute = Mute::new();
    /// assert!(!mute.is_muted());
    /// ```
    pub fn is_muted(&self) -> bool {
        self.muted
    }

    /// Process a single sample.
    ///
    /// Takes `&mut self` so the signature stays consistent with future,
    /// stateful effects (e.g. filters with delay lines).
    ///
    /// ```
    /// use fxdsp::Mute;
    ///
    /// let mut mute = Mute::new();
    /// assert_eq!(mute.process(0.25), 0.25); // pass-through
    ///
    /// mute.set_muted(true);
    /// assert_eq!(mute.process(0.25), 0.0); // silenced
    /// ```
    pub fn process(&mut self, input: f32) -> f32 {
        if self.muted {
            0.0
        } else {
            input
        }
    }

    /// Process a block of samples in place.
    ///
    /// ```
    /// use fxdsp::Mute;
    ///
    /// let mut mute = Mute::new();
    /// let mut block = [0.1, 0.2, -0.3];
    ///
    /// mute.set_muted(true);
    /// mute.process_block(&mut block);
    /// assert_eq!(block, [0.0, 0.0, 0.0]);
    /// ```
    pub fn process_block(&mut self, block: &mut [f32]) {
        if self.muted {
            for sample in block.iter_mut() {
                *sample = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_muted_passes_input_through() {
        let mut mute = Mute::new();
        assert_eq!(mute.process(0.5), 0.5);
        assert_eq!(mute.process(-0.75), -0.75);
    }

    #[test]
    fn muted_outputs_silence() {
        let mut mute = Mute::new();
        mute.set_muted(true);
        assert_eq!(mute.process(0.5), 0.0);
        assert_eq!(mute.process(-0.75), 0.0);
    }

    #[test]
    fn toggle_flips_state() {
        let mut mute = Mute::new();
        assert!(!mute.is_muted());
        assert!(mute.toggle());
        assert!(mute.is_muted());
        assert!(!mute.toggle());
    }

    #[test]
    fn process_block_zeroes_when_muted() {
        let mut mute = Mute::new();
        let mut block = [0.1, 0.2, -0.3, 0.4];
        mute.process_block(&mut block);
        assert_eq!(block, [0.1, 0.2, -0.3, 0.4]);

        mute.set_muted(true);
        mute.process_block(&mut block);
        assert_eq!(block, [0.0, 0.0, 0.0, 0.0]);
    }
}
