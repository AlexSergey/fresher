#!/bin/bash
# Fresher's disk analyzer (plan 057): a read-only report of where the space of this Mac went.
# It reads and measures; it writes one report file and nothing else. Run: bash analyze.sh [--threshold-mb N]
set -euo pipefail

readonly FORMAT_VERSION=1
readonly MIN_THRESHOLD_KB=204800 # 200 MB
readonly THRESHOLD_PER_MILLE=5   # 0.5 % of the used space

usage() {
  cat <<'EOF'
Usage: bash analyze.sh [--threshold-mb N]

Writes a report of where the disk space went to ~/Downloads/fresher-analysis-<date>-<time>.txt.
It removes nothing, sends nothing, and asks for no password.

  --threshold-mb N   name folders and files of at least N MB
                     (default: 0.5 % of the used space, at least 200 MB)
  --help             this text
EOF
}

threshold_mb=""
while [ $# -gt 0 ]; do
  case "$1" in
    --threshold-mb)
      if [ $# -lt 2 ] || ! [[ "$2" =~ ^[1-9][0-9]*$ ]]; then
        echo "analyze.sh: --threshold-mb needs a whole number of megabytes" >&2
        usage >&2
        exit 2
      fi
      threshold_mb="$2"
      shift 2
      ;;
    --help | -h)
      usage
      exit 0
      ;;
    *)
      echo "analyze.sh: unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

# Where each system tool lives; a test points ANALYZE_BIN at fakes.
tool() {
  local name="$1" system_dir="$2"
  if [ -n "${ANALYZE_BIN:-}" ]; then
    printf '%s/%s' "$ANALYZE_BIN" "$name"
  else
    printf '%s/%s' "$system_dir" "$name"
  fi
}
DF=$(tool df /bin)
DU=$(tool du /usr/bin)
DISKUTIL=$(tool diskutil /usr/sbin)
PLUTIL=$(tool plutil /usr/bin)
TMUTIL=$(tool tmutil /usr/bin)
SYSCTL=$(tool sysctl /usr/sbin)
LSOF=$(tool lsof /usr/sbin)
DSCL=$(tool dscl /usr/bin)
SW_VERS=$(tool sw_vers /usr/bin)
UNAME=$(tool uname /usr/bin)

ROOT="${ANALYZE_ROOT:-/System/Volumes/Data}"
ROOT="${ROOT%/}"
VM_DIR="${ANALYZE_VM:-/System/Volumes/VM}"
OUT_DIR="${ANALYZE_OUT:-$HOME/Downloads}"
NOW="${ANALYZE_NOW:-$(/bin/date +%Y%m%d-%H%M%S)}"

if ! [ -d "$OUT_DIR" ] || ! [ -w "$OUT_DIR" ]; then
  echo "analyze.sh: cannot write to $OUT_DIR" >&2
  exit 1
fi

work=$(/usr/bin/mktemp -d "${TMPDIR:-/tmp}/fresher-analysis.XXXXXX")
partial="$OUT_DIR/.fresher-analysis-$NOW.partial"
cleanup() {
  /bin/rm -rf "$work"
  /bin/rm -f "$partial"
}
trap cleanup EXIT
trap 'exit 130' INT TERM

say() { printf '%s\n' "$*" >&2; }

say "Fresher's disk analyzer. It reads this Mac's disk and writes one report to $OUT_DIR."
say "The report holds: the volumes and their used space, snapshots, swap, the accounts on this Mac (their names"
say "replaced), files held open after deletion, and the folders and files that are big for this disk, with their"
say "paths (your home as ~). Nothing smaller is named, no file is opened, nothing is removed or sent."
say "It can take several minutes."

# --- Accounts first: their homes are replaced in every path of the report.
say "- accounts"
map="$work/map.tsv" # prefix TAB replacement, longest first
accounts="$work/accounts.tsv"
: >"$accounts"
accounts_status=ok
if users=$("$DSCL" . -list /Users UniqueID 2>/dev/null); then
  n=0
  while read -r name uid; do
    [ -n "$name" ] || continue
    case "$name" in _*) continue ;; esac
    [[ "$uid" =~ ^[0-9]+$ ]] || continue
    [ "$uid" -ge 500 ] || continue
    home=$("$DSCL" . -read "/Users/$name" NFSHomeDirectory 2>/dev/null | /usr/bin/awk '{ sub(/^NFSHomeDirectory:[ ]*/, ""); print; exit }') || home=""
    if [ -n "$home" ] && { [ "$home" = "$HOME" ] || [ "$ROOT$home" = "$HOME" ]; }; then
      label="you"
      shown="~"
    else
      n=$((n + 1))
      label="account-$n"
      shown="/Users/$label"
    fi
    readable=no
    if [ -n "$home" ] && [ -r "$ROOT$home" ] && [ -x "$ROOT$home" ]; then readable=yes; fi
    if [ -n "$home" ] && [ "$label" != "you" ]; then
      printf '%s\t%s\n' "$ROOT$home" "$shown" >>"$work/map.raw"
      printf '%s\t%s\n' "$home" "$shown" >>"$work/map.raw"
    fi
    printf '%s\t%s\t%s\t%s\n' "$label" "$uid" "$shown" "$readable" >>"$accounts"
  done <<<"$users"
