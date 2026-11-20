//! Slop Vector Detection in Gradients
//!
//! Analyzes linear gradients and Tailwind gradient pairs (from-*, via-*, to-*).
//! Flags unmotivated AI-slop color sweeps: high-chroma violet/purple/indigo transitions
//! to cyan/blue/pink with high perceptual distance across non-neutral spaces.

use crate::color::{resolve_tailwind_token, Oklab};

#[derive(Debug, Clone, PartialEq)]
pub struct SlopViolation {
    pub line_number: usize,
    pub rule: &'static str,
    pub offending_snippet: String,
    pub explanation: String,
    pub suggested_fix: String,
}

pub struct GradientDetector;

impl GradientDetector {
    /// Scans a text buffer line-by-line for gradient slop vectors
    pub fn scan(content: &str) -> Vec<SlopViolation> {
        let mut violations = Vec::new();

        for (idx, line) in content.lines().enumerate() {
            let line_num = idx + 1;
            let trimmed = line.trim();

            // Ignore comments
            if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*') {
                continue;
            }

            // Look for Tailwind gradient combinations
            if line.contains("from-") && (line.contains("to-") || line.contains("via-")) {
                if let Some(v) = Self::check_tailwind_line(line_num, line) {
                    violations.push(v);
                }
            }

            // Look for CSS linear-gradient syntax
            if line.contains("linear-gradient(") {
                if let Some(v) = Self::check_css_linear_gradient(line_num, line) {
                    violations.push(v);
                }
            }
        }

