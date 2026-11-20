//! Palette Entropy & Token Sprawl Detector
//!
//! Enforces the Senior Developer / Agency standard:
//! A single screen or component must have at most ONE purposeful accent color
//! combined with neutral surfaces (Canvas, Surface, Ink).
//! Competing high-saturation hues (e.g., purple button + yellow badge + cyan card + red tag)
//! indicate chaotic AI-slop color sprawl.

use crate::color::resolve_tailwind_token;
use super::gradient::SlopViolation;

pub struct PaletteEntropyDetector;

impl PaletteEntropyDetector {
    /// Evaluates the total color budget across a file/diff
    pub fn scan(content: &str) -> Vec<SlopViolation> {
        let mut violations = Vec::new();
        let mut non_neutral_hues: Vec<(usize, String, f32)> = Vec::new(); // (line_num, token, hue_deg)

        for (idx, line) in content.lines().enumerate() {
            let line_num = idx + 1;
            let trimmed = line.trim();

            if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*') {
                continue;
            }

            // Extract tokens cleanly
            let tokens = line
                .split(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == '`' || c == '=' || c == '{' || c == '}' || c == '<' || c == '>')
                .filter(|s| !s.is_empty());

            for clean in tokens {
                let token_part = if clean.starts_with("bg-") {
                    Some(&clean[3..])
                } else if clean.starts_with("text-") {
                    Some(&clean[5..])
                } else if clean.starts_with("border-") {
                    Some(&clean[7..])
                } else if clean.starts_with("ring-") {
                    Some(&clean[5..])
                } else {
                    None
                };

                if let Some(token) = token_part {
                    // skip gradients (handled by GradientDetector)
                    if token.starts_with("gradient-") || clean.starts_with("from-") || clean.starts_with("to-") || clean.starts_with("via-") {
                        continue;
                    }
                    if let Some(srgb) = resolve_tailwind_token(token) {
                        let oklab = srgb.to_oklab();
                        // Only track saturated non-neutrals (chroma > 0.08)
                        if oklab.chroma() > 0.08 {
                            non_neutral_hues.push((line_num, clean.to_string(), oklab.hue_degrees()));
                        }
                    }
                }
            }
        }

        // Check for distinct hue clusters (separated by at least 45 degrees)
        let mut distinct_clusters: Vec<Vec<(usize, String, f32)>> = Vec::new();

        for item in non_neutral_hues {
            let hue = item.2;
            let mut added = false;
            for cluster in &mut distinct_clusters {
                if let Some(first) = cluster.first() {
                    let diff = (first.2 - hue).abs();
                    let circ_diff = if diff > 180.0 { 360.0 - diff } else { diff };
                    if circ_diff < 40.0 {
                        cluster.push(item.clone());
                        added = true;
                        break;
                    }
                }
            }
            if !added {
                distinct_clusters.push(vec![item]);
            }
        }

        // If there are 3 or more conflicting saturated hue clusters in the same snippet
        if distinct_clusters.len() >= 3 {
            let mut summary_tokens = Vec::new();
            for c in distinct_clusters.iter().take(4) {
                if let Some(first) = c.first() {
                    summary_tokens.push(format!("{} (line {})", first.1, first.0));
                }
            }

            let first_line = distinct_clusters[0][0].0;
            violations.push(SlopViolation {
                line_number: first_line,
                rule: "PALETTE_ENTROPY_OVERLOAD",
                offending_snippet: summary_tokens.join(", "),
                explanation: format!(
                    "Found {} competing high-saturation accent hues. Senior design requires max 1 purposeful accent + calibrated neutrals.",
                    distinct_clusters.len()
                ),
                suggested_fix: "Lock a 4-token palette: Canvas, Machined Surface, Contrast Ink, and ONE intentional Accent. Convert extraneous colors to neutral shades (e.g. zinc-800/zinc-200).".into(),
            });
        }

        violations
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catches_chaotic_color_sprawl() {
        let code = r#"
            <div className="bg-zinc-900">
                <button className="bg-purple-600 text-white">Action</button>
                <span className="text-cyan-400">Status</span>
                <div className="border-amber-500 p-2">Warning</div>
            </div>
        "#;
        let v = PaletteEntropyDetector::scan(code);
        assert!(!v.is_empty(), "Should catch 3+ conflicting saturated accents");
        assert_eq!(v[0].rule, "PALETTE_ENTROPY_OVERLOAD");
    }

    #[test]
    fn test_allows_single_accent_with_neutrals() {
        let code = r#"
            <div className="bg-zinc-950 text-zinc-100 border border-zinc-800 p-6">
                <button className="bg-orange-500 text-black px-4 py-2 rounded-full">Primary</button>
                <span className="text-zinc-400">Secondary label</span>
            </div>
        "#;
        let v = PaletteEntropyDetector::scan(code);
        assert!(v.is_empty(), "Single accent + zinc neutrals must pass");
    }
}
