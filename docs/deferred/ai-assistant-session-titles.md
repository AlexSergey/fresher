# AI assistant session titles

**Agreed:** 2026-12-01, by the agent in the user's autonomous run (plan 053; to check) · **Due at:** when an assistant
keeps an ended session's title outside its transcript, or the user asks

## What is postponed

Plan [053](../plans/053-ai-assistants-data/readme.md) titles each old session by its project and the day it was last
written. The user asked, "ideally", for the task each item belongs to. Claude Code keeps a session's title only in two
places: the file of a running session (`~/.claude/sessions/<pid>.json`, its `name`), which exists only while the
session runs (when it is left out anyway), and the transcript itself, which Fresher never reads (privacy: names, sizes
and times only).

## What doing it needs

A place outside the transcript that keeps an ended session's title (a later version of the tool may add one), checked
on a real install; or the user's decision to read the first lines of a transcript, with a privacy rule that the title
stays in memory, is never logged or journaled, and is shown only on the session's own row.
