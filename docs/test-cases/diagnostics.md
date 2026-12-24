# Diagnostics, the report and Clear the scan cache

What only a person can see of plan 062: the Advanced page after a real scan, the session log's file in the data folder,
a report saved with the system's dialog and read, the notice after an unexpected exit, Clear the scan cache followed by
a scan that reads every folder, and the ways of quitting that must count as a clean exit. The autotests hold the
redaction of the log and the report on fixtures, the commands and the page's states on mocks; they cannot hold a real
scan of a real home, the system's save dialog, a real `kill -9` or the Dock's Quit.

## Setup

From the repository's root, the development build on the real home (read-only until you clean something, and these
cases clean nothing): `npm run dev`. Its data folder is `~/Library/Application Support/app.getfresher.fresher.dev/`;
a release build's is `app.getfresher.fresher/` beside it. DG-06 is the one that needs a release build, for the
relaunch Full Disk Access asks for. Quit the window before starting the next case, unless the case says otherwise.

## Cases

### DG-01 The Advanced page after a real scan

Open Settings → Advanced before any scan: the page says "No scan yet in this session." and reads no disk. Scan. Open
Advanced again: the version and the build ("Development build" or "Release build"), the macOS version and the chip match
About This Mac, the permissions match Settings → Permissions, and the last scan shows its kind and when it finished, the
entries read, the folders not read, the findings, and the time of each phase (Permissions, Walk, Modules, Commit, In
all) with the walk's share. A rescan right after says "Rescan" and why every folder was read when it was. "Recent
problems" says "No problems in this session." when none happened. Nothing on the page is a file path.

### DG-02 Recording a log file

Turn on "Record a log file for this session". The page shows the line count growing. In Terminal, `ls -l` the data
folder: `session.log` is there, holds lines like `2026-12-11T14:03:05Z INFO fresher_engine::session …`, and no line
holds a path outside your home: `grep -E '/(Users|Volumes|private|System|Library)/' session.log` finds only lines with
`~/` or nothing. Run a scan, then look again. Quit and start again: the switch is off, and the old file is now
`session.previous.log`. Recording was never on by itself.

### DG-03 A report saved with paths left out, and read

Scan, then Advanced → Save a report…. The dialog shows the whole report before anything is written, with the switch
"Include paths in your home folder" off. Read it: no path of your home (`/Users/<you>` or `~/…`) anywhere, no file name
of yours, no contents; the scan's numbers and the recent problems are there. Turn the switch on: paths like `~/Projects`
may appear, still none outside your home and the home written `~`. Turn it off and press Save…, choose Desktop: the
file is the same text you saw (`diff` it against what was shown), and Fresher made no other file. Cancel the system's
dialog once: nothing is written and the dialog stays. Opening the dialog again after a scan prepares a new report.

### DG-04 An unexpected exit

With the app running, `kill -9` its process (`pgrep -f fresher` to find it; quit nothing else). Start the app again: it
says "Fresher quit unexpectedly last time." and offers Save a report…; Advanced says "The last session ended
unexpectedly." If the log was being recorded when it was killed, the report holds the last lines of that session under
its own heading, with the same path rules. Dismiss the notice, quit normally and start again: no notice.

### DG-05 Clear the scan cache, then a scan that reads every folder

Scan twice so the second one is a rescan (Advanced says "Rescan"). Settings → Fresher's own data → Clear the scan cache →
Clear: "The scan cache is empty." shows, and the size line above it gets smaller. The results on screen stay. Scan
again: it reads every folder, so it takes as long as the first one did, and Advanced says why ("No earlier scan was
saved"). Nothing on your disk is removed, and the settings and History are as they were. While a scan runs the row is
refused with a clear message.

### DG-06 Every way of quitting is a clean exit

Quit with the menu (Fresher → Quit), start, and no notice shows. Quit with the Dock (right-click → Quit), start: none.
Quit with Cmd-Q from the window: none. On a release build with Full Disk Access turned off, grant it in System Settings
and use the system's "Quit & Reopen": the relaunch shows no notice. Only a `kill` (DG-04), a crash or a power
cut is reported. Ctrl-C in the terminal of `npm run dev` or `npm run dev:sandbox` ends the app like a `kill`, and both
share one marker: quit with Cmd-Q first.
