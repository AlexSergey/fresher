# Changelog

What changed in each release of Fresher, for the people who use it, newest first. Versions follow semantic
versioning; until 1.0.0 a minor version may change how the app behaves. How a release is cut:
[`release.md`](./release.md). The notes of each release: [`releases/`](./releases/).

## [Unreleased]

### What Fresher finds

- **Bun's download cache**: the packages Bun downloaded. The `bun` program and the packages you installed for every
  project are never offered.
- **Old Terraform caches**: the `.terraform` folder of a Terraform project you have not changed for a long time, at
  Medium. Your state files are never offered.
- **Composer's download cache**: the PHP packages Composer downloaded and what it read about them. Composer's settings,
  your credentials and the programs you installed with it are never offered.

## [0.5.0] - 2026-12-27

### Your disk over time

- **A new tab on History, "Disk over time"**: a chart of the space your disk used at each scan. Each scan is a dot. A
  solid line joins two scans that Fresher can compare, a dashed line joins two that lie more than two weeks apart, and
  where two scans cannot be compared there is no line at all. A mark shows where macOS was updated.
- **A tile for each category**: how much room it took at each scan, and how much more or less it takes since then. The
  twelve largest are shown.
- **Compare any two scans**: choose a scan to start from and one to end at, and see what took more room and what took
  less: the disk's used space, apps, folders and categories, and what you cleaned with Fresher in between. Changes under
  100 MB are not shown. The newest scan and the one Clean up counts "since" are chosen for you. A
  line says that places such as Library and the folders Finder hides are not listed, so the lines may not add up to the
  used space.
- **Your older scans still count**: scans made with 0.4.0 and older give the used space and the folders only; the
  categories and apps start with the first scan of this version, and a note says so.
- **Never a guess**: Fresher draws only what it measured. A category's value that was not read in full, a folder or
  category that was ignored in between, or another size of disk is not joined to its neighbours and not compared. What
  you ignore now is not shown.
- **History opens on the new tab**; your cleanups are on the second tab, "Cleanups".
- **What keeps growing**: an app, a folder or a category that grew at each of your last scans (three at least, over
  three days at least) is named, with how much more and about how much a day. A category you cleaned with Fresher that
  takes more room again is named, with what you cleaned and when. Fresher only tells; it removes nothing. A change it
  cannot compare is never a finding.

### Long cleanups

- **A long item says what it is doing**: after 5 seconds on one item, a line says how long it has been going and, where
  it can be counted, how much is done of how much. While macOS moves an item whole, it says so.
- **Stop works in the middle of a permanent delete**: it stops between two files. What was deleted cannot be put back,
  the rest stays, and the result says how many files and folders went. Scan again before you clean that item again.
- **A stopped cleanup no longer says more than it did**: a folder that was only partly emptied or deleted when you
  stopped it is not reported as emptied, moved or deleted. No size is added for it, and a total beside it has a plus.
- **A new history file**: the first cleanup or put back in this version starts a new history file, and the one before
  stays readable. If your history had grown large enough that Fresher had already split it into two files, the older one
  is dropped: its cleanups leave History and can no longer be put back from Fresher. What is in the Trash stays there.
- **After that, going back to an older version** of Fresher has a limit: it shows your history but can no longer clean or
  put back, and an item that was stopped part way shows as unknown.

### What grew

- **See what takes more room than before**: after a scan, Clean up shows "What grew since" an earlier scan, with the
  apps and folders that grew the most, the largest first, and says when a macOS update came in between.
- **On the tiles and in Apps too**: a category's tile says by how much it grew, and an app's row by how much its data
  grew.
- **What you cleaned counts**: Fresher adds up what you cleaned with it since then. What you put back is not counted.
- **It needs an earlier scan**, made the day before or longer ago. Your scans with 0.3.0 and 0.4.0 already count for
  folders; apps and categories speak from the second scan with this version, at least a day after the first.
- **Apps need Full Disk Access**: only with it may Fresher read the data of other apps, so without it only folders and
  categories are said to grow, never an app.
- **No guesses**: when two scans cannot be compared, for example because Fresher was allowed into more folders since,
  it says nothing about that part. Growth under 100 MB is not shown, and what you ignore is never named.

### Suggestions

- **Suggestions is lighter**: its five sections are tabs now, each with the number of things worth a look, and a press
  on a section in the summary opens its tab.
