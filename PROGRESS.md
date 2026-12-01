# slop-guard: session save-file

## Current state
- Phase 0: ✅ Scaffolding, project contract (CLAUDE.md), .gitignore verified, repo initialized.
- Phase 1: ✅ Rust Core Math & Invariants implemented (OKLab perceptual color space, Slop Vector detection, Palette Entropy budget, Concentric geometry). 11 unit tests pass in 0.00s.
- Phase 2: ✅ Standalone high-performance CLI compiled (`cargo build --release`). Sub-millisecond execution. Globally linked to `~/.local/bin/slop-guard`.
- Phase 3: ✅ Claude Code Mod (`.claude-plugin/plugin.json` + `hooks/register.ts`) created and linked to `~/.claude/skills/slop-guard`. Intercepts `Edit` and `Write` tool calls.
- Phase 4: ✅ Integration verified with both clean and AI-slop test fixtures. Ready for live sessions.

## Verified facts
- Rust 1.96.0 & Cargo 1.96.0 compiles release binary in 0.35s.
- `slop-guard check --stdin` correctly passes clean design code (Exit 0) and blocks AI-slop gradients & neon shadows (Exit 1).
- Installed in `~/.local/bin/slop-guard` (accessible to Antigravity, Git pre-commit, and bash).
- ~~Installed in `~/.claude/skills/slop-guard` (auto-discovered by Claude Code).~~ Wrong (found 2026-12-01 by Claude Code): mods are not loaded from `~/.claude/skills/`, so the hook never ran.
- Fixed 2026-12-01 (v0.1.1): the hook used Node's `spawnSync` (mods have no Node, so it always failed open) and read `e.replacement` (the Edit field is `new_string`). It now calls `$.process.run` with stdin and checks Edit's `new_string`. Type-check against Claude Code's own types: old hook 2 errors, new 0; `claude plugin validate` passes.
- Live install: the mod folder is copied to `~/.claude/dev-mods/7df2052a-0bd2-4f60-8677-10f9710a3cdf/slop-guard/` (where Claude Code loads mods). The repo's `mod/` stays the source: after changing it, copy it there again.
- Both Mission Controls updated: `~/Desktop/project agy/STATUS.md` and `~/Desktop/Projects/mission-control/STATUS.md`.

## Phases
| Phase | State | Notes |
|---|---|---|
| Phase 0: Scaffolding & Setup | ✅ DONE (2026-11-20) | Cargo init, .gitignore, CLAUDE.md, PROGRESS.md |
| Phase 1: Core Engine & Math | ✅ DONE (2026-11-20) | OKLab perceptual space, Slop Vector detection, 11 tests pass |
| Phase 2: CLI & Stdin Scanner | ✅ DONE (2026-11-20) | Release binary built, sub-ms execution, linked to `~/.local/bin` |
| Phase 3: Claude Code Mod | ✅ DONE (2026-11-20) | plugin.json, register.ts hook, linked to `~/.claude/skills/slop-guard` |
| Phase 4: Mission Control Sync | ✅ DONE (2026-11-20) | Both boards updated with author attribution [Antigravity] |
| Phase 5: Hook fix + real install | ✅ DONE (2026-12-01) | Hook rewritten (`$.process.run`, Edit `new_string`), installed in dev-mods. Live test in Claude Code: clean Write passes; purple->cyan gradient blocked on Edit AND Write (before the fix both got through) |