else
  accounts_status="failed: dscl $?"
fi
printf '%s\t~\n' "$HOME" >>"$work/map.raw"
[ "$ROOT$HOME" = "$HOME" ] || printf '%s\t~\n' "$ROOT$HOME" >>"$work/map.raw"
/usr/bin/awk -F'\t' '{ print length($1) "\t" $0 }' "$work/map.raw" | /usr/bin/sort -rn | /usr/bin/awk -F'\t' '{ print $2 "\t" $3 }' >"$map"

# Replaces the mapped home prefixes in every line, and with `anon root` the walked root's prefix too (the tree's paths
# then read as the Mac's own): a prefix counts only when the path goes on with "/" or ends there.
anon() {
  local strip=""
  [ "${1:-}" = root ] && strip="$ROOT"
  /usr/bin/awk -v root="$strip" -v mapfile="$map" '
    BEGIN {
      FS = "\t"; n = 0
      while ((getline line < mapfile) > 0) { split(line, p, "\t"); n++; from[n] = p[1]; to[n] = p[2] }
      if (root != "") { n++; from[n] = root; to[n] = "" }
    }
    function swap(s,    i, out, at, rest, next_char) {
      for (i = 1; i <= n; i++) {
        out = ""
        while ((at = index(s, from[i])) > 0) {
          rest = substr(s, at + length(from[i]))
          next_char = substr(rest, 1, 1)
          if (next_char == "" || next_char == "/" || next_char == "\t" || next_char == " " || next_char == ")") {
            repl = to[i]
            if (repl == "" && next_char != "/") repl = "/"
            out = out substr(s, 1, at - 1) repl
          } else {
            out = out substr(s, 1, at - 1 + length(from[i]))
          }
          s = rest
        }
        s = out s
      }
      return s
    }
    { print swap($0) }
  '
}

# Runs one data tool into a section; a failure is written in the section and the report goes on.
# Exit codes listed in $ok_codes (space-separated) are not failures.
section_of() {
  local file="$1" ok_codes="$2"
  shift 2
  local code=0
  "$@" >"$file" 2>/dev/null || code=$?
  if [ "$code" -ne 0 ] && ! [[ " $ok_codes " == *" $code "* ]]; then
    printf 'failed: %s %s\n' "${1##*/}" "$code" >"$file"
  fi
}

report="$work/report.txt"
{
  printf 'fresher-analysis\t%s\t%s\n' "$FORMAT_VERSION" "$NOW"
} >"$report"

# --- meta
say "- meta"
{
  printf '## meta\n'
  printf 'macos\t%s\n' "$("$SW_VERS" -productVersion 2>/dev/null || echo unknown)"
  printf 'build\t%s\n' "$("$SW_VERS" -buildVersion 2>/dev/null || echo unknown)"
  printf 'arch\t%s\n' "$("$UNAME" -m 2>/dev/null || echo unknown)"
  if [ "$(/usr/bin/id -u)" -eq 0 ]; then printf 'root\tyes\n'; else printf 'root\tno\n'; fi
  printf 'walked\t%s\n' "$ROOT"
} >>"$report"

# --- access: a folder only Full Disk Access opens.
say "- access"
{
  printf '## access\n'
  probe="$HOME/Library/Safari"
  if ! [ -e "$probe" ]; then
    printf 'full-disk-access\tunknown\n'
  elif /bin/ls "$probe" >/dev/null 2>&1; then
    printf 'full-disk-access\tyes\n'
  else
    printf 'full-disk-access\tno\n'
  fi
} >>"$report"

# --- df
say "- volumes"
section_of "$work/df" "" "$DF" -k -l
{ printf '## df\n'; anon <"$work/df"; } >>"$report"

used_kb=$("$DF" -k "$ROOT" 2>/dev/null | /usr/bin/awk 'NR == 2 { print $3 }') || used_kb=""
[[ "$used_kb" =~ ^[0-9]+$ ]] || used_kb=0
if [ -n "$threshold_mb" ]; then
  threshold_kb=$((threshold_mb * 1024))
else
  threshold_kb=$((used_kb * THRESHOLD_PER_MILLE / 1000))
  [ "$threshold_kb" -ge "$MIN_THRESHOLD_KB" ] || threshold_kb=$MIN_THRESHOLD_KB
fi
{
  printf 'used-kb\t%s\n' "$used_kb"
  printf 'threshold-kb\t%s\n' "$threshold_kb"
} >"$work/threshold"

# --- apfs
say "- APFS volumes"
code=0
"$DISKUTIL" apfs list -plist 2>/dev/null >"$work/apfs.plist" || code=$?
{
  printf '## apfs\n'
  if [ "$code" -ne 0 ]; then
    printf 'failed: diskutil %s\n' "$code"
  elif ! "$PLUTIL" -convert json -o - - <"$work/apfs.plist" 2>/dev/null | anon; then
    printf 'failed: plutil\n'
  fi
  printf '\n'
} >>"$report"

