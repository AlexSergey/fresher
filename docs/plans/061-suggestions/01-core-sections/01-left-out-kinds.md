# 061/01/01 — Split ForNow into Recent and NeedsStep

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** core, modules, testing

## What

- `LeftOutKind::ForNow` becomes `Recent` (held back only by time) and `NeedsStep` (held back until the user acts).
- Every module's `decide.rs` classifies its reasons; the contract tests list every reason with its kind.
- `LeftOutItem` and `LeftOutCount` gain `subject: Option<Text>` (the open app's name); counts add up per reason and subject.
- A step title per `NeedsStep` reason: `<module>.left-out.<reason>.step` ("Quit {subject} to free {size}").

## Interfaces

Produces: `LeftOutKind::{Recent, NeedsStep}`, `subject`, the step texts.

## Checks

`cargo nextest run -p fresher-core` and every module crate; the contract tests; clippy, fmt.
