# Old Terraform caches

**Danger level:** Medium · **Rule:** none (the module's code, `modules/stale-projects`) · **Since:** unreleased

**Example:** `.terraform` of a Terraform project you have not changed in a year

## What it is

The providers and modules Terraform downloaded for a project into its `.terraform` folder, held beside the project's
dependency lock file `.terraform.lock.hcl`, in projects you have not changed for a long time. Terraform's backend
settings (`.terraform/terraform.tfstate`) and the selected workspace (`.terraform/environment`) also live in this
folder.

## Where it lives

Beside a `.terraform.lock.hcl` marker: `.terraform`. Only the folder itself is offered; `terraform.tfstate` and
`terraform.tfstate.d` beside it are state files, are never offered and are left untouched.

## What happens if you remove it

Your code, the lock file and every state file stay. `terraform init` downloads the providers and modules again and
writes the backend settings again from your configuration. It needs the network, access to the configured backend and
whatever credentials that backend uses. Settings you gave only on the command line (`terraform init -backend-config`)
are kept in `.terraform` alone: give them again. If the project selected a workspace other than `default`, `.terraform`
holds its name in `environment`: after removal Terraform falls back to `default` until you run
`terraform workspace select` with that name again. Select the workspace before the next `apply`, or the apply may target
`default` instead of the intended workspace.

## How the app decides

The module `stale-projects`, by the project's age as for the other categories: a project is stale when nothing in it
changed for a long time, and the same age setting applies. A `.terraform` folder is offered only when the module matched
it by name directly beside `.terraform.lock.hcl`; a `.terraform` folder without that marker is a cache of nothing and is
not claimed. Nor is one that holds a `.git` or a project anywhere inside: Terraform keeps a module it cloned from a git
repository with its `.git`, so such a folder is not found. `terraform.tfstate` and `terraform.tfstate.d` are not
artifact folders and are never offered. Its reason names `terraform init`. Nothing is run and links are not followed.
The folder goes to the Trash.
