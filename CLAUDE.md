# slop-guard

A deterministic, mathematical Anti-AI-Slop gate and Claude Code mod that enforces senior-developer design standards before files are written.
Stack: Rust 1.96 (core engine), TypeScript / Node-API (Claude Code mod adapter).

## Project goal
A zero-dependency, sub-millisecond linter and Claude Code tool hook that detects generic AI aesthetic patterns (unmotivated violet-cyan mesh gradients, floating glassmorphism blur without bezel geometry, and high-entropy color sprawl) and blocks tool writes with actionable remediation steps.

## Directory map
```
slop-guard/
  CLAUDE.md             project contract & instructions
  PROGRESS.md           session save-file & verified facts
  README.md             documentation & usage
  Cargo.toml            Rust engine manifest
  src/
    main.rs             CLI entry point (slop-guard check)
    lib.rs              core library exports
    color/
      mod.rs            color space representations
      oklab.rs          RGB to OKLab perceptual projection & delta E
      tokens.rs         Tailwind / CSS hex / rgb parser
    detector/
      mod.rs            detection coordinator & report generator
      gradient.rs       Slop Vector detection in color ramps
      entropy.rs        palette entropy & token budget scorer
      geometry.rs       concentric bezel & radius validation
  mod/                  Claude Code plugin adapter
    .claude-plugin/
      plugin.json       plugin manifest
    hooks/
      hooks.json        Claude hook registration
      register.ts       on('tool.call', ...) interceptor
  tests/                integration fixtures & tests
```

## Stack
- Rust 1.96: pure mathematical engine, zero heavy runtime, fits in 0MB VRAM.
- TypeScript / Node 24: Claude Code hook adapter using `child_process.execFileSync` (Path A architecture).

## Build / run commands
- Setup: `cargo build --release`
- CLI check: `./target/release/slop-guard check <file>`
- Pipe diff: `git diff | ./target/release/slop-guard check --stdin`
- Test: `cargo test -q`

## Current status
- Done: Phase 0 (scaffold), Phase 1 (OKLab engine), Phase 2 (CLI), Phase 3 (Claude Mod). Public repo pushed to https://github.com/sssssaud/slop-guard (tag phase-3-working).
- Pending: Phase 4 (community / marketplace rollout).
- Blockers: None.
