#!/usr/bin/env bash
# Signs the Maven repository in a folder and hands it to Maven Central, which looks at it and publishes it.
#   MAVEN_CENTRAL_TOKEN=<name:password of a token of central.sonatype.com> MAVEN_SIGNING_KEY=<an armored key> [MAVEN_SIGNING_KEY_PASSWORD=…] \
#     sdk/publish/central.sh <folder> <what it is called there>
#   sdk/publish/central.sh <folder> --only-signed <zip>   signs with the key and leaves what would be sent, for a dry run
set -euo pipefail
folder=$(cd "$1" && pwd); api=https://central.sonatype.com/api/v1/publisher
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
if curl -fsS -o /dev/null "https://repo1.maven.org/maven2/$first" 2> /dev/null; then echo "it is there: $first"; exit 0; fi
pass=$(printf %s "$MAVEN_CENTRAL_TOKEN" | base64 | tr -d '\n')
# (The address and the token are read from here: who looks at the list of processes sees neither.)
ask() { curl -fsS --retry 3 --config - "$@" <<< "header = \"Authorization: Bearer $pass\""; }
id=$(ask --form "bundle=@$work/bundle.zip" "$api/upload?publishingType=AUTOMATIC&name=$(jq -rn --arg it "$2" '$it | @uri')")
echo "Maven Central has it, as $id"
for _ in $(seq 120); do
  said=$(ask --request POST "$api/status?id=$id"); state=$(jq -r .deploymentState <<< "$said")
  case "$state" in
    PUBLISHED | PUBLISHING) echo "$state"; exit 0 ;;
    FAILED) jq .errors <<< "$said" >&2; exit 1 ;;
  esac
  sleep 15
done
echo "Maven Central has not said yet what became of it: https://central.sonatype.com/publishing/deployments" >&2; exit 1
