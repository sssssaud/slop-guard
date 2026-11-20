//! Geometric & Surface Invariants
//!
//! Detects generic AI glassmorphism tropes:
//! - Unmotivated neon drop shadows (`shadow-purple-500`, `shadow-cyan-400`, `shadow-[0_0_..._rgba(147,...)]`)
//! - Floating raw blur cards without structured border or ring enclosure

use super::gradient::SlopViolation;

pub struct GeometryDetector;

impl GeometryDetector {
    pub fn scan(content: &str) -> Vec<SlopViolation> {
        let mut violations = Vec::new();

        for (idx, line) in content.lines().enumerate() {
            let line_num = idx + 1;
            let trimmed = line.trim();

            if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*') {
                continue;
            }

            // Detect neon colored drop shadows (e.g. shadow-purple-500/50, shadow-cyan-400)
            if line.contains("shadow-") {
                for word in line.split_whitespace() {
                    let clean = word.trim_matches(|c: char| c == '"' || c == '\'' || c == '`' || c == ';' || c == ',');
                    if clean.starts_with("shadow-purple")
                        || clean.starts_with("shadow-indigo")
                        || clean.starts_with("shadow-violet")
                        || clean.starts_with("shadow-cyan")
                        || clean.starts_with("shadow-fuchsia")
                    {
                        violations.push(SlopViolation {
                            line_number: line_num,
                            rule: "NEON_AI_SHADOW_SLOP",
                            offending_snippet: clean.to_string(),
                            explanation: "Detected high-saturation neon drop shadow, a classic AI template tell.".into(),
                            suggested_fix: "Replace with subtle ambient shadow (e.g. shadow-sm or ring-1 ring-white/10) or machined nested double-bezel.".into(),
                        });
                    }
                }
            }

            // Detect raw un-bordered backdrop blur
            if line.contains("backdrop-blur") && !line.contains("border") && !line.contains("ring-") {
                violations.push(SlopViolation {
                    line_number: line_num,
                    rule: "FLOATING_UNSTRUCTURED_BLUR",
                    offending_snippet: line.trim().to_string(),
                    explanation: "Floating glassmorphism blur card without an enclosing hairline border or concentric ring.".into(),
                    suggested_fix: "Add an enclosing hairline (e.g. border border-white/10) or use a solid machined surface.".into(),
                });
            }
        }

        violations
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catches_neon_glow_shadow() {
        let code = r#"<div className="rounded-xl p-4 bg-black shadow-purple-500/50">Glowing Card</div>"#;
        let v = GeometryDetector::scan(code);
        assert!(!v.is_empty(), "Should catch shadow-purple-500");
        assert_eq!(v[0].rule, "NEON_AI_SHADOW_SLOP");
    }

    #[test]
    fn test_catches_unbordered_blur() {
        let code = r#"<div className="backdrop-blur-md bg-white/5 p-4 rounded-xl">Blur card</div>"#;
        let v = GeometryDetector::scan(code);
        assert!(!v.is_empty(), "Should catch blur without border/ring");
    }

    #[test]
    fn test_allows_structured_bezel() {
        let code = r#"<div className="backdrop-blur-md bg-white/5 border border-white/10 rounded-2xl p-6">Machined card</div>"#;
        let v = GeometryDetector::scan(code);
        assert!(v.is_empty(), "Structured card with border must pass");
    }
}
