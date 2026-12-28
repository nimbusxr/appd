#!/usr/bin/env bash
# Whether the pull request that the merge queue is about to merge passed on the very same files: main has not moved since. Each run of a
# pull request keeps which files it had (`tested-tree`). It ends with 0 if one passed.
#   REPO=owner/name GH_TOKEN=… .github/ci/tested.sh gh-readonly-queue/main/pr-<number>-<commit of main>
set -euo pipefail

[[ "${1:-}" =~ /pr-([0-9]+)-[0-9a-f]{40}$ ]] || exit 1
head=$(gh api "repos/$REPO/pulls/${BASH_REMATCH[1]}" --jq .head.sha)
tree=$(git rev-parse 'HEAD^{tree}')
for run in $(gh api "repos/$REPO/actions/workflows/ci.yml/runs?event=pull_request&head_sha=$head&status=success" --jq '.workflow_runs[].id'); do
  into=$(mktemp -d)
  if gh run download "$run" -R "$REPO" -n tested-tree -D "$into" > /dev/null 2>&1 && [[ "$(cat "$into/tested-tree")" == "$tree" ]]; then
    echo "run $run passed on these files: nothing is run again" >&2
    exit 0
  fi
done
exit 1
