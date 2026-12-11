# 062/01/03 — Clear the scan cache

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** core, store, scanner, engine, testing, sandbox

## What

- `ScanCache::clear(&self) -> Result<(), StoreError>` in `crates/core/src/scan_cache.rs`.
- `FileScanCache::clear` (`crates/store/src/scan_cache.rs`): every slot's current and previous file that exists is
  written as an empty file with `write_atomic`; none is created, none deleted. `read` answers `None` for an empty
  file without the "discarded" warning; `scope_in` answers `None` and `slot_to_take` takes an empty current file
  as free.
- `DiskWalk::clear_cache(&self) -> Result<(), WalkError>` in `crates/core/src/walk.rs`; `Scanner` clears its cache;
  `PacedWalk` (`crates/sandbox`) passes it on; `MemoryScanCache` and the walk fakes of `fresher-testing` empty or
  record it.
- `Engine::clear_scan_cache() -> Result<(), CommandError>`: under the state's lock, `Busy` while a scan or a cleanup
  runs; a store failure is `Storage`, logged with its kind. The results in memory are untouched.

## Interfaces

Produces: `Engine::clear_scan_cache()` for 03/02.

## Checks

- Negative first: the store clears no file of another name (`settings.json`, `cleanups.jsonl`, a user's `notes.txt`
  in the folder) and creates no slot file that was not there; the engine refuses while scanning and while cleaning
  and nothing is cleared; a store that fails answers `Storage` and the results stay.
- Positive: after `clear` every slot file is 0 bytes, `load` and `load_previous` answer `None` with no warning, the
  next `save` takes slot 1; the footprint drops; the scanner's next `Auto` walk is full with `NoCache`
  (`crates/scanner/src/rescan/tests.rs`).
- `cargo nextest run -p fresher-core -p fresher-store -p fresher-scanner -p fresher-engine -p fresher-sandbox`;
  clippy, fmt.
