# 010/01/02 — Categories in a point: the whole, the empty, by status

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, store, engine, modules, docs

Design: [`../00-design.md`](../00-design.md), sections 1, 2 and 5. Why: a category's size in a point is what Clean up
offers. It changes when an app is closed or a project turns old, with nothing added to the disk. New points also keep
what does not change then. This step only writes it; step 04 reads it.

## Files and interfaces

- `crates/core/src/category.rs`: `CategoryDescriptor` gets `by_status: bool`, false by default, off the IPC and the
  bindings exactly as `revision` is (`#[serde(skip)]`, `#[ts(skip)]`):

  ```rust
  /// This category, filled by what its items are (an app removed, a version out of use), not only by new bytes: it
  /// is never said to grow.
  #[must_use]
  pub const fn counted_by_status(mut self) -> Self
  pub const fn by_status(&self) -> bool
  ```

- The modules mark exactly these ten, where each builds its descriptors: `app-leftovers.caches`,
  `app-leftovers.settings`, `app-leftovers.data`, `jetbrains.uninstalled`, `unused-toolchains.node`,
  `unused-toolchains.rust`, `ai-assistants.sessions`, `downloads.installers`, `local-ai-models.ollama`,
  `stale-projects.rust-build-cache`. Where a module
  builds its categories from a table, the mark is a fact of the table or a `matches!` on the id, as the icon is.
- `crates/core/src/point.rs`:

  ```rust
  pub struct PointCategory {
      // the fields of today; `size` stays what Clean up offers
      /// Everything the scan saw of the category: offered, held back, left out, not removable.
      pub whole: PointSize,
      /// A number made from the ignored paths that took findings out of it, and from the places passed over for lack
      /// of access that may hold some; `None` when there is neither.
      pub without: Option<u32>,
  }
  /// A category that was looked for in full and holds nothing.
  pub struct PointEmpty { pub id: CategoryId, pub revision: u32 }
  // ScanPoint, after `categories`:
  pub empty: Vec<PointEmpty>,
  ```

  `categories` now also lists a category with nothing offered (`size` zero) whose `whole` has bytes or is partial.
- `crates/store/src/points/lines.rs`: `StoredCategory` gets `whole: Option<SizeForm>` and `without: Option<u32>`,
  `StoredPoint` gets `empty: Vec<StoredEmpty>` (`{ id, revision }`, public like `StoredCategory`). All with
  `#[serde(default)]`, and skipped when `None` or empty. Getters in `view.rs`: `whole() -> Option<PointSize>`,
  `without() -> Option<u32>`, `empty() -> &[StoredEmpty]`, `id()`, `revision()`. `VERSION` stays 1.
- `crates/engine/src/fingerprint.rs` (new):
  `pub(crate) fn fingerprint(reasons: &BTreeSet<String>) -> Option<u32>`: `None` for an empty set, else the high 32
  bits of `fresher_core::stable_hash` over the reasons joined by a newline.
  `pub(crate) fn path_reason(path: &Path, home: &Path) -> String`: `path:` and the path relative to the home (the
  whole path when it is outside).
- `crates/engine/src/results.rs`:
  - `limit` also takes the categories the access makes **unavailable** and keeps them: `session.rs` passes both sets
    (`Availability::Limited` as today, and `Availability::Unavailable`).
  - `pub(crate) fn wholes(&self, seen: &Seen, counts: impl Fn(&Finding) -> bool) -> BTreeMap<CategoryId, Sizes>`.
- `crates/engine/src/seen.rs` (new): `Seen`, what the point needs of a running scan beside the findings: each left-out
  with its path, the items not judged, and the categories known in part. The scan's output holds it; it is gone with the
  scan.
- `crates/core/src/module.rs`, both empty by default, nothing is shown for either:
  - `FindingSink::not_judged(&mut self, _category: CategoryId, _path: &Path) {}`: the item may belong to the category,
    could not be judged, and is in no finding and no left-out of it;
  - `FindingSink::known_in_part(&mut self, _category: CategoryId) {}`: what was told of the category is not everything,
    and no item says what is missing.
- `crates/engine/src/point.rs` fills the new fields.

## Rules

