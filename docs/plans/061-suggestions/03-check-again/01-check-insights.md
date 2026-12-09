# 061/03/01 — The command check_insights and its event

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** core, engine, modules, app/tauri

## What

- A command `check_insights(module)`: runs the module's describe step alone (Docker's CLI read), refused while a scan or a cleanup runs.
- The event `InsightsChanged { module, insights }` replaces that module's insights in the results.
- The Tauri command and the IPC binding.

## Interfaces

Produces: the command, the event, the binding.

## Checks

Engine tests with a scripted module; the Docker module's test with a mocked CLI; the IPC test.
