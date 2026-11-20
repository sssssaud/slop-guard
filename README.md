# slop-guard

A deterministic, high-performance aesthetic linter and Claude Code tool hook designed to eliminate AI visual slop before code hits disk.

## Why slop-guard?
LLMs default to the statistical median of their training data when generating CSS, Tailwind, or video scripts—resulting in generic "AI vibe-coded" designs:
- High-saturation violet-to-cyan mesh gradients (`from-purple-500 to-indigo-600`)
- Floating cards with unmotivated `backdrop-blur-md` without nested bezel geometry
- Chaotic color sprawl (high palette entropy) with 4+ competing accents

`slop-guard` transforms design rules from soft prompt guidelines into **hard, mechanical gates** using perceptual color science (OKLab color space) and AST token analysis.

## Architecture
- **Core Engine (Rust)**: Sub-millisecond mathematical analysis of color vectors, palette entropy, and concentric container geometry.
- **Claude Code Mod (TypeScript)**: Intercepts `Edit` and `Write` tool calls in Claude Code and denies writes containing detected slop.
- **Antigravity / CLI Hook**: Standalone binary for git pre-commit hooks and CI/CD validation.

## Usage
```bash
# Check a specific file
slop-guard check src/App.tsx

# Check diff from stdin (Git / Hook)
git diff | slop-guard check --stdin
```
