pub mod entropy;
pub mod geometry;
pub mod gradient;

pub use entropy::PaletteEntropyDetector;
pub use geometry::GeometryDetector;
pub use gradient::{GradientDetector, SlopViolation};

pub struct SlopVerdict {
    pub is_clean: bool,
    pub file_path: Option<String>,
    pub violations: Vec<SlopViolation>,
}

pub struct SlopEngine;

impl SlopEngine {
    pub fn scan(content: &str, file_path: Option<String>) -> SlopVerdict {
        let mut violations = Vec::new();

        // 1. Slop Gradient Vector check
        violations.extend(GradientDetector::scan(content));

        // 2. Neon shadow and floating blur geometry
        violations.extend(GeometryDetector::scan(content));

        // 3. Palette Entropy budget check
        violations.extend(PaletteEntropyDetector::scan(content));

        SlopVerdict {
            is_clean: violations.is_empty(),
            file_path,
            violations,
        }
    }
}
