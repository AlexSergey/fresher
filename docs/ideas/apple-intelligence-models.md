# Apple Intelligence models

**Since:** 2026-12-01 · **Proposed by:** the agent

## Problem

macOS downloads the on-device models of Apple Intelligence, often more than 10 GB, into system storage. The user never
chose to download them, does not see them in the Finder, and many have never used the features. The space shows up as
an unexplained part of "System Data".

## Direction

- Name the models' storage, with its size, on the map and in the explanation of system storage (a link to
  [Intelligent Storage Explainer](./storage-explainer.md)), never as "System Data".
- The app does not delete files under `/System` or other places macOS manages. It says what to do instead: turn Apple
  Intelligence off in System Settings, after which macOS removes the models itself, and what the user loses by that.
- Open questions: where exactly the assets live on each macOS version and whether their size can be read without
  administrator rights; whether turning the feature off really frees the space, and how soon; whether other system
  model assets (dictation, translation languages) belong in the same place.
