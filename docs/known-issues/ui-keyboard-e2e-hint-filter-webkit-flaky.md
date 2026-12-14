# The keyboard e2e test "a hint shows on keyboard focus: a filter of Largest" fails at times in WebKit

**Status:** open · **Updated:** 2026-12-14

## Symptom

`app/ui/e2e/keyboard.spec.ts`, "a hint shows on keyboard focus: a filter of Largest", fails at times in WebKit only. It
failed once in a full run of plan 064's last step, in 2 of 60 repeats of the test alone on that branch, and in 2 of 120
repeats on an export of the base commit `4730530e` (before the plan). A rerun with the same code passes.

## Cause

Not found. The failure is the same on the base commit, so no change of plan 064 is the cause. A guess, not checked: the
hint of a filter appears after the keyboard focus lands, and WebKit under load looks before it is drawn.

## What was tried

Repeating the test alone, on the branch and on the base commit, to tell a change of the plan from a test that is flaky
already. Nothing was changed in the test.

## Options left

Wait for the hint with the test's usual wait instead of a single look, after finding what the test reads when it fails
(a trace of a failing repeat). Not done: the failures do not repeat on demand and a rerun passes.