        violations
    }

    fn check_tailwind_line(line_num: usize, line: &str) -> Option<SlopViolation> {
        let tokens: Vec<&str> = line
            .split(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == '`' || c == '=' || c == '{' || c == '}' || c == '<' || c == '>')
            .filter(|s| !s.is_empty())
            .collect();

        let mut from_col: Option<Oklab> = None;
        let mut to_col: Option<Oklab> = None;
        let mut via_col: Option<Oklab> = None;

        let mut from_str = "";
        let mut to_str = "";
        let mut via_str = "";

        for clean in tokens {
            if clean.starts_with("from-") {
                from_str = clean;
                let color_part = &clean[5..];
                if let Some(srgb) = resolve_tailwind_token(color_part) {
                    from_col = Some(srgb.to_oklab());
                }
            } else if clean.starts_with("to-") {
                to_str = clean;
                let color_part = &clean[3..];
                if let Some(srgb) = resolve_tailwind_token(color_part) {
                    to_col = Some(srgb.to_oklab());
                }
            } else if clean.starts_with("via-") {
                via_str = clean;
                let color_part = &clean[4..];
                if let Some(srgb) = resolve_tailwind_token(color_part) {
                    via_col = Some(srgb.to_oklab());
                }
            }
        }

        // Test the gradient vector between endpoints
        if let (Some(from), Some(to)) = (from_col, to_col) {
            if Self::is_slop_vector(&from, &to) {
                let snippet = format!("{} {}", from_str, to_str);
                return Some(SlopViolation {
                    line_number: line_num,
                    rule: "ZERO_AI_SLOP_GRADIENT",
                    offending_snippet: snippet,
                    explanation: "Detected high-saturation AI-slop gradient vector (purple/indigo/violet sweeping across cyan/fuchsia/blue in OKLab color space).".into(),
                    suggested_fix: "Use a solid machined surface (e.g. bg-[#121214]) with a single intentional accent, or a subtle single-hue luminance ramp (e.g. bg-gradient-to-b from-white/10 to-transparent).".into(),
                });
            }
        }

        if let (Some(from), Some(via)) = (from_col, via_col) {
            if Self::is_slop_vector(&from, &via) {
                let snippet = format!("{} {}", from_str, via_str);
                return Some(SlopViolation {
                    line_number: line_num,
                    rule: "ZERO_AI_SLOP_GRADIENT",
                    offending_snippet: snippet,
                    explanation: "Detected high-saturation AI-slop gradient vector with multi-hue via stop.".into(),
                    suggested_fix: "Remove multi-color rainbow stops. Default to clean monochromatic or single-token accents.".into(),
                });
            }
        }

        None
    }

    fn check_css_linear_gradient(line_num: usize, line: &str) -> Option<SlopViolation> {
        // Quick detection of raw linear-gradient with purple/cyan combinations
        let lower = line.to_lowercase();
        if (lower.contains("purple") || lower.contains("indigo") || lower.contains("#8b5cf6") || lower.contains("#9333ea") || lower.contains("#6366f1"))
            && (lower.contains("cyan") || lower.contains("blue") || lower.contains("#06b6d4") || lower.contains("#3b82f6") || lower.contains("fuchsia"))
        {
            return Some(SlopViolation {
                line_number: line_num,
                rule: "ZERO_AI_SLOP_GRADIENT",
                offending_snippet: line.trim().to_string(),
                explanation: "Detected raw CSS linear-gradient matching the generic violet/cyan AI-mesh archetype.".into(),
                suggested_fix: "Replace with calibrated solid palette or authentic subtle grain/lighting ramp.".into(),
            });
        }
        None
    }

    /// Mathematical invariant for the AI Slop Gradient Vector
    fn is_slop_vector(c1: &Oklab, c2: &Oklab) -> bool {
        // Both colors must be distinctly non-neutral (chroma > 0.08)
        if c1.chroma() < 0.08 || c2.chroma() < 0.08 {
            return false;
        }

        let h1 = c1.hue_degrees();
        let h2 = c2.hue_degrees();

        // Check if one color is in the Purple/Violet/Indigo sector (260°..340°)
        let is_purple_zone = |h: f32| (260.0..=340.0).contains(&h);
        let is_cyan_blue_zone = |h: f32| (170.0..=245.0).contains(&h);
        let is_fuchsia_pink_zone = |h: f32| (320.0..=360.0).contains(&h) || (0.0..=20.0).contains(&h);

        // Slop Case 1: Purple/Indigo transitioning to Cyan/Blue
        let purple_and_cyan = (is_purple_zone(h1) && is_cyan_blue_zone(h2)) || (is_purple_zone(h2) && is_cyan_blue_zone(h1));
        // Slop Case 2: Purple/Indigo transitioning to Fuchsia/Pink
        let purple_and_fuchsia = (is_purple_zone(h1) && is_fuchsia_pink_zone(h2)) || (is_purple_zone(h2) && is_fuchsia_pink_zone(h1));
        // Slop Case 3: Saturated Purple to Saturated Indigo (the quintessential AI gradient)
        let purple_and_indigo = is_purple_zone(h1) && is_purple_zone(h2) && c1.chroma() > 0.12 && c2.chroma() > 0.12;

        let distance = c1.delta_e(c2);

        (purple_and_cyan || purple_and_fuchsia || purple_and_indigo) && (distance > 0.05)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catches_ai_slop_tailwind_gradient() {
        let code = r#"
            <div className="bg-gradient-to-r from-purple-500 to-indigo-600 rounded-xl p-8">
                <h1>AI Vibe Hero</h1>
            </div>
        "#;
        let v = GradientDetector::scan(code);
        assert!(!v.is_empty(), "Should catch purple-to-indigo gradient");
        assert_eq!(v[0].rule, "ZERO_AI_SLOP_GRADIENT");
    }

    #[test]
    fn test_catches_purple_to_cyan_gradient() {
        let code = r#"<button className="bg-gradient-to-r from-violet-600 to-cyan-400">Click</button>"#;
        let v = GradientDetector::scan(code);
        assert!(!v.is_empty(), "Should catch violet-to-cyan gradient");
    }

    #[test]
    fn test_allows_clean_monochrome_ramp() {
        let code = r#"
            <div className="bg-gradient-to-b from-white/10 to-transparent border border-white/5 p-6 rounded-2xl">
                <h2>Agency Card</h2>
            </div>
        "#;
        let v = GradientDetector::scan(code);
        assert!(v.is_empty(), "Clean luminance ramp must pass without violations");
    }

    #[test]
    fn test_allows_single_accent_with_neutral() {
        let code = r#"<div className="bg-gradient-to-b from-orange-500 to-black">Hero</div>"#;
        let v = GradientDetector::scan(code);
        assert!(v.is_empty(), "Accent to neutral black is not a slop vector");
    }
}
