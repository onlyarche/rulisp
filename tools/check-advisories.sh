#!/bin/sh
# check-advisories.sh [LOCKFILE] — the known advisories against the
# crates.io packages of Cargo.lock, or of LOCKFILE. The release assets are
# built from the tag's Cargo.lock (blobs.yml, `--locked`), so its versions
# are the ones a release can carry (SECURITY.md, "Supported versions"). Run
# before each tag (docs/releasing.md step 4) and every week by
# .github/workflows/advisories.yml.
#
# Asks osv.dev, which carries both RustSec and GitHub's advisory
# database; each of those alone has missed a record the other had. One
# batch query, then one query per package with a hit, for the summaries;
# each sends crate names and versions and nothing else. Prints
# "<crate> <version> <id> <summary>" for every record and exits 1, or
# prints "no known advisories: N packages checked (osv.dev)" and exits 0.
# Exits 2 when it could not ask or the answer is not whole: no crates.io
# package in the file, osv.dev unreachable after three tries, an answer
# short of the queries or cut into pages (the records it got listed first).
#
# The rule is any record against any package in the lockfile, with no
# allow-list. Whether an advisory reaches an asset — the target, the
# features, whether the affected function is called — is a judgment this
# script cannot make, and a package no asset compiles is fixed by the
# same targeted `cargo update -p` as one an asset does (0.8.2 moved
# three such along with the rest, and left nothing to allow). A record
# that names no fixed version (such as an unmaintained notice) has no
# update to make: it is still listed, and the maintainer decides it
# before the tag (docs/releasing.md step 4). Needs curl and jq. POSIX sh.
set -e
TOOLS=$(dirname "$0")
LOCK=${1:-$TOOLS/../Cargo.lock}
API=https://api.osv.dev/v1
[ -r "$LOCK" ] || { echo "check-advisories.sh: cannot read $LOCK" >&2; exit 2; }
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT

# "name version" for each [[package]] whose source is crates.io
awk -F'"' '
    function emit() {
        if (src == "registry+https://github.com/rust-lang/crates.io-index") print name, ver
        name = ver = src = ""
    }
    /^\[/                { emit(); pkg = /^\[\[package\]\]/; next }
    pkg && /^name = /    { name = $2 }
    pkg && /^version = / { ver = $2 }
    pkg && /^source = /  { src = $2 }
    END                  { emit() }' "$LOCK" > "$TMP/pkgs"
N=$(wc -l < "$TMP/pkgs" | tr -d ' ')
[ "$N" -gt 0 ] || { echo "check-advisories.sh: no crates.io package in $LOCK" >&2; exit 2; }

ask() {   # ask ENDPOINT REQUEST ANSWER
    sh "$TOOLS/retry.sh" 3 15 curl -fsS --max-time 60 \
        -H 'Content-Type: application/json' --data-binary "@$2" -o "$3" "$API/$1" \
        || { echo "check-advisories.sh: no answer from $API/$1" >&2; exit 2; }
}

jq -R -n '{queries: [inputs | split(" ")
                     | {package: {ecosystem: "crates.io", name: .[0]}, version: .[1]}]}' \
    "$TMP/pkgs" > "$TMP/batch"
ask querybatch "$TMP/batch" "$TMP/answer"
jq -e --argjson n "$N" '.results | length == $n' "$TMP/answer" > /dev/null \
    || { echo "check-advisories.sh: osv.dev's answer does not cover the $N queries" >&2; exit 2; }

# the packages with at least one record, in the lockfile's order
jq -r --rawfile p "$TMP/pkgs" '($p | split("\n")) as $pk
    | .results | to_entries[] | select((.value.vulns // []) | length > 0) | $pk[.key]' \
    "$TMP/answer" > "$TMP/hits"
# osv.dev may page an answer, and a query past its time limit can come
# back with a page token and no record yet: not a whole answer, whether
# or not records came with it
paged=$(jq 'any(.results[]; has("next_page_token"))' "$TMP/answer")
if [ ! -s "$TMP/hits" ]; then
    [ "$paged" = false ] \
        || { echo "check-advisories.sh: osv.dev's answer came in pages; ask again" >&2; exit 2; }
    echo "no known advisories: $N packages checked (osv.dev)"
    exit 0
fi
while read -r name ver; do
    jq -n --arg n "$name" --arg v "$ver" \
        '{package: {ecosystem: "crates.io", name: $n}, version: $v}' > "$TMP/one"
    ask query "$TMP/one" "$TMP/records"
    jq -r --arg nv "$name $ver" \
        '(.vulns // [])[] | "\($nv) \(.id) \(.summary // "-" | gsub("\\s+"; " "))"' "$TMP/records"
    jq -e 'has("next_page_token") | not' "$TMP/records" > /dev/null || paged=true
done < "$TMP/hits"
[ "$paged" = false ] \
    || { echo "check-advisories.sh: osv.dev's answer came in pages; the list above may be short; ask again" >&2; exit 2; }
records=$(jq '[.results[].vulns // [] | length] | add' "$TMP/answer")
echo "check-advisories.sh: $records records on $(wc -l < "$TMP/hits" | tr -d ' ') of $N packages" >&2
exit 1
