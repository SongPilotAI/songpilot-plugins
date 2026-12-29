//! Shared real-time-safe DSP primitives (pure MIT, zero external dependencies).

pub mod biquad;
pub mod harmonic;
pub mod inductor;
pub mod oversample;
pub mod smoother;
pub mod tube;

pub use biquad::{Biquad64, CascadeFilter};
pub use harmonic::{shape_h2345, HarmonicCoeffs};
pub use inductor::{InductorCoreParams, InductorCoreStage};
pub use oversample::Oversampler4x;
pub use smoother::Smoother;
pub use tube::{TubeParams, TubeTransformerStage};
