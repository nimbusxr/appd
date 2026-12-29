#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# A new workerd is tried before it is published: this takes the one that a run of workerd.yml built from the same, on whichever branch, and gives it the name it
# will be published under, on this machine only. For acceptance.yml; a release takes none but what is published.
#
#   sh .github/ci/workerd-of-a-run.sh ghcr.io/nimbusxr/workerd:1.20261225.1-0123456789ab
set -eu
name="${1##*:}"
case "$(uname -m)" in x86_64) arch=amd64 ;; *) arch=arm64 ;; esac
run=$(gh api "repos/$GITHUB_REPOSITORY/actions/artifacts?name=workerd-$name-$arch&per_page=20" --jq '[.artifacts[] | select(.expired | not)][0].workflow_run.id // empty')
[ -n "$run" ] || { echo "$1 is not published, and no run of workerd.yml has built it: gh workflow run workerd.yml --ref <this branch>, which takes an hour and a half" >&2; exit 1; }
echo "$1 is not published yet: this is what run $run built"
into=$(mktemp -d)
gh run download "$run" --repo "$GITHUB_REPOSITORY" --name "workerd-$name-$arch" --dir "$into"
chmod 755 "$into/workerd"
printf 'FROM scratch\nCOPY workerd /workerd\n' | docker build --quiet --tag "$1" --file - "$into"