- **The five largest first**: "Needs a step" and "Held back" show their five largest lines, and the rest wait under one
  row, "Show 12 more", with their size.
- **Small things stay out of the way**: a new setting, "Smallest suggestion to show", 100 MB to start with. Smaller
  lines are not listed or added up; the end of the section says how many there are and leads to the setting. It changes
  the screen at once, with no new scan.
- **Nothing that frees nothing**: a line that would free no space, such as a download that has not written anything
  yet, is no longer shown or counted.

### What Fresher finds

- **Three more tools' caches**: uv's package cache, Deno's downloaded modules, npm packages and compiled code, and
  Poetry's downloaded packages and package information. Your virtual environments and your Deno scripts' saved data are
  never offered.

### Fixed

- **The sidebar is dark on a Mac set to light**: macOS drew its light material under it, so the sidebar turned grey and
  its text was hard to read.
- **Stop ends the cleanup at once after the item in hand**: Fresher still checked which files are open before it passed
  over each item left. On a Mac where that check is slow, the count went on for hours and it looked as if the cleanup
  did not stop. Nothing was moved or deleted after Stop.
- **An uninstalled app's items leave your picks**: an item you had ticked that lay in an app you then uninstalled was
  still counted before you cleaned up. It is dropped from your picks now.
- **macOS is counted once**: when the Mac had both the system's volume and its snapshot mounted, their space was added
  twice.
- **A cleanup that removes nothing says so**: it showed a green check and "Moved to the Trash, 0 bytes". Now it says
  "Nothing was removed", with the reason for each item.
- **Settings can be read in a small window**: a wide choice, such as "Motion", squeezed its description into a narrow
  column. It goes under the text now.
- **The up and down arrow keys move in the sidebar** and in the sections of Settings; Enter opens the chosen one.
- **The arrow keys move the tabs after a click**: they did only when the tab was reached with the keyboard. The same
  for a choice such as "Motion" in Settings.
- **A long list does not freeze the window**: a list of many thousands of items shown before its styles were ready
  could build every row at once.
- **The scan's progress no longer starts over without Full Disk Access**: the bar went to about 8 % and fell back to 0
  before it rose to the end. It now waits for the first files read.
- **A scan shows its progress where you started it**: Suggestions, Largest and a category's page show the same progress as
  Clean up while a scan runs. Suggestions used to stay empty until the scan found something.

## [0.4.1] - 2026-12-23

One fix: a cleanup that took hours.