- **`whole`** of a category is the sum of:
  - the sizes of its shown findings `counts` keeps (the scope `of_scan` uses today), offered, held or not removable,
    each with its **own** sizes (not the claims'), a finding at or below another finding of the **same** category left
    out; a finding about a tool's object adds its sizes;
  - the sizes of its left-outs of this scan, of every kind, `Kept` too, but those at or below an ignored path. Each
    counts as reported: a module never reports one inside its own finding.
  The weakest completeness wins; a limited category is partial, as its `size` is, and so is one known in part. Every category of a
  module is known in part when a place of the module's interests was not read: the
  walk says `Unread`, or `NotScanned` and the place is one passed over for lack of access, or below one. A place below a
  folder folded to fit the scan cache (`Folded`) was read in full and holds no match: it silences nothing. A place not
  scanned for another reason (no root holds it, another volume) silences nothing.
- **`without`**: for every ignored path that hides at least one finding or left-out of the category (`Ignored::paths`,
  the item at or below it), one `path_reason`; for every category of a module with an interest that has no one place
  (found by name anywhere, or by a path with a `*` on the way), one `access:<path relative to the home>` per place of
  the home this scan passed over for lack of access where that interest may match; for every item
  not judged, one `unjudged:<path relative to the home>`; then `fingerprint`. So access given
  or taken away makes another number, and the same access the same one. A place no scan walks and a volume beside the
  home give no reason.
- **`empty`** lists a category when all hold: the scan completed (a partial one may have missed a folder); its module is
  in the plan; it is neither limited nor unavailable, nor known in part; it is
  not ignored (`Ignored::hides_category`) and not withheld (`Withheld::hides_category`); `size` and `whole` are zero
  and complete; `without` is `None`. In the registry's order.
- The lists that count are those at the point's making. A category, a module or a group hidden when the scan began is
  in no list even if it was restored since: its left-outs were not taken.
- A category in neither list is unknown. Nothing else of an ignored category is written, as today.
- A module's total (`PointModule`) stays the sum of `size`.
- No string of a point holds a `/`; the reasons of a fingerprint are never logged or written.

## Tests (negative first)

- core, `category.rs`: `a_category_is_not_by_status_unless_it_says_so_and_serializes_without_it`.
- store: negative `an_old_category_line_reads_without_a_whole`; positive
  `the_whole_the_number_and_the_empty_categories_round_trip`.
- engine, `fingerprint.rs`: negative `no_reason_has_no_number`; positive
  `the_same_reasons_in_any_order_give_the_same_number`, `another_path_gives_another_number`.
- engine, `point_tests.rs`:
  - negative: `an_ignored_category_is_neither_listed_nor_empty`; `a_limited_category_without_a_finding_is_not_empty`;
    `an_unavailable_category_is_not_empty`; `a_module_that_is_off_has_no_empty_category`;
    `a_category_emptied_by_an_ignored_path_is_not_empty`;
    `a_finding_inside_another_of_its_category_counts_once_in_the_whole`.
  - positive: `an_item_left_out_for_an_open_app_is_in_the_whole_and_not_in_the_size`;
    `a_held_item_is_in_the_whole_and_not_in_the_size`; `a_category_with_nothing_offered_is_listed_with_its_whole`;
    `a_category_looked_for_in_full_with_nothing_is_empty_with_its_revision`;
    `an_ignored_path_gives_its_category_a_number_and_restoring_it_takes_it_away`.
- modules: in each of the seven modules' tests, `only_the_categories_filled_by_status_say_so`, naming its ids; in
  `app/tauri/src/compose.rs`'s tests, `the_categories_counted_by_status_are_the_ten_of_the_catalogue`, over the
  registry of a release (the dev-only modules have none).

## Docs

`docs/categories/README.md`, after "Revision": a section "By status": what the mark means, the ten categories with
what moves items in (the table of the design, section 2), and when a new category must carry it: when an item can
enter it with no byte added to the disk, and the module does not report the item as left out before.

## Checks

`cargo nextest run -p fresher-core -p fresher-store -p fresher-engine`, the seven modules' crates
(`fresher-module-app-leftovers`, `-jetbrains`, `-unused-toolchains`, `-ai-assistants`, `-downloads`,
`-local-ai-models`, `-stale-projects`), `cargo nextest run -p fresher-app --test bindings` (no change),
`npm run lint:rust`, `npm run check:readme`.

Commit: `feat(engine): a scan point keeps each category's whole and what is empty`
