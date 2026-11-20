pub mod color;
pub mod detector;

pub use color::{parse_hex, resolve_tailwind_token, Oklab, Srgb};
pub use detector::{SlopEngine, SlopVerdict, SlopViolation};
