# A receipt after a cleanup

**Since:** 2026-12-09

## Problem

After a cleanup the result screen says how much was freed, and the journal keeps the details, but there is no single
thing to save or show later: what went, from where, how big, and how to get it back.

## Direction

- After a cleanup, "Save receipt" writes a plain text file the user chooses where to put: the date, each removed
  category with its size and paths, whether it went to the Trash or was deleted, and for each the way back (Put back
  from the Trash, or the command from [`how-to-get-it-back.md`](./how-to-get-it-back.md)).
- Written only when the user presses the button; never sent anywhere.
- The same receipt can be saved later from any journal entry.

Open questions:

- Plain text only, or also Markdown for pasting into an issue?
- Full paths can be long and private: list them, or only the folders they are in?
