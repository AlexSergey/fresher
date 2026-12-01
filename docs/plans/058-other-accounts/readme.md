# 058 — Other accounts on the Mac, named on the map

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, system, engine, testing,
app/tauri, app/ui, sandbox, e2e, docs

Approved by the user on 2026-12-01, every agent's call of the draft accepted as written; built from the same day.

## Goal

When the Mac has other accounts and the scan leaves at least 1 GB of the home's volume unmeasured, the disk card says
so in plain words under its legend: which accounts there are, that their files are most likely a large part of that
space, and what to do (log in as each and run Fresher there; System Settings → General → Storage shows their space).
The accounts are read without root and without a prompt, never from their files, and their names are never written
anywhere. The design, its decisions and the agent's calls: [`00-design.md`](./00-design.md). Branch
`feat/058-other-accounts`, squash-merged into `main` once, when plan 03 is done.

## Plans

| #   | Plan                                     | Status         | Depends on | What                                                                          |
| --- | ---------------------------------------- | -------------- | ---------- | ----------------------------------------------------------------------------- |
| 01  | [The accounts](./01-accounts/readme.md)  | ✔️ done        | —          | the reason and its texts in core, the `Accounts` port, its macOS adapter, fake |
| 02  | [The map's line](./02-line/readme.md)    | ✔️ done        | 01         | the engine adds the reason, the disk card shows it, e2e, gallery, sandbox     |
| 03  | [Docs and walk](./03-docs/readme.md)     | ✔️ done        | 02         | architecture, the privacy restriction, test cases, changelog, the idea        |

01, then 02, then 03.

## Finish

The affected tests (core, system, engine, app, e2e, UI, sandbox), the gallery baseline of the disk card's new story,
`npm run check:texts`, `npm run pre-push`; `npm run dev:sandbox -- other-accounts`: after a scan the disk card names
the world's two accounts, never the Mac's; `npm run dev` on a Mac with a second account names it.

## Conclusions

**Done on 2026-12-01, after the user's walk.** The user's word (translated): "yes, it looks good; the plan can be
closed".

**What was built**: when the Mac has other accounts and the home's volume has at least 1 GB unmeasured, the disk card
says so under its legend, led by an attention icon and the count and names in bold ("This Mac has 2 other accounts:
admin, anna."), then the advice: their files are most likely a large part of that space; log in as each and run
Fresher there; System Settings → General → Storage shows the space they take. The accounts are read at each scan's
commit from the folders under `/Users` and their owners (uid 501 or more, not the current user), without root, without
a prompt and without running a program; the names are never logged, journaled or recorded. The sandbox states its own
accounts (`[[case.account]]`) and never reads the Mac's.

**Changed on the walk**: the first build showed the line as one muted paragraph; the user asked for the count and the
names to stand out, so the text was split into a lead and an advice, the lead in bold after an amber attention icon.

**Learned**: the UI showed no remainder reasons before this plan, so the line became a note of its own on the card;
macOS's own label for this space could not be quoted, since the map's texts never say "Other". Two rare limits of
naming by home folders are a known issue (`app-other-accounts-named-by-home-folder`): a second folder of one owner,
and a deleted account's leftover home. The wording may overstate on a home-only scan, where the remainder always holds
apps and the system's data; left as designed, to revisit on testers' feedback.