# --- snapshots
# The walked volume's, never `/`'s: the snapshot of `/` is the sealed system itself, not space the walk misses.
say "- snapshots"
section_of "$work/tm" "" "$TMUTIL" listlocalsnapshots "$ROOT"
section_of "$work/snaps" "" "$DISKUTIL" apfs listSnapshots "$ROOT"
{
  printf '## snapshots\n'
  anon <"$work/tm"
  printf '## apfs-snapshots\n'
  anon <"$work/snaps"
} >>"$report"

# --- vm
say "- swap and sleep image"
{
  printf '## vm\n'
  section_of "$work/swap" "" "$SYSCTL" vm.swapusage
  cat "$work/swap"
  if [ -d "$VM_DIR" ]; then
    for f in "$VM_DIR"/*; do
      [ -f "$f" ] || continue
      printf 'file\t%s\t%s\n' "$(/usr/bin/stat -f %z "$f")" "${f##*/}"
    done
  fi
} >>"$report"

# --- accounts
{
  printf '## accounts\n'
  if [ "$accounts_status" = ok ]; then cat "$accounts"; else printf '%s\n' "$accounts_status"; fi
} >>"$report"

# --- held: files deleted while a process still holds them (lsof answers 1 when there are none).
say "- files held open after deletion"
section_of "$work/held.raw" "1" "$LSOF" -nP +L1 -Fcsn
{
  printf '## held\n'
  if [[ "$(/usr/bin/head -c 7 "$work/held.raw")" == "failed:" ]]; then
    cat "$work/held.raw"
  else
    # One row per deleted file of 1 MB or more: its size, how many processes hold it, the first one's name; then the
    # total of every held file, small ones too.
    /usr/bin/awk '
      /^p/ { cmd = ""; size = "" }
      /^c/ { cmd = substr($0, 2) }
      /^f/ { size = "" }
      /^s/ { size = substr($0, 2) }
      /^n/ {
        if (size == "") next
        path = substr($0, 2)
        if (!(path in bytes)) { bytes[path] = size; first[path] = cmd; order[++n] = path }
        holders[path]++
      }
      END {
        for (i = 1; i <= n; i++) {
          path = order[i]; total += bytes[path]
          if (bytes[path] >= 1048576) printf "%s\t%s\t%s\t%s\n", bytes[path], holders[path], first[path], path
        }
        printf "total\t%d\t%d\n", total, n
      }
    ' "$work/held.raw" | anon
  fi
} >>"$report"

# --- tree: one walk; folders and files at or above the threshold, with each folder's item count (files, links and
# empty folders under it).
say "- the whole disk (this is the long part)"
code=0
"$DU" -x -k -a "$ROOT" >"$work/du" 2>"$work/du.err" || code=$?
{
  printf '## tree\n'
  cat "$work/threshold"
  if [ "$code" -gt 1 ] || ! [ -s "$work/du" ]; then
    printf 'failed: du %s\n' "$code"
  else
    /usr/bin/awk -F'\t' -v limit="$threshold_kb" -v root="$ROOT" '
      function parent(p,    i) { i = match(p, /\/[^\/]*$/); return i > 1 ? substr(p, 1, i - 1) : "/" }
      {
        kb = $1; p = $2
        if (p in has_children) {
          items = count[p] + 0
          delete has_children[p]; delete count[p]
          up = parent(p); count[up] += items; has_children[up] = 1
          kind = (p == root) ? "root" : "folder"
          if (kb >= limit || kind == "root") printf "%s\t%s\t%s\t%s\n", kind, kb, items, p
        } else {
          up = parent(p); count[up] += 1; has_children[up] = 1
          if (p == root) printf "root\t%s\t0\t%s\n", kb, p
          else if (kb >= limit) printf "file\t%s\t1\t%s\n", kb, p
        }
      }
    ' "$work/du" | anon root
  fi

  # The walk's refusals, folded to the highest ones.
  printf '## unreadable\n'
  /usr/bin/awk '
    /: Permission denied$/ { sub(/^[^:]*: /, ""); sub(/: Permission denied$/, ""); print "permission\t" $0; next }
    /: Operation not permitted$/ { sub(/^[^:]*: /, ""); sub(/: Operation not permitted$/, ""); print "not-permitted\t" $0 }
  ' "$work/du.err" | /usr/bin/sort -t "$(printf '\t')" -k2,2 | /usr/bin/awk -F'\t' '
    last != "" && index($2, last "/") == 1 { next }
    { print; last = $2 }
  ' | anon root
  printf '## end\n'
} >>"$report"

# --- the file: a temporary name, then the final one, never over an existing report.
cp "$report" "$partial"
target="$OUT_DIR/fresher-analysis-$NOW.txt"
i=2
while [ -e "$target" ]; do
  target="$OUT_DIR/fresher-analysis-$NOW-$i.txt"
  i=$((i + 1))
done
/bin/mv -n "$partial" "$target"

say ""
say "Done: $target"
say "Read it before sending it: it holds only what is listed above."
