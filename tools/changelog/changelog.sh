#!/usr/bin/env bash
# Works with CHANGELOG.md and the entries in changelog.d/. See changelog.d/README.md.
#
#   tools/changelog/changelog.sh release <version> [<date>]
#       Moves every entry into CHANGELOG.md as the section "## [<version>] - <date>", updates the
#       comparison links at the bottom, and deletes the entries. The date defaults to today (UTC).
#   tools/changelog/changelog.sh preview
#       Prints the entries merged into one section's body, without changing anything.
#   tools/changelog/changelog.sh notes <version>
#       Prints the body of the section for <version>. If CHANGELOG.md has none, prints the entries
#       merged, as `preview` does (a pre-release is tagged before its entries are merged). Prints
#       nothing if there is neither.
#
# Run it from the repository root. It needs only bash, awk, sed and git.
set -euo pipefail

CHANGELOG=CHANGELOG.md
DIR=changelog.d
REPO_URL=https://github.com/rrgmc/ticktapdrum
# The Keep a Changelog headings, in the order a section lists them. An entry's file name ends in
# one of them in lower case: `<branch>.<type>.md`, such as `pattern-rename.added.md`.
KINDS=(Added Changed Deprecated Removed Fixed Security)

die() {
  echo "changelog: $*" >&2
  exit 1
}

# The entry files, sorted by name. README.md explains the folder and is not an entry.
entries() {
  find "$DIR" -maxdepth 1 -type f -name '*.md' ! -name README.md | LC_ALL=C sort
}

# The type an entry's file name ends in, in lower case: `added` for `x.added.md`.
type_of() {
  local name="${1##*/}"
  name="${name%.md}"
  [ "$name" != "${name%.*}" ] || return 0
  echo "${name##*.}"
}

# Prints the entries merged: one "### <kind>" heading per kind that has items, in KINDS order.
merged() {
  local files file kind type bad=0
  mapfile -t files < <(entries)
  [ "${#files[@]}" -gt 0 ] || return 0

  # Every entry's name ends in a known type, and it holds only the list: no headings.
  local types=" ${KINDS[*],,} "
  for file in "${files[@]}"; do
    type=$(type_of "$file")
    if [ -z "$type" ] || [[ "$types" != *" $type "* ]]; then
      echo "$file: the name must end in .<type>.md, where <type> is one of:${types% }" >&2
      bad=1
    fi
  done
  awk '
    /^#/ { printf "%s:%d: no headings; the file name gives the type\n", FILENAME, FNR > "/dev/stderr"; bad = 1 }
    END { exit bad }
  ' "${files[@]}" || bad=1
  [ "$bad" = 0 ] || die "fix the entries above; see $DIR/README.md"

  local first=1 kind_files body
  for kind in "${KINDS[@]}"; do
    kind_files=()
    for file in "${files[@]}"; do
      [ "$(type_of "$file")" = "${kind,,}" ] && kind_files+=("$file")
    done
    [ "${#kind_files[@]}" -gt 0 ] || continue
    # Blank lines are dropped, so the items of all the entries form one list.
    body=$(awk '!/^[ \t]*$/' "${kind_files[@]}")
    [ -n "$body" ] || continue
    [ "$first" = 1 ] || echo
    first=0
    printf '### %s\n\n%s\n' "$kind" "$body"
  done
}

# Prints the body of "## [<version>]" in CHANGELOG.md, without blank lines at either end.
section() {
  awk -v v="$1" '
    /^## \[/ { inside = (index($0, "## [" v "]") == 1); next }
    /^\[[^]]*\]: / { inside = 0 }
    inside { line[++n] = $0; if ($0 !~ /^[ \t]*$/) { if (!first) first = n; last = n } }
    END { for (i = first; first && i <= last; i++) print line[i] }
  ' "$CHANGELOG"
}

release() {
  local version="${1:-}" date="${2:-$(date -u +%F)}"
  [ -n "$version" ] || die "usage: $0 release <version> [<date>]"
  [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] || die "\"$version\" is not a version such as 1.2.0"
  grep -q -F "## [$version]" "$CHANGELOG" && die "$CHANGELOG already has a section for $version"
  grep -q -x '## \[Unreleased\]' "$CHANGELOG" || die "$CHANGELOG has no \"## [Unreleased]\" heading"

  local body
  body=$(merged)
  [ -n "$body" ] || die "$DIR holds no entries; nothing to release"

  # The version this one follows: the newest "## [x.y.z]" heading already in the file.
  local previous
  previous=$(sed -n 's/^## \[\([0-9][^]]*\)\].*/\1/p' "$CHANGELOG" | head -1)

  local tmp
  tmp=$(mktemp)
  BODY="$body" awk -v v="$version" -v d="$date" -v prev="$previous" -v url="$REPO_URL" '
    /^## \[Unreleased\]$/ {
      print; print ""; print "## [" v "] - " d; print ""; print ENVIRON["BODY"]
      next
    }
    /^\[Unreleased\]: / {
      print "[Unreleased]: " url "/compare/v" v "...HEAD"
      if (prev != "") print "[" v "]: " url "/compare/v" prev "...v" v
      else print "[" v "]: " url "/releases/tag/v" v
      next
    }
    { print }
  ' "$CHANGELOG" > "$tmp"
  mv "$tmp" "$CHANGELOG"

  local files
  mapfile -t files < <(entries)
  if git rev-parse --is-inside-work-tree > /dev/null 2>&1; then
    git rm -q --ignore-unmatch -- "${files[@]}"
  fi
  rm -f -- "${files[@]}"
  echo "Added $version to $CHANGELOG and removed ${#files[@]} entries from $DIR."
}

notes() {
  local version="${1:-}"
  [ -n "$version" ] || die "usage: $0 notes <version>"
  local body
  body=$(section "$version")
  if [ -z "$body" ]; then
    body=$(merged)
  fi
  [ -z "$body" ] || printf '%s\n' "$body"
}

[ -f "$CHANGELOG" ] || die "run this from the repository root, where $CHANGELOG is"

case "${1:-}" in
  release) shift; release "$@" ;;
  preview) merged ;;
  notes) shift; notes "$@" ;;
  *) die "usage: $0 release <version> [<date>] | preview | notes <version>" ;;
esac
