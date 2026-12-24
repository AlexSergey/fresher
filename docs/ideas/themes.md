# Themes

**Since:** 2026-12-04

## Problem

The app has one look, dark ("Graphite and Iris"). Some people want a light one, and a theme may be more than new
colours: it may bring components that look different, even a different form for the same data.

## Direction

- A theme is first a block of the semantic tokens under `:root[data-theme='<name>']`; components already use only
  those tokens (plan [059](../plans/059-theme-groundwork/readme.md) lays the slot and the check).
- A theme that redraws a component keeps its props: a `design/` component behind its props, a `product/` component
  behind its props. The data and the logic stay in the core, `state/` and the screens' hooks, so a theme only changes
  the drawing.
- The window's own appearance is fixed to dark (`theme` in `tauri.conf.json`), for the sidebar's material: a light theme
  changes it together with the tokens.
- Open: light following the system's appearance or a setting; which forms a theme may change (the disk ring, the tile
  layout, the sidebar); how the gallery shows every theme.
