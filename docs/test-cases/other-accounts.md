# The disk card names the Mac's other accounts

What only a person can see of the disk card's line about other accounts (plan 058): the line under the legend, the names
it gives, and that it never appears without a reason. The autotests hold the engine and the card with fake accounts;
these cases run them on a sandbox and on a real Mac. Nothing is removed in any of them.

## Setup

From the repository's root, the development build in sandbox mode, for OA-01:

```sh
rm -rf sandbox/other-accounts && npm run dev:sandbox -- other-accounts    # OA-01
```

The sandbox states two other accounts, `admin` and `anna`, and the scan of the sandbox on the real volume leaves 1 GB or more unmeasured. OA-02 needs a
real Mac with a second account and runs with `npm run dev`; OA-03 runs on a Mac with one account, or on the sandbox of
another feature. Quit the window before starting the next one.

## Cases

### OA-01 The sandbox's accounts

`other-accounts`. Scan. Under the disk card's legend one line, started by an amber "!" mark, says in bold that the Mac has 2 other accounts: admin, anna, and then
that
their files are most likely a large part of the size Fresher could not measure, and to log in as each and run Fresher
there; System Settings → General → Storage shows the space they take. The line never names the accounts of the Mac the
sandbox runs on.

### OA-02 A real Mac with a second account

`npm run dev` (the real home), scan. The line under the legend names the other account. Open System Settings → General
→ Storage: the space it shows for that account is the one the line points to. Nothing is removed.

### OA-03 A Mac with one account has no line

A Mac with no other account, or the sandbox of another feature (for example `large-files`): scan. The disk card shows
no line about other accounts.