- **A cleanup of many items no longer takes hours on some Macs** (#26). Before each item Fresher checks that no running
  app is using it. On a Mac where that check took longer than half a minute, it was done again for every single item. It
  is now about nine times faster on the Mac we measured, and its result is used for the items that follow. Items in use
  are still skipped, as before.

## [0.4.0] - 2026-12-12

The fourth release for testers: one screen, Suggestions, for everything Fresher finds but does not tick, a page that
shows how Fresher works with a report you can save and send, and iPhone and iPad backups.

### Suggestions

- **A new screen, Suggestions, holds everything Fresher finds but does not tick**, in the sidebar under Clean up with
  its count. It opens with a ring and the size that is yours to decide, then five sections, each saying what to do:
  "Needs a step from you", "Your tools", "Held back for now", "Only you can remove" and "Your data and the system".
  None of it is in "can be freed", and opening it reads nothing.
- **Clean up and History**: Scan is now called Clean up, Cleanups is called History, and Clean up shows only what can
  be cleaned, with one tile "N suggestions" that opens Suggestions. "Found, but left out" and the Docker cards moved
  there.
- **Items held back for now can be ticked**: a download, a log, a temporary file, an AI assistant's session or an old
  project's folder that changed lately is no longer only a count. Each is a row you may tick yourself; it comes to
  Review at High, is checked again right before it goes, and a file changed after the scan is left alone.
- **A step names the open app**: "Quit Xcode to free 1.2 GB" instead of a general line.
- **Steps for what Fresher could not see**: a place it was not allowed into is a step on Suggestions,
  "Turn on Full Disk Access".

### Advanced and reports

- **Settings has a new page, Advanced**, that answers "is Fresher working, and what did it not do?": the version and
  your Mac, the permissions, the last scan's numbers with the time each phase took, and the recent problems, in plain
  words and with no file paths.
- **Save a report…** shows you the whole report first, leaves the paths of your home folder out unless you ask for
  them, and writes it only where you save it. Fresher sends nothing: you read it and you send it yourself.
- **After a crash, Fresher says so** on the next start and offers the report.
- **A log of the session**: Fresher keeps its recent log in memory, and "Record a log file for this session" writes it
  to its own folder until you quit. It shows your home as `~` and leaves out any other path.
- **Clear the scan cache** in "Fresher's own data" forgets what Fresher remembers of the last scan, so the next scan
  reads every folder again. Nothing on your disk is removed.

### What Fresher finds

- **Swap in use and a macOS update waiting to be installed** are named under "Your data and the system", with where
  to free them.
- **Photos, Mail and Messages attachments of 1 GiB or more** are named with the place to clean them in their app.
  Fresher only reads sizes, never opens a library or a message. Several Photos libraries are one line, and a library
  Fresher cannot read in full hides the line.
- **iPhone and iPad backups** that Finder keeps on your Mac are listed one per device, with its name, model, the date
  of the backup and its size, at "Only if you are sure"; nothing is ticked for you, and backups in iCloud are not
  touched. Built from the published format and not yet checked on a real backup: if you have one, tell us what
  Fresher shows.

### Your tools

- **Check again on a Docker card**: after you run a command yourself, press it to read the figures again. It asks the
  runtime only when pressed, and the card shows the old figures dimmed until the answer comes.

### Fixed

- **The scan's progress moves evenly**: it counts the files and folders read instead of their bytes, so one huge file
  no longer takes the bar to 99 % long before the end, nor does a scan after you opened more folders to Fresher.
- **The notices of a category that is not available** no longer touch each other.

## [0.3.0] - 2026-12-05

The third release for testers: more of what developers leave behind (old AI assistant sessions, more kinds of old
projects, test browsers and other tool caches), cards that hold only what can be removed, and the Mac's other accounts
named on the disk card.

### Review

- **What you tick one by one on a category's page or on Largest comes to Review ticked**, so you do not pick it twice;
  a category ticked on Scan still comes with nothing ticked. "Clear" on the selection bars is now "Deselect all".
- **A category whose items were all left out says "Nothing to clean here now"**, with the lines that say why below.
- **Cards hold only what can be removed.** What Fresher found but does not offer is listed under "Found, but left out"
  on Scan, also for a category that has a card, and no longer at the bottom of its page; a session an AI assistant is
  working on now is not listed at all.
- **What Fresher cannot remove is never offered.** Items that need an administrator, that you locked, or that macOS
  protects are no longer in a card, in "can be freed" or in a cleanup of a whole category: they are gathered first
  under "Found, but left out", in the block "Fresher cannot remove these", with what you can do and Show in Finder.

### What Fresher finds

- **More kinds of old projects**: Fresher offers the build output and packages of old .NET, PHP, Elixir, Haskell,
  CMake and Zig projects, an Android module's native build, the caches of Python's test and lint tools, and any
  folder a tool marked as its cache inside an old project, under a new "Caches of old projects" at Safe. A Python
  environment is offered only when it holds its `pyvenv.cfg`, so a few environments 0.2.0 offered are not offered now.
  A folder holding a git repository is never offered, nor a marked folder unless it is named like a cache.
- **Old AI assistant sessions**: Fresher offers Claude Code's old sessions, each named by its project, and never one
  an assistant is working on; a session written to after the scan is left alone.
- **More developer caches**: Fresher finds the browsers Playwright and Puppeteer downloaded for tests, node-gyp's Node
  headers and TypeScript's type downloads per version, and Cursor's caches while Cursor is closed.

### Your disk

- **Fresher now remembers each scan's totals**, for the history coming later: after a scan of your whole home it
  keeps the sizes of categories, apps and top-level folders, never a path inside them, in its own small file.
- **The disk card names the Mac's other accounts** when space Fresher could not measure is most likely theirs, and
  says to run Fresher in each account; System Settings → General → Storage shows their space.

### Fixes

- **OrbStack's disk is found again**: OrbStack now keeps it under another name, and Fresher looks there.
- **A long size fits inside the disk ring**, such as "982.3 MB" in the ring's centre.
- **Show in Finder of an item no longer there says so**, "Scan again to see what is there now", instead of an error.
- **The sidebar's marker no longer slides across the gap** when you go to or from Settings.

## [0.2.0] - 2026-11-30

The second release for testers: signed and notarized, a new identity, uninstall from the Apps list, Largest's
folders, and Review that removes only what you tick there
([release notes](./releases/0.2.0.md)).

### What Fresher finds

- **Items at High are offered again**, in their own group, each with its own tick in the confirmation.
- **Largest is back in the sidebar**: pick a large file to remove.
- **Every row of Largest has the menu of Scan's rows**: Show in Finder, and Ignore this item, which hides the path
  on Largest and on Scan until you restore it in Settings → Ignored.
- **A folder on Largest → Folders can be ticked** like a file: it goes whole to the Trash, at High, after Review. A
  project folder says it may hold work you have not committed or pushed. Browse stays for looking.
- **A category with nothing to free has no tile** after a scan, even one the scan could not look at: why it was not
  looked at is a line below the tiles, under "Not looked at".
- **A Review tile shows what is ticked of its whole size**, such as "0 bytes of 536.9 MB", when not all of it is
  ticked.

### Apps

- **Uninstall from the Apps list**: an app you can remove has its own **Uninstall…** button on its row. You choose
  what goes in the confirmation: the app alone, keeping its settings and data, or the app and everything it left.
- **"Everything" really is everything Fresher can prove is the app's**: its settings for this Mac, its application
  scripts and the login items that run from inside the app now go too, small files among them.
- **Two copies of one app are counted once**: the copy macOS opens carries the data they share; the older copy's row
  shows only its own size, says the settings are shared and stay, and offers "Remove this copy". Removing everything
  from the copy macOS opens takes the other copy too, listed in the confirmation and put back together.
- **The copies of one app stay together on the Apps list**: the copy macOS opens first, the others set in under it,
  each marked "Maybe an old version" or "Another copy".
- **An app you own in `/Applications` is no longer said to need an administrator.** When one file of an uninstall
  cannot be removed, the confirmation now names it.
- **The first scan after updating reads your whole disk once**, as Fresher now keeps the small settings files and
  login items it needs for an uninstall; the scans after it are as quick as before.

### How it keeps you safe

- **What a build ships with is set in one place before the build**, and the release's text lists it.
- **Review opens with nothing ticked: you tick what goes, each tile has All.** What you tick on Scan, on a category's
  page or on Largest only brings it to Review (the bar says "to review"); nothing goes until it is ticked there, and an unticked row stays listed.

### Privacy

- **The first open asks for Full Disk Access, with a way to skip**: one screen before the first scan, with Open
  System Settings and Skip for now. It scans nothing on its own and is shown once; you can turn the access on later in
  Settings, Permissions.
- **Settings has an Updates page**: it shows the installed version and opens getfresher.app, where the latest
  version and its release date are shown. Fresher itself still never connects to the internet, not even to look for
  updates.

### Installing

- **The disk image shows how to install**: its window says "Drag Fresher to Applications", with an arrow from the app
  to the Applications folder.
- **Fresher is signed and notarized**: macOS opens a downloaded copy with no warning and nothing to allow in System
  Settings, and Full Disk Access stays on after an update.
- **Fresher has a new identity, `app.getfresher.fresher`**: after updating from 0.1.0, turn Full Disk Access on again
  for Fresher, once. Your settings and the list of your cleanups come over by themselves; the old data folder,
  `~/Library/Application Support/io.github.alexsergey.fresher`, is left where it was and is no longer needed.
- **Install with Homebrew**: `brew install --cask alexsergey/tap/fresher`, from the project's own tap;
  `brew uninstall --zap --cask fresher` removes Fresher and everything it keeps under `~/Library`.

## [0.1.0] - 2026-11-26

The first release, for testers: please try it on your Mac and tell us what it got wrong.

### What Fresher finds

- **One scan of your home folder** shows your disk as a ring: what is free, what Fresher can free, your files and
  apps, macOS, and the space the system keeps for itself. The scan only reads; it changes nothing on your disk.
- **What you can remove is sorted by what removing it costs**: Safe to remove, Usually safe, Look before removing.
  Every kind of file says what it is, which app made it, what happens if you remove it, and whether it comes back.
- **No "Other"**: space Fresher does not recognize is never put in a catch-all bucket.
- **Developer caches**: npm, Yarn, Homebrew, Cargo, CocoaPods, Gradle, pip and Go's build cache, and Xcode's build
  data.
- **Old versions of JetBrains IDEs**: the caches, logs and settings each older version left behind, and the data of an
  IDE you removed.
- **Apps you removed**: the caches and settings they left in your Library.
- **Caches of the apps you use**, including browsers and apps built on a web engine.
- **Downloads**: unfinished and paused downloads, installers of apps you already have, old macOS installers.
- **Old projects**: the packages, build output, Python environments and Rust build caches of projects you have not
  changed in a long time.
- **Local AI models**: Hugging Face models and datasets, LM Studio and Ollama models; a layer two Ollama models share
  is counted once.
- **Unused Rust and Node versions** that no project of yours asks for.
- **Xcode**: device debug files, previews and simulator caches.
- **Old logs, crash reports and temporary files.**
- **Docker**: what images, containers, volumes and the build cache take, with the command that frees each part for you
  to run. Fresher never runs it and never removes anything of Docker's.
- **What it left out, and why**: an item held back for now (its app is open, it changed lately) is shown with the
  reason; an item Fresher keeps for good (the IDE version you use, an installed app) is not offered at all.

### How it keeps you safe

- **Nothing is removed until you confirm** the exact items, with their total size and the highest danger level among
  them.
- **Items go to the Trash.** A permanent delete is a separate choice you make each time.
- **Before your first cleanup** Fresher asks you to accept five plain lines: no warranty, each removal is your
  decision, a danger level is a best judgement, keep a backup, and what the Trash can and cannot undo.
- **Every item is checked again right before it moves**: a link, a protected place, an item that changed or is in use
  since the scan is skipped and named, never removed.
- **The riskiest kinds of files are not offered in this release**: big downloads you never opened, the data of apps
  you removed, Xcode archives and your own large files stay out until the app has been tested more. The Largest screen
  is hidden for the same reason.
- **Ignore anything**: an item, a kind of file, a module or a whole group; ignored items are never offered or removed,
  and Settings brings them back.

### The Trash and putting things back

- **Cleanups** lists every cleanup, newest first, with what is still in the Trash; put back one item or all of them,
  and they return to where they were.
- **The space comes back when the Trash is emptied**: the scan shows what waits in the Trash and how much of it came
  from Fresher's cleanups, and opens the Trash for you. Fresher never empties it.

### Apps

- **The Apps screen** lists your apps, largest first, with what each one keeps on your disk and, when macOS knows it, when you last used it.
- **Uninstall an app** and keep its settings and data: the app goes to the Trash as one item you can put back. Apple's
  apps, open apps and apps that need an administrator or are managed by a package manager are shown with the reason
  and not offered.

### Privacy

- **Nothing leaves your Mac**: no network requests at all, no telemetry, no crash reports, no update checks.
- **Nothing in the background**: no helper, no login item, no scheduled scans. Opening the app starts nothing; it
  scans only when you ask.
- **Full Disk Access is asked for only when a scan needs it**, with the reason. Without it Fresher still works and says
  which folders it could not see.
- **Your data stays in the app's own folder** in `~/Library/Application Support/`. Fresher reads names and sizes, not
  the contents of your files.

### Settings

- **Settings** with its own sidebar and a search: the folders to scan, what Fresher looks for and what it ignores,
  the folders macOS guards (Desktop, Documents, Downloads), motion, and About with the version and the licences of
  everything Fresher is built from.

### Downloads

- **One download for every supported Mac**: a disk image with a universal app for Apple silicon and Intel, macOS 13
  or later.
- **Checksums and a build provenance attestation** for every release, so you can check the download is the one built
  from this repository.
- **Not signed with an Apple Developer ID yet**: macOS asks you to allow the first launch
  ([release notes](./releases/0.1.0.md)).

[Unreleased]: https://github.com/AlexSergey/fresher/compare/v0.5.0...HEAD
[0.5.0]: https://github.com/AlexSergey/fresher/releases/tag/v0.5.0
[0.4.1]: https://github.com/AlexSergey/fresher/releases/tag/v0.4.1
[0.4.0]: https://github.com/AlexSergey/fresher/releases/tag/v0.4.0
[0.3.0]: https://github.com/AlexSergey/fresher/releases/tag/v0.3.0
[0.2.0]: https://github.com/AlexSergey/fresher/releases/tag/v0.2.0
[0.1.0]: https://github.com/AlexSergey/fresher/releases/tag/v0.1.0
