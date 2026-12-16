# Testers' feedback on 0.1.0

**Agreed:** 2026-11-26 and 2026-11-27, by the user, who relayed it · **Due at:** 0.6.0 planning (moved from 0.2.0
planning by the agent on 2026-12-16, under the user's delegation: both open points need mockups and the user)

## What is postponed

The first outside feedback on the 0.1.0 release, from developers who ran it on their own Macs. Each point is weighed
when 0.2.0 is planned; a point taken into a plan, or dropped by the user, leaves this file, and the file and its row
go with the last one.

## The first tester (2026-11-26)

### What worked

- The split into categories by how safe they are to remove reads well.
- It found long-unused `node_modules` folders.
- Its numbers matched what another cleaner showed for the same places (npm's cache).
- Xcode's old builds that are no longer used were found; another cleaner does not find them. "If it is worked on
  further, it will be great."

### What did not

1. **How to remove what was found was not obvious.** The selection bar at the bottom of the window did not catch the
   eye; the tester looked for the way to remove the items for a while. Needs a design: a more visible bar, a "Review"
   step in sight once something is ticked, or a hint on the first tick (mockup first).
2. **Where the rest of the disk went.** The tester could clean 5–6 GB at most while the disk was nearly full, and did
   not know where the rest went. The storage map (plan [012](../plans/012-storage-map/readme.md)) and the Largest
   screen answer part of it, but the tester did not reach them from the result. Largest's Folders (plan
   [044](../plans/044-largest-folders/readme.md)) answers part of it too: the big folders left alone. The line on the
   scan's result is still open. Leads:
   [Intelligent Storage Explainer](../ideas/storage-explainer.md), [System Data Analyzer](../ideas/system-data-analyzer.md),
   and a line on the scan's result that says how much of the used space it explains and where to look for the rest.

The first tester's other points left this file: the AI assistants' data (plan
[053](../plans/053-ai-assistants-data/readme.md)), big projects left alone (plan
[044](../plans/044-largest-folders/readme.md)), other accounts (plan [058](../plans/058-other-accounts/readme.md));
.NET packages and many small places stay ideas ([.NET and NuGet packages](../ideas/dotnet-nuget-packages.md),
[Many small places that add up](../ideas/many-small-places.md)). The second tester's two points (who it is for, a
Troubleshooting section on the site) were done on `main` on 2026-11-27.
