# When an app was installed, from Spotlight's added date

## Problem

The user asked, while walking the Apps list on 2026-11-30, whether a row can say when the app was installed, so an
older copy of an app is easier to tell apart.

## What was tried

Spotlight's `kMDItemDateAdded` of each listed bundle, read with `mdls` like the last-used date, shown as "Added
{date}" on the app's row and page (commit `8324d839`, reverted by `6a4fd1a5`).

## Result

The date is not when the app came to the Mac. On the user's Mac 22 of the apps in `/Applications` had the same added
date, 2026-11-12, among them an app installed in 2024 (its bundle was created 2024-12-03): a system update rewrote
it. An update that replaces a bundle moves it too.

## Lesson

macOS keeps no install date for most apps. The bundle's creation date is the date of the copy (often the build or the
download, before the install) and moves on a self-update; installer receipts exist only for `.pkg` installs. Do not
show an install date unless a source that survives system updates is found and checked on several Macs.
