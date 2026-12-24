# A read-only interface for AI coding agents

**Since:** 2026-12-10

## Problem

Developers run AI coding agents that build images, install packages and download models. An agent cannot tell
whether the disk has room for an 18 GB build, or what the user could free first; it guesses with `du` and `df`, or
suggests `rm -rf` on its own.

## Direction

- A local Model Context Protocol server over stdio, started by the agent's client, no network, no listening port.
- **It only reads**, like the [command-line report](./command-line-report.md), and shares its core: the disk's free
  space, the categories with sizes and danger levels, "is there room for N GB, and what could free it".
- **It never deletes**, not even "after approval": the answer ends with "open Fresher to clean", and the user picks and
  confirms in the app as always ([`../rules.md`](../rules.md); "Nothing without the user").
- Paths and folder names it returns are data for the agent: control characters stripped and names shortened, so a
  folder's name cannot carry instructions to the agent.

## From users (2026-12-24)

A reader of a post about the app asked for a CLI and a skill: tell the assistant "clean up", and it works out by itself
what can go and what is dangerous. What fits: a skill (a text file of instructions) that runs the
[command-line report](./command-line-report.md), explains the categories and their danger levels, and sends the user to
the app to clean. What does not: the assistant deleting by itself. With the report in place anyone can write such a skill.

Open questions:

- Is a skill over the command-line report enough, so that no server is needed at all?
- Does it scan on each question, or answer only from the last scan the user ran in the app (no disk reading without a
  user's press)?
- One binary with the command-line report, or a separate one? How is it installed (the app bundle, the Homebrew cask)?
- Should it be off until the user turns it on in Settings?
