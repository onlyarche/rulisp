#!/bin/sh
# required-ci-green.sh SHA
#
# docs/stability.md §5 says a host is supported exactly when it is a
# REQUIRED CI job, and docs/releasing.md step 4 says never to tag on a red
# run. This makes both checkable: exit 0 iff the latest ci.yml run for SHA
# has every job whose name ends in "(required)", plus the MSRV job and the
# "cargo tests" job (the Rust API gate, the manifest golden, trybuild, the
# signal audit and clippy run there), concluded "success". No run, a run still in progress, or a missing job
# is a refusal — the tag comes after the wait, not before it. blobs.yml's
# release job runs this before it attaches a single asset.
#
# Needs `gh` (any version: only `gh api` is used) with a token that can
# read Actions. REPO defaults to $GITHUB_REPOSITORY, then the checkout's
# origin. Self-test hook: JOBS_TSV=<file> skips the lookup and judges the
# given "name<TAB>status<TAB>conclusion" lines instead.
#
# The lookup wants the full SHA (the API's head_sha filter answers a short
# one with no runs), so SHA is resolved in the checkout first — a short
# SHA, a tag or HEAD will do — and outside one only 40 hex digits pass.
# Each `gh api` call gets three attempts, five seconds apart: a GitHub 5xx
# has refused a release before (docs/releasing.md step 7).
set -e
SHA=$1
[ -n "$SHA" ] || { echo "usage: required-ci-green.sh SHA"; exit 2; }
REPO=${GITHUB_REPOSITORY:-$(gh repo view --json nameWithOwner --jq .nameWithOwner 2>/dev/null)}
MIN_REQUIRED=${MIN_REQUIRED:-8}   # six "(required)" hosts + MSRV + cargo tests today

TSV=${JOBS_TSV:-}
if [ -z "$TSV" ]; then
    if FULL=$(git rev-parse --verify --quiet "$SHA^{commit}" 2>/dev/null); then
        SHA=$FULL
    else
        case $SHA in *[!0-9a-f]*) SHA= ;; esac
        [ "${#SHA}" -eq 40 ] || { echo "release refused: '$1' is not a commit in this checkout and not a full 40-hex SHA"; exit 2; }
    fi
    api() {   # api PATH JQ — stdout only from the attempt that succeeds
        for try in 1 2 3; do
            if out=$(gh api "$1" --jq "$2"); then printf '%s\n' "$out"; return 0; fi
            [ "$try" -eq 3 ] || { echo "gh api failed (attempt $try of 3), retrying in 5 s" >&2; sleep 5; }
        done
        echo "release refused: gh api $1 failed three times" >&2
        return 1
    }
    RUN=$(api "repos/$REPO/actions/workflows/ci.yml/runs?head_sha=$SHA&per_page=20" \
              '.workflow_runs | sort_by(.created_at) | last | .id // empty')
    [ -n "$RUN" ] || { echo "release refused: no CI run for $SHA — push the commit, let CI finish, then tag"; exit 1; }
    TSV=$(mktemp)
    api "repos/$REPO/actions/runs/$RUN/jobs?per_page=100" \
        '.jobs[] | "\(.name)\t\(.status)\t\(.conclusion // "none")"' > "$TSV"
    echo "CI run $RUN for $SHA:"
fi
cat "$TSV"

n=$(awk -F'\t' '$1 ~ /\(required\)$/ || $1 ~ /^MSRV / || $1 ~ /^cargo tests / {n++} END {print n+0}' "$TSV")
if [ "$n" -lt "$MIN_REQUIRED" ]; then
    echo "release refused: only $n required jobs found (expected at least $MIN_REQUIRED) — were the job names changed?"
    exit 1
fi
bad=$(awk -F'\t' '($1 ~ /\(required\)$/ || $1 ~ /^MSRV / || $1 ~ /^cargo tests /) && $3 != "success" {print "  " $1 " -> " $2 "/" $3}' "$TSV")
if [ -n "$bad" ]; then
    printf 'release refused: required CI job not green on %s:\n%s\n' "$SHA" "$bad"
    exit 1
fi
echo "required CI jobs green on $SHA ($n jobs)"
