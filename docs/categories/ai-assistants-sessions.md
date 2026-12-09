# Old AI assistant sessions

**Danger level:** High · **Rule:** none (the module's code, `modules/ai-assistants`) · **Since:** 0.3.0

**Example:** `~/.claude/projects/<project folder>/<session id>.jsonl`

## What it is

The transcript of one session with a terminal coding assistant (Claude Code), with the folder and the file snapshots
the assistant kept for that session. The assistant writes one transcript per session, in a folder named after the
project you worked in. Nothing has written to a session offered here for at least 14 days (the setting runs from 7 to
3650 days and cannot go below 7).

## Where it lives

`~/.claude/projects/<project>/<session id>.jsonl`, where the session id is a UUID; the session's own folder beside it
(`<session id>/`, with the transcripts of its subagents), and the folders kept for it elsewhere:
`~/.claude/file-history/<session id>/` and `~/.claude/session-env/<session id>/`. One finding per session, titled by its
project and the day it was last written. The project's folder name is the working folder with every character that is
not an ASCII letter or digit made `-`, so the project is named only when a folder that exists encodes to that name;
otherwise the reason says Fresher did not find it. A session folder joins its transcript only within the same project
folder, and a session id with more than one transcript is not claimed at all.

## What happens if you remove it

The session goes to the Trash with its folder and snapshots and can no longer be resumed. It does not come back: each
new session writes its own, and the assistant itself removes sessions older than its `cleanupPeriodDays` setting (30
days unless changed). That is why the level is High: a transcript may hold the only record of a decision or a piece of
work. Your settings, memory, skills, agents, commands, credentials and prompt history are never offered.

## How the app decides

The module `ai-assistants` (code with a data table, `modules/ai-assistants/assistants.toml`, one row per assistant:
its names, its folders and its sessions' place). One finding per session. For each session, the first answer that
applies:

| #   | Situation                                                                                    | Result                                             |
| --- | -------------------------------------------------------------------------------------------- | -------------------------------------------------- |
| 1   | the transcript is not a regular file, or a part of the session is a link                     | not claimed                                        |
| 2   | a folder of the session could not be read in full                                            | not claimed                                        |
| 3   | a socket, a pipe or a device inside a part                                                   | kept for good: a program may be using it           |
| 4   | a part, or something inside it, is not yours, locked, restricted or a system file            | kept for good: removing it needs an administrator  |
| 5   | the process list, a running session's file or an assistant's working folder cannot be read   | left out: Fresher cannot tell (every session of that assistant) |
| 6   | the session's id is a running session's, or an assistant works in its project or below it    | kept, not shown: there is nothing to do about it   |
| 7   | no part has a known time, or the newest write to a part is in the future                     | left out: written to lately                        |
| 8   | the newest write to any part is at most the setting's days ago (14 by default, 7 at least)   | held back: written to lately (Suggestions, High)   |
| 9   | otherwise                                                                                    | **offered**                                        |

What "an assistant works there" means, and when Fresher keeps everything:

- A running assistant is a process whose name is one of the row's names; a process with no name counts as a possible
  assistant, and a process of another user is ignored by its owner's id alone. An owner or a working folder that cannot
  be read is "cannot tell", never "not an assistant". A process whose short name cannot be read is named by its
  executable's file name; one whose name, executable and owner all cannot be read is another user's and is ignored.
- A project is in use also when an assistant works in any subfolder of it (compared by the encoded name's prefix), even
  when the project folder itself was not found.
- A process id that is reused counts as running: it keeps, never frees.
- A project folder that is a link is never followed or offered; when an assistant works in a folder of the link's name,
  or below it, every session of that assistant is kept and not shown, as the link's target is not read.
- A `.json` entry of the running sessions' folder that is not a regular file named by a process id is "cannot tell".

A session written to lately is not hidden: it is held back on Suggestions, at High, in no total and in no plan of the
whole category. It goes only when you tick it there yourself, with its folders, as an offered session does; a session
whose sizes do not add up or whose parts cannot go together stays left out.

Never offered: anything that is not a session (settings, instructions, history, memory, skills, plugins, agents,
commands, credentials, caches, backups, a name that is not a UUID). The module reads names, sizes and times; it never
opens a transcript, and of a running session's file it reads only the session id and the working folder
([`../restrictions/privacy.md`](../restrictions/privacy.md), "AI assistants' sessions"). Nothing is chosen for you. The
session goes to the Trash; the app runs no command.

The running sessions' folder is listed during the scan, so a session resumed after that is not seen as open; it writes
when resumed, and at the confirmation the cleaner's check 12 skips a session written to after the scan, or one whose
modification time, or that of anything inside it, cannot be read (times are compared in whole seconds), and check 10
skips an item a process holds open.
