# Old AI assistant sessions

What only a person can see of the `ai-assistants` module (plan 053): each old Claude Code session offered at High and
titled by its project, what an assistant works on now left out with its reason, what Fresher cannot tell left out
altogether, and a session written to after the scan left alone at the confirmation. The autotests hold the module, the
cleaner and the screens with fake processes and fixture trees; these cases run them on sandboxes and on a real Mac.

## Setup

From the repository's root, the development build in sandbox mode, one sandbox at a time:

```sh
rm -rf sandbox/ai-assistants && npm run dev:sandbox -- ai-assistants                          # AA-01, AA-05
rm -rf sandbox/ai-assistants-working && npm run dev:sandbox -- ai-assistants-working          # AA-02
rm -rf sandbox/ai-assistants-cannot-tell && npm run dev:sandbox -- ai-assistants-cannot-tell  # AA-03
```

AA-04 needs the developer's Mac with Claude Code running in at least one terminal and runs with `npm run dev` (a dry
run: nothing is confirmed). Quit the window before starting the next one. Each sandbox's `EXPECTED.md` is its
checklist, negatives first.

## Cases

### AA-01 The old sessions of a sandbox

`ai-assistants`. Scan; walk `EXPECTED.md`. The negatives are kept: nothing of the settings, memory, history, skills, a
name that is not a session id, or a recent session is offered. The two old sessions are offered at High
("Only if you are sure") as one finding each, titled by their projects with the day they were last written, and the
reason names the project's folder or says Fresher did not find it. Select them, review (High is named), confirm to the
Trash: both sessions are in the sandbox's Trash with their folders; every file never offered is still there. Put them
back from Cleanups: byte for byte.

### AA-02 What an assistant works on now

`ai-assistants-working`. Scan. The project an assistant works in has none of its sessions offered, each left out with
"The assistant is working in this project now", and the session open in the running assistant is left out with "This
session is open in the assistant now". A session of another project that is old enough is still offered.

### AA-03 What cannot be told

`ai-assistants-cannot-tell`. Scan. Nothing of the assistant is offered; every session is left out with "Fresher could
not tell what the assistant is working on now", and the card says nothing is to clean here.

### AA-04 The developer's Mac, Claude Code running

`npm run dev`, scan, no confirmation. The sessions of the projects Claude Code runs in are left out `in-use` or `open`;
the ones open are named by their projects. Nothing of `memory/`, settings, skills or the prompt history is offered. The
titles name the real projects. **No "could not tell" line appears while Claude Code runs normally.** Nothing is
removed.

### AA-05 A session written to after the scan

`ai-assistants`. Scan, then write to one offered session (resume it from a terminal, or append a line to its file),
then select it and confirm. The cleanup skips it with "It was written to after the scan, so Fresher left it alone" and
"Scan again and review it once more"; it is not in the Trash. The other offered session goes as in AA-01.
