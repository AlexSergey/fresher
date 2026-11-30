# The signed release on a Mac

What only a person can see of a signed and notarized release (plan [048](../plans/048-signed-releases/readme.md)):
Gatekeeper's answer to an image downloaded in a browser, and the one-time carry-over of 0.1.0's data to the new app
id. The autotests hold the bundle check (`scripts/check-bundle.test.ts`) and the carry-over on temporary folders
(`app/tauri/src/former_data.rs`); the release workflow checks the signature, the notarization and the stapled tickets.
No case removes anything.

## Setup

The disk image of the release's draft, or of the release workflow's dry run (its `release` artifact), downloaded in a
browser, so it carries the quarantine attribute. SR-03 needs a Mac that ran 0.1.0: first back up its data folder,
`cp -R ~/Library/Application\ Support/io.github.alexsergey.fresher ~/fresher-0.1.0-backup`.

## Cases

### SR-01 The download opens with no warning

Open the image, drag Fresher to Applications, open it. No "cannot verify" message, nothing to allow in System
Settings. Do it with the Mac offline too (Wi-Fi off): the same.

### SR-02 macOS names the signer

`spctl --assess --verbose=2 /Applications/Fresher.app` prints `accepted`, `source=Notarized Developer ID` and
`origin=Developer ID Application: Serhii Aleksandrov (9825VTN94F)`. `xcrun stapler validate` on the app and on the
image both say "The validate action worked!".

### SR-03 0.1.0's settings and cleanups come over once

On a Mac that ran 0.1.0, with `~/Library/Application Support/app.getfresher.fresher` not there yet, open 0.2.0. The
settings changed in 0.1.0 (the ignore list, a changed setting) are there, and History lists 0.1.0's cleanups.
`~/Library/Application Support/io.github.alexsergey.fresher` is unchanged. Change a setting, quit, open again: the new
value stays (nothing is copied a second time).

### SR-04 Full Disk Access for the new identity

`tccutil reset All app.getfresher.fresher` first. Open Fresher and grant Full Disk Access as it asks: the line in
System Settings is "Fresher"; a scan ends with no access notice.
