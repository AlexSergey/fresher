# 045 — Uninstall everything, and two copies of one app: design

**Status:** ✅ approved · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, macos,
system, cleaner, scanner, engine, testing, sandbox, e2e, app/tauri, app/ui, docs

The design the plans argue from. Written from the one-file draft of 2026-11-26, the user's delegation of its decisions
and a read-only research of the code on `feat/043-build-flags` (2026-11-27); the line numbers below are of that tree,
and each step reads its code again before it changes it.

## Intent

The user found two copies of one app on the Apps screen (2026-11-26, translated): "can we add an Uninstall button to
our Apps that really removes everything? As a separate plan, with the fix of the same size shown twice." The two rows
had one bundle id: version 26.3 in `/Applications` and an older 26.2 in `~/Applications`, left there months ago, both
"takes 1.4 GB". The bundles are about 1 GB each; the rest is the app's data in `~/Library`, shared by both copies and
counted on each row. The newer copy said "Removing this app needs an administrator", although its bundle is the
user's and `/Applications` is writable by the `admin` group the user is in.

Builds on plan [036](../036-uninstall/readme.md) (the uninstall, `MoveTogether`) and needs
[043](../043-build-flags/readme.md) (High offered again, so "everything" is offered).

## Goals

1. **Uninstall in sight.** An offered app's row has an **Uninstall…** button, not only its page. The choice of what
   goes (keep the settings, or everything) is made in the confirmation, "Remove everything" shown with its High mark
   and its list of files.
2. **"Everything" really is everything Fresher can prove.** The bundle, its caches, support folders, preferences
   (`ByHost` too), containers and application scripts, group containers of its team that no other installed app uses,
   saved state, logs, and the user's launch agents named after it or whose program is inside its bundle; small files
   among them too. One item, moved to the Trash together, put back together (plan 036's `MoveTogether`). A kind that
   cannot be proved stays out and is listed under "Deferred".
3. **Two copies, counted once.** The copy macOS opens carries the shared data; the other row shows only what is its
   own and says "An older copy of {app} {version}. Its settings are shared and stay." It offers only "Remove this
   copy".
4. **The right reason.** A user-owned bundle in `/Applications` is offered; the cleaner's rehearsal agrees with the
   row; and when one part of an uninstall cannot be removed, the confirmation names that part.

The draft's "the screen's total counts the shared data once" is dropped: the Apps screen shows no total (`AppsView`
is `{ apps, notice }`, `crates/core/src/apps/view.rs:244-261`; `apps-screen.tsx` renders rows only), so nothing adds
the rows up. Goal 3 is met on each row.

## Non-goals

- An administrator's removal: the app never elevates
  ([`../../restrictions/deletion-safety.md`](../../restrictions/deletion-safety.md), "No administrator rights"). An app
  that truly needs one stays not offered, with Show in Finder.
- A new module or a new cleanup category: the core's footprint, the engine's apps view and the UI change.
- Matching files by the app's **display name** (support folders, logs and crash reports named after it): not provable
  (a name is not an id; lookalikes), see "Deferred".
- The scan's ordinary findings: their access rule (`crates/scanner/src/tree/access.rs`, the owner's or the others'
  bit) keeps ignoring groups; only the bundle facts and the cleaner's check 8 learn them (fail closed for the rest).

## The findings (the causes, with their evidence)

From `NO_COMMIT/sdd/045-findings.md` (kept out of the repository); each cause gets a test that reproduces it, written
red first (plan 01).

### Cause 1: the parent's no-unlink flag read as a lock (the row's wrong reason)

- The text the user saw is the row's offer, `core.apps.not-offered.needs-administrator`
  (`crates/core/locales/en.json:74`), decided from the bundle's own entry and its parent folder only
  (`list::row`, `crates/engine/src/apps/list.rs:110-118` → `NotOffered::of` → `Removability::of`).
- The facts come from `entry_facts` (`crates/system/src/bundle_facts/entry.rs:53-63`): `parent_writable =
  !parent_locked && parent.writable_by(user, groups)` with `parent_locked = parent.flags & (USER_LOCKS |
  SYSTEM_LOCKS | RESTRICTED) != 0`, and `SYSTEM_LOCKS = SF_IMMUTABLE | SF_APPEND | SF_NOUNLINK` (`entry.rs:12`).
