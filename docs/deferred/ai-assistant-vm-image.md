# The AI assistant's virtual machine image

**Agreed:** 2026-12-01, by the agent in the user's autonomous run (plan 053; to check) · **Due at:** when a Mac with
the Claude desktop app can be checked

## What is postponed

A tester's Mac had 10.7 GB in `~/Library/Application Support/Claude/vm_bundles/claudevm.bundle`, the Claude desktop
app's virtual machine. Plan [053](../plans/053-ai-assistants-data/readme.md) does not claim it: no Mac here has the
app, so neither its layout, nor whether the bundle holds the machine's own disk with the user's files, nor what the
app does when it is gone (downloads it again, or loses work), nor the app's bundle id and processes could be checked.

## What doing it needs

A real install read by names, sizes and times: the bundle's parts and which of them the app downloads again; whether
the machine's disk keeps the user's work between sessions; the app's bundle id, so the image is left out while the
app runs. Then a category of its own ("assistant's virtual machine image"), probably Medium, removed whole to the
Trash, with its catalogue page and case file.

## What a tester reported (2026-12-03)

The same tester listed the app's folder (13 GB) by size; the meaning of each part is the tester's reading, not checked
here yet:

| Part of `~/Library/Application Support/Claude/` | Size   | What it is, as reported                                          |
| ----------------------------------------------- | ------ | ---------------------------------------------------------------- |
| `vm_bundles/claudevm.bundle`                    | 11 GB  | the Linux machine the app runs its local agent mode and sandbox in |
| `Cache`                                         | 940 MB | the web engine's cache                                           |
| `claude-code-vm`                                | 362 MB | the coding tool's runtime for the machine                        |
| `claude-code`                                   | 347 MB | the coding tool's binaries the app downloaded                    |
| `Code Cache`                                    | 296 MB | the web engine's script cache                                    |

As reported: the image is downloaded again the next time the feature starts and grows back to about 10 GB; the
sessions and settings live in other folders (`claude-code-sessions`, `local-agent-mode-sessions`) and stay; files the
machine made inside the image are lost. The app must be quit first. `Cache` and `Code Cache` are the web engine's own
and come back by themselves (deferred [More places of installed apps' caches](./installed-app-caches-more-places.md),
web-engine apps). The image grew from 10.7 GB (2026-12-01) to 11 GB.

