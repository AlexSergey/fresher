# An uninstall measures again the parts removed in part

**Agreed:** 2026-12-23, by the controller of plan [065](../plans/065-long-cleanups/readme.md) (the final review; the user
to check) · **Due at:** the next change to the uninstall's plan, or when a user meets it

## What is postponed

A cleanup stopped part way through an app's folder leaves a part whose size is not known. Until the next scan an
uninstall of that app counts the part as nothing, so its confirmation shows a lower bound and more can go to the Trash
than it says: [known issue](../known-issues/app-uninstall-after-a-stopped-clean-shows-too-little.md).

## What doing it needs

- When an uninstall is prepared, the parts at or below a path of `Results::in_part` measured on the disk again, as the
  bundle is today, so the confirmation shows the true size. A large folder takes time to read: the wait must be shown and
  must be possible to cancel.
- Then `PlanItem::growth_base` goes, and the guard tells growth from the size the user confirmed.
- The known issue closed, with its row.