- On the developer's Mac `ls -ldO /Applications` reads `drwxrwxr-x root admin sunlnk`; `~/Applications` carries no
  flag; the user is in group 80 (`admin`). `sunlnk` (`SF_NOUNLINK`, `0x0010_0000`) forbids unlinking or renaming the
  folder **itself**; it does not stop an entry inside it from being moved out. So every bundle in `/Applications`
  read as "needs an administrator", whatever the groups said, and the copy in `~/Applications` was offered: exactly
  the report.
- The existing test `a_bundle_in_a_locked_folder_is_not_removable` (`entry.rs:112-124`) asserts the wrong rule, and the
  "apps folder as macOS makes it" test (`entry.rs:161-170`) models it with `flags: 0`.

### Cause 2: the cleaner's check 8 never counts a group (the next wall)

- With cause 1 fixed, the rehearsal of the uninstall would refuse the bundle: `facts`
  (`crates/cleaner/src/guard/facts.rs:34-50`) takes write access from the owner's bit or the others' bit only ("a
  group is never assumed to include the user"); `/Applications` is `root:admin 0775`, its others' bit is `5`, so
  `NotRemovable { NeedsAdministrator }`, and "a part the rehearsal refuses leaves the whole item out"
  (`crates/engine/src/apps/uninstall.rs:26`). The user would see "Only an administrator can remove this" in the
  confirmation.
- Check 8 also never reads the parent's flags at all: a parent locked by the user lets the move fail at the system
  call, after the rehearsal agreed. The shared rule (design, section 1) closes that too.
- Plan 036's tests never reached it: every sandbox and e2e tree is the user's own folder.

### Possible, not this Mac (kept as tests, not changed)

- **The groups not read**: `id -G` failing leaves no group for the run (`bundle_facts/mod.rs:105-113`, logged "the
  user's groups cannot be read"). Fail closed, correct; its test stays.
- **A read-only bundle** (mode 0555, some updaters strip `w`): moving a folder to another folder needs write on the
  folder itself (its `..` entry changes), so "not removable" is right; the reason is not "an administrator" but the
  bundle's own mode. Out of scope here (no new reason); the confirmation names the part (goal 4) when a part is it.
- **Not causes**: the owner (the user's bundle), missing facts (they give `Unmeasured`, not this text), a root-owned
  part or the receipts (not read for the row's offer).

### The sandbox cannot state them

The sandbox's bundle facts come from `BundleReader::stated()` (no runner, so no group) wrapped in `StatedInstalledApps`,
which overrides only the bundle's own finished facts (`crates/testing/src/stated_apps.rs:61-80`); the parent's owner,
group, mode and flags cannot be stated, and the cleaner reads the real `Metadata` of a folder a test cannot make
root-owned. Stating them would need a lens over the parent's raw access in two crates and a fake of the cleaner's
`lstat`: not cheap, and it would test the lens, not the rule. So both causes are proved by **pure-function tests over
plain values** (the parent `root:admin 0775 sunlnk`, the user 501 in `[20, 80]`, the bundle `501 0755`) and by
**the user's walk on the real Mac** (plan 04), the only place with a real root-owned `sunlnk` folder (agent's call 3).

### Twins today

- Each copy is its own `InstalledApp` (`crates/core/src/system/apps.rs:9-26`). `footprint::kept`
  (`crates/engine/src/apps/footprint.rs:157-190`) marks every id-named part `KeptReason::Shared` on **both** rows
  (another installed app at another path owns the id), and an own-team group container `TeamShared` on both (the twin
  has the same team).
- `list::summary` (`list.rs:133-164`) sums the bundle and every shown part, kept ones included: the shared data is on
  both rows. The page (`page.rs:15-50`) lists every part; kept parts never go, so "everything" on either copy leaves
  the shared data, and nothing says why the two rows are alike.
- No version comparator exists in the workspace.

## Design

### 1. One rule for an entry's facts (plan 02, steps 01 and 02)

A pure function in the core, used by the bundle facts and by the cleaner's check 8, so the row and the rehearsal can
never disagree again (agent's call 1):

```rust
// crates/core/src/stat_access.rs (new), exported from fresher_core.

/// An entry's owner, group, permission bits and BSD file flags, as `lstat` reads them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatAccess {
    pub uid: u32,
    pub gid: u32,
    /// The mode's permission bits (`0o7777`).
    pub mode: u32,
    /// `st_flags`.
    pub flags: u32,
}

/// The facts of an entry of `kind` with the access `entry`, in a folder with the access `parent`, for `user` in
/// `groups`. Nothing is opened to find out.
pub fn entry_facts(entry: StatAccess, kind: EntryKind, parent: StatAccess, user: u32, groups: &[u32]) -> EntryFacts;
```

The rule, exactly:

- **Write by the mode bits**: the owner's bit (`0o200`) when `uid == user`; else the group's bit (`0o020`) when
  `groups` holds `gid`; else the others' bit (`0o002`). An access list never counts (fail closed).
- **The parent lets an entry out** (`parent_writable`) when it is writable by the mode bits and none of these flags is
  set on it: `UF_IMMUTABLE` (`0x2`), `UF_APPEND` (`0x4`), `SF_IMMUTABLE` (`0x2_0000`), `SF_APPEND` (`0x4_0000`),
  `SF_RESTRICTED` (`0x8_0000`). An immutable folder's entries cannot change; an append-only folder's entries cannot be
  removed; a restricted one is the system's. **`SF_NOUNLINK` (`0x10_0000`) on the parent is not among them**: it
  forbids removing or renaming the parent itself, not its entries. macOS has no user no-unlink flag.
- **The entry itself**: `user_immutable` = `UF_IMMUTABLE | UF_APPEND`; `system_immutable` = `SF_IMMUTABLE | SF_APPEND |
  SF_NOUNLINK` (an entry with `sunlnk` cannot be moved: it stays Protected); `restricted` = `SF_RESTRICTED`;
  `owned_by_user = uid == user` (so a sticky parent, which lets only an entry's owner or the folder's remove it, never
  lets more out than this); `folder_writable` = writable by the mode bits for a folder, `true` for any other kind (a
  folder moved to another folder has its `..` entry changed).
- The flag constants move into this file, named after `<sys/stat.h>`; the copies in `bundle_facts/entry.rs` and
  `guard/facts.rs` go.

Users: `bundle_facts/entry.rs` maps its `Access` onto `StatAccess` and calls `entry_facts(.., EntryKind::Folder, ..)`
(a bundle is a folder); check 8 builds both from the handle's and the parent's `Metadata` (`uid`, `gid`, `mode`, the
flags, 0 off macOS) and calls it with the user's groups (section 2).

### 2. The user's groups for the cleaner (plan 02, step 02)

- A port in the core (`crates/core/src/ports.rs`): `pub trait UserGroups: Send + Sync { fn groups(&self, cancel:
  &CancelToken) -> Vec<u32>; }`. An empty list means no group counts (fail closed).
- `fresher-system` gains `IdGroups` (`crates/system/src/bundle_facts/groups.rs` grows into it): the `id -G` read of
  today through a `CommandRunner`, kept once read; a failure is kept until `start_run` and retried then; a cancelled
  read is not kept (today's behaviour, moved out of `BundleReader`). `IdGroups::none()` answers nothing (what
  `BundleReader::stated()` means today).
- `BundleReader` takes an `Arc<dyn UserGroups>` instead of reading them itself; `CleanerPorts` gains `groups:
  Arc<dyn UserGroups>`; `GuardContext` carries the list read once per rehearsal and once per act (not per path).
- `app/tauri/src/compose.rs` builds one `IdGroups` over the Mac's runner and hands the same `Arc` to the bundle reader
  and the cleaner; sandbox mode (`app/tauri/src/sandbox.rs`) hands `IdGroups::none()` to both (the sandbox's folders
  are the developer's own: no group is needed, and none is stated). `fresher-testing` gains `FixedGroups(Vec<u32>)`.
- Nothing runs at start: the groups are read at the first bundle measured or the first check 8 (rule 10).

### 3. The refused part is named (plan 02, step 03)

- `LeftOut` (`crates/core/src/cleanup/plan.rs:288`) gains `part: Option<PathBuf>`: for an item of several paths
  (`MoveTogether`), the part the guard refused; `None` for any other item. The guard's parts loop
  (`crates/cleaner/src/guard/mod.rs:135-160`) already knows the index; its refusal carries the path out.
- The confirmation's left-out line then reads "{title}: {reason} ({part, from ~})" (`ui.confirm.refused-part`), so "Only an
  administrator can remove this" says which file. The core gives the path; the UI shortens it from `~` with the
  existing path helper.

### 4. The copy macOS opens (plan 02, step 04)

A version comparator and the carrier's choice, pure, in the core beside `InstalledApp`
(`crates/core/src/system/version.rs`, new):

- `compare_versions(a: Option<&str>, b: Option<&str>) -> Ordering`: split on `.`; each segment's leading ASCII digits
  as a `u64` (more than 19 digits: unreadable), then its tail; numbers compare first; at equal numbers a segment with
  a tail (`2b1`) is older than one without (`2`), two tails compare as text; missing segments are `0` (`26.2` equals
  `26.2.0`). A version that is `None`, empty or does not start with a digit is older than any readable one; two
  unreadable ones are equal (agent's call 5).
- `carrier(copies: &[&InstalledApp], applications: &Path) -> usize`: the newest by `version`
  (`CFBundleShortVersionString`), then by `build` (`CFBundleVersion`), both with `compare_versions`; at equal versions
  the copy directly in `applications` (`KnownFolder::Applications`, `/Applications`); then the path with fewer
  components; then the path's byte order (total, so the same list always gives the same carrier).
- Only **listed** copies of one bundle id count (`list::is_listed`): a system copy or one deeper than the apps folders
  never carries.

### 5. Twins in the footprint and on the row (plan 02, step 05)

- **The twin marker.** `KeptReason` gains `SharedWithCopy`: "Another copy of this app uses it, so it stays."
  (`core.apps.kept.shared-with-copy`), distinct from `Shared` (a helper id another app has, an incomplete scan): the
  size rule depends on it (agent's call 7).
- **`footprint::kept`.** The copies of the app are the listed installed apps with its bundle id at another path. A
  part named by the id, or an own-team group container, that only the copies share (no other installed app owns the
  id, the id is not foreign, the scan is complete, and for a group container no installed app of another bundle id has
  the team):
  - on a **non-carrier**: `SharedWithCopy`;
  - on the **carrier**: not kept when every other copy is offered now (section 6), so it goes with Everything (and
    never with KeepData: `FootprintItem.keep_data` is false for it, whatever its kind); else `SharedWithCopy` there
    too (fail closed: the data stays while a copy Fresher cannot remove exists).
  The `Shared`, `TeamShared` and other reasons are unchanged and come first.
- **The row** (`list::summary`): a non-carrier leaves its `SharedWithCopy` parts out of `sizes` and `parts`; its
  `summary` text is `core.apps.summary.older-copy` "An older copy of {app} {version}. Its settings are shared and
  stay." when its version compares older than the carrier's, else `core.apps.summary.other-copy` "Another copy of
  {app} {version}. Its settings are shared and stay." (equal versions: the other one is in `/Applications`). The
  carrier's row counts the shared data, once, and never the other copy's bundle.
- **The storage attribution** (`crates/engine/src/storage/attribution.rs:111-119`, `ids`) gives a twin id to the
  carrier instead of the first index, so no other screen attributes the shared data to the older copy.

### 6. Twins on the page and in the uninstall (plan 02, step 06)

- **`FootprintKind::OtherCopy`** (new, `core.apps.part.other-copy` "Another copy of the app", danger Medium, goes
  only with Everything): on the carrier's page, each other copy's bundle is an item of this kind, listed right after
  the bundle, with its own path and sizes, when the carrier's Everything takes the shared data (section 5). It is
  never counted in the carrier's row (it has its own row) but is counted in the Everything choice (it goes). It has no
  place in `PLACES`; the places test leaves it out with the bundle (agent's call 8).
- **The ruling on the carrier's Everything** (open question 1): it takes the shared data **and** the other copies'
  bundles, in one `MoveTogether` item: the bundle, the other copies, then the parts, in the page's order; moved
  together and put back together. Nothing goes that the confirmation does not list. Each other copy must be offered
  now (its own row's offer, the running apps asked again), or the shared data stays (section 5). `MAX_PARTS` counts
  them all.
- **The non-carrier's page** shows its bundle and its own parts only (the `SharedWithCopy` parts are left out of
  `items`); its choices are one: `KeepData`, labelled `core.uninstall.choice.this-copy.label` "Remove this copy" with
  `.description` "Moves only this copy to the Trash. The other copy and the settings they share stay."
  (`ChoiceView::this_copy`). Its category stays `core.uninstall-keep-data` (Medium): no new category (agent's call 9).
- **Defence in depth.** `uninstall::prepare` refuses `Everything` for a non-carrier (`UninstallRefused { reason:
  NotOffered::OtherCopy }`, a new reason with its text "Remove the other copy's settings from the copy macOS opens.");
  `judge_again` re-chooses the carrier at confirm and refuses with `PlanGone` when it changed or when an other copy of
  the plan is no longer offered or not on disk as listed. The plan's roots add each other copy's apps folder (as
  `roots` does for the bundle's), and the App Management guard (`management::guards`) is asked for every bundle of the
  item. The bundles it guards go first in the item (the final review): a refused one ends the item before an
  unguarded bundle moved, and only a move of a guarded bundle teaches `Granted`.

### 7. Small Library files become nodes (plan 02, step 07)

The scan folds a file under 1 MiB no module asks for into its folder's size
([`../../deferred/uninstall-small-library-parts.md`](../../deferred/uninstall-small-library-parts.md), due after plan
036's walk: now). So a settings plist or a launch agent (a few KiB) is today never a part, and "everything" leaves it
behind. The apps view registers interests for its file places (`Preferences`, `Preferences/ByHost`, `LaunchAgents`,
`HTTPStorages`, `Cookies`) under its own id, as the engine does for the projects, so the walk keeps those files as
nodes. The scan changes, so the step runs plan 004's budget before and after (rule 4) and writes the numbers in plan
02's conclusions; the goldens that gain parts are rewritten with `UPDATE_GOLDEN=1`, each diff read. The deferred
file goes.

### 8. More places (plan 02, step 08)

From the findings' gap table, a kind becomes a place only when it is proved by the app's id or by its bundle path:

| Kind | New place | Proof | Goes with |
| --- | --- | --- | --- |
| Settings | `~/Library/Preferences/ByHost/<id>.<host uuid>.plist` | the exact id, then a UUID shape (`8-4-4-4-12` hex) or the 12 hex digits of the older form, then `.plist` (`NameShape::IdThenHost(".plist")`) | Everything |
| Container | `~/Library/Application Scripts/<id>` | the exact id; guarded as a container (kept `NeedsPermission` while other apps' data is not allowed) | Everything |
| LaunchAgents | `~/Library/LaunchAgents/<any>.plist` whose top-level `Program` string is an absolute path inside the app's bundle | the program path, read from the plist; an agent with only `ProgramArguments`, a relative or unreadable `Program`, or a link is not claimed | both |

- The launch agents are read once per scan into the system facts (`SystemFacts::launch_agents`,
  `fresher_system::launch_agents(folder: &Path) -> Vec<LaunchAgent>`, `LaunchAgent { plist: PathBuf, program: PathBuf
  }`): each regular `*.plist` file (not a link) of the user's `~/Library/LaunchAgents`, at most `MAX_PLIST`, through
  the system crate's own property list reader (top-level strings only: `Program` is one; no new dependency). In sandbox
  mode through the stated lens, as `SmallFiles`. Kept in the committed places beside `installed()`, so the apps view
  reads no disk.
- An agent whose program is inside a **non-carrier's** bundle is that copy's own part (not shared).
- Agents named after the id (`<id>[.more].plist`) stay found as today; one found both ways is listed once.

### 9. The UI (plan 03)

- **Mockup first** (03/01): `docs/mockups/0.2.0/apps-uninstall.dc.html`, on the design canvas, drawn first, approved by the user
  on 2026-11-27; 03/02 builds from it. It draws: the Apps list with an Uninstall… button on an offered row, a not-offered row (no
  button, its reason), the two copies (the carrier's size, the older copy's line and size); the confirmation with the
  choice at its top ("Remove the app, keep its settings and data" / "Remove the app and everything it left" with the
  High mark), its list of files below (the other copy among them for the carrier), the High tick; the older copy's
  confirmation with its one choice. Per the user's taste: the confirmation leads with a coloured bar of what goes by
  kind (a separator, then the list), never a bare list; headings say what to do.
- **What the mockup settles** (drawn 2026-11-27):
  - The row: the open action covers the name, the lines and the size; **Uninstall…** sits after the size, at the
    row's right end, outside the open action; a not-offered row keeps that column empty, so the sizes line up. "What
    it takes" stays under the lines.
  - The dialog (`Dialog` large, 720 px): the heading "Choose what goes, then confirm" with the plan's sentence
    (`ui.confirm.description`) under it once the plan comes; the choice as two equal segments, each its radio mark,
    label, danger badge, description and size, the chosen one ringed with the accent colour; then a card with "In all"
    and the plan's size, the danger badge with its meaning, the bar of what goes by kind and its legend (five kinds
    and "{count} more", two columns); the separator "What goes" (the Review's words); then the plan's group and item
    as `ConfirmDialog` draws them, the item's other files opened, the other copy's bundle the first of them; the High
    tick and "You get the space back when you empty the Trash." in the footer, then Cancel and "Yes, move to the
    Trash". No permanent choice (an uninstall goes to the Trash).
  - One choice (the older copy): its label is the heading; its description and size sit in one plain block where the
    control would be.
  - Reading after a switch: the choice stays, the card, separator and list give way to "Reading the list.", no High
    tick, the button off; the heading's sentence is left out until the plan comes.
  - Every item left out (a refused part refuses the whole item): the heading and the choice stay, then "Nothing here
    can be removed" with its sentence and the left-out list, the line `ui.confirm.refused-part`; only Cancel (not
    "Back to Review": the dialog opens from Apps).
  - The bar's sizes by kind are the core's: the chosen choice's sizes by kind, as `AppSummary.parts` gives the row's
    (`ChoiceView` gains `parts: PartSizes[]`, step 03/02 adds it in the core and the engine), so the UI sums nothing.
    The legend's "{count} more" reuses `ui.screen.largest.folders.legend-more`.
- **The uninstall dialog** (`product/uninstall-dialog/`, new, presentational): the choice as a segmented control (one
  choice: no control, its label as the heading), each with its description, size and danger; under it the plan's
  items as `ConfirmDialog` shows them today. Opening it prepares `keep-data` (the default); switching prepares the
  other choice again (`prepareUninstallPlan`, which replaces the pending plan) and the list waits ("Reading the
  list.", Confirm disabled) until the new plan comes. Confirm sends the plan shown, never another (agent's call 10).
- **The row** (`product/app-row/app-row.tsx`): an offered row gains a secondary button **Uninstall…** whose accessible
  name names the app (`ui.product.app-row.uninstall-label` "Uninstall {app}…"), beside the row's open action, not
  inside it (no nested interactive element; the mockup settles the layout). A not-offered row has no button.
- **The page** (`screens/apps/app-screen.tsx`): `UninstallChoices` goes; one **Uninstall…** button opens the same
  dialog. The footprint list stays.
- The choices for the dialog come from the core (`AppDetail.choices`, read with `get_app` when the dialog opens from
  a row); the UI decides nothing about which copy carries what.
- New texts (`app/ui/src/locales/en.json`): `ui.product.app-row.uninstall` "Uninstall…",
  `ui.product.app-row.uninstall-label`, `ui.uninstall-dialog.heading` "Choose what goes, then confirm",
  `ui.uninstall-dialog.reading` "Reading the list.", `ui.confirm.refused-part` "{reason} ({part})". Core texts of sections
  3, 5 and 6 in `crates/core/locales/en.json`.

### 10. Sandbox cases and e2e (plan 02, step 09; plan 03, step 04)

- `fixtures/sandboxes/uninstall.toml` gains, negatives first:
  - "an older copy offers only this copy" (Twin 1.0 in `home/Applications`, Twin 1.1 in `Applications`): its row's
    size is the bundle only, its text the older-copy line; `choice = "everything"` is refused;
  - "an agent whose program is outside the bundle stays" and "an agent with only program arguments stays";
  - "an app's ByHost settings of a look-alike id stay";
  then positives: "the copy macOS opens takes the shared data and the other copy with everything" (both bundles and
  `Application Support/com.example.Twin` trashed together); "everything takes the ByHost settings, the application
  scripts and the agent that runs from the bundle" (small files of a few KiB, now nodes).
  The case syntax gains `[case.uninstall] size = "<bytes>"` and `summary = "older-copy"` (`crates/sandbox/src/
  uninstall.rs`, `expected.rs`); the generated `EXPECTED.md` follows.
- Rust e2e (`crates/e2e/tests/uninstall.rs`): `a_second_copy_keeps_the_data` becomes "the older copy keeps the data,
  the carrier's everything takes it"; a test that the other copy is put back with the rest.
- UI e2e (`app/ui/e2e/apps.spec.ts`), axe, visual and the gallery: the row's button, the dialog's two choices, the
  older copy's row and dialog.

## Tests

- Core: `entry_facts`' every flag on the parent and on the entry, the group bit, the sticky parent; `compare_versions`
  and `carrier`; the serialized `KeptReason::SharedWithCopy`, `FootprintKind::OtherCopy`, `LeftOut.part`.
- System: `entry.rs`' cause 1 test (red in 01/01); `IdGroups`' read once, failure kept, retried at a new run;
  `launch_agents` on fixture folders (XML and binary plists, a link, an oversized file, `ProgramArguments` only).
- Cleaner: check 8 through the shared rule: the user's group bit counts, a parent locked by the user refuses (cause 2,
  red in 01/01, as a pure test of `facts` over `StatAccess` values and a fixture-tree test that the user's own
  group-writable folder still passes).
- Engine: twins in `footprint_tests.rs`, `list_tests.rs`, `page_tests.rs` and `uninstall_tests.rs` (the carrier's
  Everything with an other copy not offered keeps the data; a non-carrier's Everything is refused; a changed carrier
  at confirm is `PlanGone`); the new places; the small files' interests and the budget.
- Sandbox, Rust e2e, UI unit and e2e as section 10.

## Risks

- **A wider "everything".** The carrier's Everything now takes a second bundle. Every path is listed in the
  confirmation, the item is High, moved to the Trash together and put back together; the other copy must be offered
  now; judged again at confirm. A copy the user wants to keep is kept with "Remove this copy" on the other row, or
  KeepData on this one.
- **Groups are a fact of the session.** A user removed from `admin` while the app runs keeps the old list until the
  app restarts: the system call then fails and the item is reported as failed, nothing else moves. The groups are read
  again at the next run of the bundle facts only on failure (as today).
- **The scan's budget** (section 7): more nodes under four small folders; measured, and the step stops if a bar moves.
- **The walk removes a real app.** A development build removes nothing outside a sandbox, so the walk of the real
  copies needs a release build of the branch (open question 2); the Trash's put back restores both copies.

## Deferred

Written to `docs/deferred/uninstall-system-files.md` ("files kept under the app's name") in plan 04, each with why it
is not provable today:

- Caches, support folders and logs named after the app's **display name**, and crash reports
  `Logs/DiagnosticReports/<Name>_*`: a name is not an id, and look-alike names are common.
- `Preferences/<id>.<more>.plist` and `Caches/<id><suffix>`: `<id>.<more>` may be another app's id (`.Pro`, `.Beta`).
- The per-user cache folder under `/private/var/folders/<xx>/<hash>/C/<id>`: outside the home, protected but for the
  user's `T` (deletion safety), and the temporary files' module's ground.
- A launch agent whose program is named only in `ProgramArguments`: the property list reader reads top-level strings
  only.

## Open questions

1. **Should the carrier's Everything take the shared data while another copy exists?** Recommended: yes, and the
   other copy's bundle goes with it in the same item, listed in the confirmation (moved together, put back together),
   because the user asked for "really removes everything", and nothing goes that is not listed. The alternative: the
   carrier's Everything leaves the shared data (and the other copy) while another copy exists, and says so in the
   confirmation; the user removes the older copy first, then everything of the newer one.
2. **The walk of the real copies needs a release build** of the branch (a development build removes nothing outside a
   sandbox). Recommended: a local release build, Everything on the newer copy, then Put back from the Trash, then
   "Remove this copy" on the older one, then put back. The alternative: walk only the rows (offered, sizes, texts) on a
   development build and the removals in the sandbox.
3. **The deferred kinds** (above) stay out of "everything"; recommended as written.

## The user's decisions (2026-11-27)

- "Work autonomously with subagents, take the recommended decisions": the plan is approved by that delegation, and
  each open question above takes its recommendation. The user looks at the result at the walk (plan 04).
- The mockup of plan 03 is made first as planned, but the user is away: the UI is built from it, and the user
  approves or corrects it at the walk (superseded below).
- 2026-11-27, on the mockup (translated): "the mockup looks good". It is approved by the user on 2026-11-27.

## Decisions taken (recommended, 2026-11-27)

The user delegated the draft's decisions; each is also an agent's call to check below.

- The parent's `SF_NOUNLINK` does not stop removing a child entry; only locks that forbid changing the parent's
  entries count (section 1).
- The cleaner's check 8 counts the user's groups the same way as the bundle facts, through one shared pure function;
  the sandbox gains no facts (not cheap): pure tests plus the user's walk.
- The copy macOS opens carries the shared data: the newest version (`CFBundleShortVersionString`, then
  `CFBundleVersion`), at equal versions the one in `/Applications`, then the shorter path. The other copy shows only
  its bundle and its own parts, with "An older copy of {app} {version}. Its settings are shared and stay.", and offers
  only "Remove this copy". The shared data has its own kept reason, `SharedWithCopy`.
- The carrier's Everything takes the shared data and the other copy's bundle, listed in the confirmation (open
  question 1).
- No screen total on Apps: goal 3's "screen total" is dropped (the screen shows none).
- Uninstall… on an offered row and on the page; the choice is made in the confirmation; a mockup is approved first.
- Goal 2's kinds: only those proved by the id or the bundle path (section 8); the rest deferred.
- No administrator removal; no new module; no new category.

## Agent's calls (to check)

1. **One pure `entry_facts` in the core** (`StatAccess`), used by the bundle facts and check 8; the flag constants
   live there once.
2. **The parent's lock set** is `UF_IMMUTABLE | UF_APPEND | SF_IMMUTABLE | SF_APPEND | SF_RESTRICTED`; the entry's own
   `SF_NOUNLINK` stays "protected by the system".
3. **No sandbox facts for the parent or the groups**: pure tests and the user's walk prove causes 1 and 2.
4. **`UserGroups` is a port**, one `IdGroups` shared by the bundle reader and the cleaner; read lazily, never at start.
5. **The version comparator**: dotted numbers, a tail is older, missing segments are zero, unreadable is oldest.
6. **The carrier's ties**: build, then `/Applications`, then fewer path components, then byte order.
7. **`KeptReason::SharedWithCopy`** apart from `Shared`; on the carrier the shared parts go only with Everything.
8. **`FootprintKind::OtherCopy`** for the other copy's bundle on the carrier's page; counted in the choice, not the
   row.
9. **"Remove this copy" is `KeepData` relabelled** for a non-carrier, not a new choice or category.
10. **The dialog prepares again on a switch**: one plan pending at a time, the shown one is the confirmed one.
11. **`LeftOut.part`** names the refused part of an item of several paths.
12. **The storage attribution follows the carrier** for a twin id.
13. **Launch agents by `Program` only**, read once per scan into the committed places.

## Conclusions

See [`readme.md`](./readme.md), "Conclusions".
