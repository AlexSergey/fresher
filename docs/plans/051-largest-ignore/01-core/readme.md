# 051/01 — The core

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** engine, app/tauri, app/ui (bindings)

The design: [`../00-design.md`](../00-design.md).

## Steps

| #   | Step                              | Status         |
| --- | --------------------------------- | -------------- |
| 01  | [The node target and Browse](./01-node-target.md) | ✔️ done        |

## Conclusions

Built as designed: `IgnoreTarget::Node` resolved by the helper `reveal_node` uses, so the IPC takes an id, never a
path, and the ignore added is the one path ignore Scan uses; Browse leaves ignored rows out of its page and its total.
