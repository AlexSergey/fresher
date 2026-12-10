# 063/01 — Property lists in the core

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, system, docs

## Goal

A module can read a few values of a property list its matches showed, dates included, without opening a file
itself: the reader moves from `fresher-system` to `fresher-core`, learns dates, and the core offers
`SystemFacts::property_list`. Design: [`../00-design.md`](../00-design.md), "Core".

## Steps

| #   | Step                                                                         | Status      | Modules            |
| --- | ---------------------------------------------------------------------------- | ----------- | ------------------ |
| 01  | [The reader moves to the core and reads dates](./01-reader-in-core.md)       | 🔨 in progress | core, system       |
| 02  | [`SystemFacts::property_list`](./02-property-list-fact.md)                   | 🔨 in progress | core, docs         |

01 then 02. 01 can run in parallel with [02/01](../02-module/01-crate-and-texts.md).

## Conclusions

Not yet.
