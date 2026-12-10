# 063/02 — The module device-backups

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** modules, testing, docs

## Goal

The crate `fresher-module-device-backups`: one category at High, one finding per local backup titled by the device's
name with its model, backup date and size, held back when changed lately, "could not tell" when its description
cannot be read. Design: [`../00-design.md`](../00-design.md), "The module".

## Steps

| #   | Step                                                                           | Status      | Modules               |
| --- | ------------------------------------------------------------------------------ | ----------- | --------------------- |
| 01  | [The crate, its descriptor, texts and catalogue page](./01-crate-and-texts.md) | 🔨 in progress | modules, docs         |
| 02  | [The decision table and the description](./02-decision-table.md)               | 🔨 in progress | modules               |
| 03  | [Reading Info.plist, the report and the fixture homes](./03-reading-and-report.md) | 🔨 in progress | modules, testing, docs |

01 runs in parallel with [01/01](../01-property-lists/01-reader-in-core.md); 02 after 01 (same crate), in parallel
with [01/02](../01-property-lists/02-property-list-fact.md); 03 after 01/02 and 02.

## Conclusions

Not yet.
