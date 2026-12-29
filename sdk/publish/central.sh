#!/usr/bin/env bash
# Signs the Maven repository in a folder and hands it to Maven Central, which looks at it and keeps it until it is told to publish it: so it is known that it
# takes all of it before anything is public anywhere. MAVEN_CENTRAL_TOKEN is <name:password of a token of central.sonatype.com>, and MAVEN_SIGNING_KEY an armored key
# (with a MAVEN_SIGNING_KEY_PASSWORD, if it has one).
#   sdk/publish/central.sh <folder> <what it is called there>   says the number it has there, once Maven Central has looked at it, or nothing if all of it is public
#   sdk/publish/central.sh --publish <number>
#   sdk/publish/central.sh --drop <number>                      for whoever stopped in between
#   sdk/publish/central.sh <folder> --only-signed <zip>         signs with the key and leaves what would be sent, for a dry run
set -euo pipefail
api=https://central.sonatype.com/api/v1/publisher
# (The address and the token are read from here: who looks at the list of processes sees neither.)
ask() { curl -fsS --retry 3 --config - "$@" <<< "header = \"Authorization: Bearer $(printf %s "$MAVEN_CENTRAL_TOKEN" | base64 | tr -d '\n')\""; }
# until <number> <state>...: Maven Central has come so far with it.
until_() {
  local id=$1 said state; shift
  for _ in $(seq 120); do
    said=$(ask --request POST "$api/status?id=$id"); state=$(jq -r .deploymentState <<< "$said")
    if [[ " $* " == *" $state "* ]]; then echo "$state" >&2; return; fi
    if [[ "$state" == FAILED ]]; then jq .errors <<< "$said" >&2; return 1; fi
    sleep 15
  done
  echo "Maven Central has not said yet what became of it: https://central.sonatype.com/publishing/deployments" >&2; return 1
}
case "$1" in
  --publish) ask --request POST "$api/deployment/$2"; until_ "$2" PUBLISHING PUBLISHED; exit ;;
  --drop) ask --request DELETE "$api/deployment/$2"; exit ;;
esac

folder=$(cd "$1" && pwd)
work=$(mktemp -d); trap 'gpgconf --homedir "$work/keys" --kill all 2> /dev/null || true; rm -rf "$work"' EXIT
mkdir -m 700 "$work/keys"
gpg() { command gpg --homedir "$work/keys" --batch --quiet --yes "$@"; }
gpg --import <<< "$MAVEN_SIGNING_KEY"

# (What Gradle writes to find the newest version by is Central's own to write there.)
mkdir "$work/bundle" && cp -R "$folder/." "$work/bundle" && find "$work/bundle" -name 'maven-metadata.xml*' -delete
find "$work/bundle" -type f ! -name '*.md5' ! -name '*.sha1' ! -name '*.sha256' ! -name '*.sha512' ! -name '*.asc' -print0 | while IFS= read -r -d '' file; do
  gpg --pinentry-mode loopback --passphrase-fd 3 --armor --detach-sign "$file" 3<<< "${MAVEN_SIGNING_KEY_PASSWORD:-}"
done
(cd "$work/bundle" && zip -qrX "$work/bundle.zip" .)
if [[ "${2:-}" == --only-signed ]]; then cp "$work/bundle.zip" "$3"; exit 0; fi

# What is there already cannot be sent again, and need not be.
first=$(cd "$work/bundle" && find . -name '*.pom' | sort | head -n 1 | sed 's|^\./||')
if curl -fsS -o /dev/null "https://repo1.maven.org/maven2/$first" 2> /dev/null; then echo "it is there: $first" >&2; exit 0; fi
id=$(ask --form "bundle=@$work/bundle.zip" "$api/upload?publishingType=USER_MANAGED&name=$(jq -rn --arg it "$2" '$it | @uri')")
echo "Maven Central has it, as $id" >&2
until_ "$id" VALIDATED
echo "$id"
