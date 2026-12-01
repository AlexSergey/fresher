# Finished git worktrees

**Since:** 2026-12-01 · **Proposed by:** the agent

## Problem

Git worktrees pile up: a developer, and more and more often an AI coding assistant working on several tasks at once,
checks out a branch into its own folder, the branch is merged, and the folder stays with a full copy of the sources
and, often, its own `node_modules` or `target`. Each one is a project of its own size, and none of them is the one
being worked on.

## Direction

- Find worktree folders by their `.git` file, which points at `<repository>/.git/worktrees/<name>`, and name each by
  its repository and branch.
- Offer a worktree only when it is finished: its branch is merged into the repository's main branch, it has nothing
  uncommitted or unpushed, and nothing changed in it lately. Anything uncertain is left out with its reason, never
  offered.
- Remove it the way git does (`git worktree remove`, which itself refuses a worktree with changes), so the repository
  forgets it too, rather than only moving the folder to the Trash.
- Danger level **Medium**: the sources come back from git, but local files git does not track would be lost.
- A worktree whose repository is gone (moved or deleted) is a separate case: nothing points at it any more; offered at
  **High**, since it may hold the only copy of unmerged work.
- Open questions: modules never run git today (`stale-projects` reads only folder times); is running git, read-only
  for the checks and `git worktree remove` for the act, acceptable here? Do assistants keep their worktrees in known
  places worth naming as such (a link to [AI coding assistants' data](./ai-coding-assistants-data.md))?
