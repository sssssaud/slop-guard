//! Token & Hex Parser to resolve Tailwind classes and raw CSS colors to Srgb

use super::oklab::Srgb;

/// Attempts to parse a 3, 6, or 8-digit hex string (with or without `#`)
pub fn parse_hex(hex: &str) -> Option<Srgb> {
    let clean = hex.trim().trim_start_matches('#');
    match clean.len() {
        3 => {
            let r = u8::from_str_radix(&clean[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&clean[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&clean[2..3], 16).ok()? * 17;
            Some(Srgb::from_u8(r, g, b))
        }
        6 | 8 => {
            let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
            let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
            let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
            Some(Srgb::from_u8(r, g, b))
        }
        _ => None,
    }
}

/// Resolves standard Tailwind color tokens to Srgb
pub fn resolve_tailwind_token(token: &str) -> Option<Srgb> {
    let clean = token.trim().to_lowercase();
    match clean.as_str() {
        // Pure Neutrals
        "black" => Some(Srgb::from_u8(0, 0, 0)),
        "white" => Some(Srgb::from_u8(255, 255, 255)),
        "transparent" => None,

        // Zinc / Slate / Gray / Neutral / Stone
        t if t.starts_with("zinc-")
            || t.starts_with("slate-")
            || t.starts_with("gray-")
            || t.starts_with("neutral-")
            || t.starts_with("stone-") =>
        {
            // Neutrals map to near-achromatic values
            if t.ends_with("-950") {
                Some(Srgb::from_u8(9, 9, 11))
            } else if t.ends_with("-900") {
                Some(Srgb::from_u8(24, 24, 27))
            } else if t.ends_with("-800") {
                Some(Srgb::from_u8(39, 39, 42))
            } else if t.ends_with("-700") {
                Some(Srgb::from_u8(63, 63, 70))
            } else if t.ends_with("-500") {
                Some(Srgb::from_u8(113, 113, 122))
            } else if t.ends_with("-100") {
                Some(Srgb::from_u8(244, 244, 245))
            } else if t.ends_with("-50") {
                Some(Srgb::from_u8(250, 250, 250))
            } else {
                Some(Srgb::from_u8(82, 82, 91))
            }
        }

        // Violet / Purple / Indigo (AI Slop core zone)
        "purple-500" => Some(Srgb::from_u8(168, 85, 247)),
        "purple-600" => Some(Srgb::from_u8(147, 51, 234)),
        "purple-700" => Some(Srgb::from_u8(126, 34, 206)),
        "indigo-500" => Some(Srgb::from_u8(99, 102, 241)),
        "indigo-600" => Some(Srgb::from_u8(79, 70, 229)),
        "indigo-700" => Some(Srgb::from_u8(67, 56, 202)),
        "violet-500" => Some(Srgb::from_u8(139, 92, 246)),
        "violet-600" => Some(Srgb::from_u8(124, 58, 237)),
        "fuchsia-500" => Some(Srgb::from_u8(217, 70, 239)),
        "fuchsia-600" => Some(Srgb::from_u8(192, 38, 211)),

        // Cyan / Blue / Sky
        "cyan-400" => Some(Srgb::from_u8(34, 211, 238)),
        "cyan-500" => Some(Srgb::from_u8(6, 182, 212)),
        "sky-400" => Some(Srgb::from_u8(56, 189, 248)),
        "sky-500" => Some(Srgb::from_u8(14, 165, 233)),
        "blue-500" => Some(Srgb::from_u8(59, 130, 246)),
        "blue-600" => Some(Srgb::from_u8(37, 99, 235)),

        // Emerald / Green / Teal
        "emerald-500" => Some(Srgb::from_u8(16, 185, 129)),
        "green-500" => Some(Srgb::from_u8(34, 197, 94)),
        "teal-500" => Some(Srgb::from_u8(20, 184, 166)),

        // Orange / Amber / Red / Yellow
        "orange-500" => Some(Srgb::from_u8(249, 115, 22)),
        "amber-500" => Some(Srgb::from_u8(245, 158, 11)),
        "yellow-500" => Some(Srgb::from_u8(234, 179, 8)),
        "red-500" => Some(Srgb::from_u8(239, 68, 68)),

        // Arbitrary hex wrapped in brackets e.g. [#FF5400]
        t if t.starts_with('[') && t.ends_with(']') => {
            parse_hex(&t[1..t.len() - 1])
        }

        // Generic color prefixes (e.g. purple-400, indigo-400)
        t if t.starts_with("purple-") => Some(Srgb::from_u8(147, 51, 234)),
        t if t.starts_with("indigo-") => Some(Srgb::from_u8(79, 70, 229)),
        t if t.starts_with("violet-") => Some(Srgb::from_u8(124, 58, 237)),
        t if t.starts_with("fuchsia-") => Some(Srgb::from_u8(192, 38, 211)),
        t if t.starts_with("cyan-") => Some(Srgb::from_u8(6, 182, 212)),
        t if t.starts_with("pink-") => Some(Srgb::from_u8(236, 72, 153)),
        t if t.starts_with("rose-") => Some(Srgb::from_u8(244, 63, 94)),

        _ => parse_hex(clean.as_str()),
    }
}
