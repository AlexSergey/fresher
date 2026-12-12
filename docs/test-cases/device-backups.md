# iPhone and iPad backups

What only a person can see of the `device-backups` module (plan 063): a backup's name, model, date and size in a sandbox,
the held and left-out lines on Suggestions, the High tick in the confirmation, the Trash and put back, a Mac with no
backup and a Mac without Full Disk Access. The autotests hold the module, the flow and the golden reports on fixtures
built from the published format; they cannot hold a real backup, the system's Trash or Finder, and no real backup has
been seen yet.

## Setup

From the repository's root, the development build in sandbox mode, for DB-01:

```sh
rm -rf sandbox/device-backups && npm run dev:sandbox -- device-backups    # DB-01
```

The sandbox's `EXPECTED.md` is its checklist, negatives first. DB-02 needs a Mac that has never backed up an iPhone or
iPad (`npm run dev`, the real home). DB-03 needs a release build with Full Disk Access turned off in System Settings →
Privacy & Security. DB-04 is closed and no release waits for it: it needs a real backup in
`~/Library/Application Support/MobileSync/Backup`. Quit the window before starting the next one.

## Cases

### DB-01 The sandbox walk

`device-backups`. Walk every checkbox of `sandbox/device-backups/EXPECTED.md`, negatives first. Scan. On Suggestions the
left-out lines come first: the folder without `Info.plist` and the one without a backup date say they could not be told;
the backup changed 3 days ago is under "Held back for now", unticked, with its device, model and date. Nothing named
`.DS_Store`, nothing under `MobileSync/Other` and neither `MobileSync` nor `Backup` themselves appear anywhere. On
Clean up, under "Only if you are sure", three backups are titled by their devices ("Test iPhone", "Test iPad", "Old Test
iPhone") with the model, the date of the backup and the size; the phone number, the serial number and the IMEI appear
nowhere. Nothing is ticked. Tick one and clean: the confirmation shows the High tick, and the backup goes to the
Trash. Open History and put it back: the folder is whole again, byte for byte.

### DB-02 A real Mac without a backup

`npm run dev` (the real home), on a Mac with no folder `~/Library/Application Support/MobileSync/Backup`, or an empty
one. Scan. The category shows nothing: no card, no error, no step and no "0 items". Suggestions has no line for it.

### DB-03 A Mac without Full Disk Access

A release build with Full Disk Access turned off for Fresher. Scan. The category is limited and says so: Suggestions
shows the step "Turn on Full Disk Access". Nothing of `MobileSync` is read, and no backup is listed. After turning the
access on and scanning again, a backup that exists is listed.

### DB-04 A real backup (closed, not run)

Closed on 2026-12-12 without a run: the user has no iPhone. Should someone with a real backup of an iPhone or iPad on
the Mac check it: scan, and compare with Finder (the device's
General tab, Manage Backups…): the name, the model, the date and the size of each backup match. An encrypted backup
is listed like the others. Move one to the Trash and put it back from History: it is whole, and Finder's Manage Backups
lists it again. Record what Fresher showed that the published format did not predict, and fix the module and its
fixtures from it.
