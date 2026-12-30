#!/bin/sh
# Whether what is about to be released is all that somebody needs: installs it as they do, on a PATH that has only what the system came with, runs a
# host, applies an application, asks it something, builds a web app and opens it.
#
#   sh framework/cli/tried.sh <folder>            the release that release.mjs left in a folder
#   sh framework/cli/tried.sh <folder> <image>    the same, and the host is this image: on a server that is set up as the website's guide says, with a
#                                                 store and a bucket (needs Docker)
#   sh framework/cli/tried.sh <version>           the one that is on GitHub under this number
set -eu
guide=$(cd "$(dirname "$0")/../.." && pwd)/docs/src/content/docs/guides/servers.md; image=${2:-}
home=$(mktemp -d); host=; server=
# All of it goes. Where something went wrong, the host says first what it knows.
gone() {
  wrong=$?
  if [ -n "$host" ]; then [ $wrong = 0 ] || cat "$home/library/host.log" >&2; kill "$host" 2> /dev/null || true; fi
  if [ -n "$server" ]; then [ $wrong = 0 ] || { "$docker" compose ps --all; "$docker" compose logs --no-color; } >&2; "$docker" compose down --volumes --timeout 1 > /dev/null 2>&1 || true; fi
  rm -rf "$home"
}
trap gone EXIT
trap 'exit 1' HUP INT TERM
cd "$home"
if [ -d "$OLDPWD/$1" ] || [ -d "$1" ]; then
  release=$(cd "$OLDPWD" && cd "$1" && pwd); version=$(sed -n 's/^.*  appd_\(.*\)_[a-z]*_[a-z0-9]*\.tar\.gz$/\1/p' "$release/checksums.txt" | head -n 1)
  mkdir -p shelf/latest shelf/download && ln -s "$release" shelf/latest/download && ln -s "$release" "shelf/download/v$version"
  export APPD_RELEASES="file://$home/shelf"
  script="$release/install.sh"
else
  export APPD_VERSION="$1"
  script="$home/install.sh"; curl -fsSL -o "$script" "https://github.com/nimbusxr/appd/releases/download/v$1/install.sh"
fi
if [ -n "$image" ]; then docker=$(command -v docker) || { echo "tried: an image needs Docker" >&2; exit 1; }; export DOCKER_CONFIG="${DOCKER_CONFIG:-$HOME/.docker}"; fi
export HOME="$home" PATH=/usr/bin:/bin:/usr/sbin:/sbin APPD_PREFIX="$home/there" APPD_URL="${APPD_URL:-http://127.0.0.1:8787}"
for one in node npm cargo rustc mise; do if command -v "$one"; then echo "tried: $one is on this PATH, so this would show nothing" >&2; exit 1; fi; done
sh "$script"
export PATH="$home/there/bin:$PATH"
appd --version

mkdir -p library/web && cd library
printf 'application: library\ncomponents:\n  desk: { artifact: shell@1.0.0, web: pages@1.0.0, config: { title: Library } }\n' > library.yaml
echo '{ "name": "pages", "version": "1.0.0", "offline": true, "build": "esbuild app.ts index.html --bundle --minify --loader:.html=copy --outdir=dist --log-level=warning" }' > web/web.json
echo '<!doctype html><title>Library</title><script type="module" src="app.js"></script>' > web/index.html
printf 'import { start } from "@nimbusxr/appd-react";\nimport "@nimbusxr/appd-react/style.css";\n\nstart();\n' > web/app.ts
appd build web
if [ -n "$image" ]; then
  # What the guide has its reader write, but at ports that nobody has, and a server that does not start is not started again.
  mkdir servers && cd servers
  awk '/^```yaml title="library\/servers\/compose.yaml"$/ { on = 1; next } /^```$/ { on = 0 } on' "$guide" > compose.yaml
  [ -s compose.yaml ] || { echo "tried: there is no compose.yaml in $guide" >&2; exit 1; }
  printf 'services:\n  appd-1: { restart: "no", ports: !override ["127.0.0.1::8787", "127.0.0.1::8786"] }\n' > here.yaml
  appd keygen operator.json > /dev/null
  export COMPOSE_FILE="$PWD/compose.yaml:$PWD/here.yaml" COMPOSE_PROJECT_NAME="appd-tried-$$" IMAGE="$image" APPD_KEY="$PWD/operator.json"
  export OPERATORS="me=$(sed -n 's/.*"key": *"\([^"]*\)".*/\1/p' operator.json)" STORE_SECRET="$$-$(date +%s)" SERVERS_KEY="$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')"
  server=1
  "$docker" compose up --wait --wait-timeout 90 --quiet-pull || { echo "tried: $image did not start" >&2; exit 1; }
  APPD_URL="http://$("$docker" compose port appd-1 8787)" APPD_ADMIN_URL="http://$("$docker" compose port appd-1 8786)"; export APPD_URL APPD_ADMIN_URL
  cd ..
  appd publish shell web
else
  appd serve --threads 1 web > host.log 2>&1 & host=$!
  n=0; until grep -q "host ready" host.log; do n=$((n + 1)); if [ $n -gt 60 ] || ! kill -0 "$host" 2> /dev/null; then exit 1; fi; sleep 1; done
fi
appd apply library.yaml
# (No component has put a screen on this desk. It says so, and what it is.)
curl -sS "$APPD_URL/library/main/desk" | grep -q '"brand":"desk"' || { echo "tried: the application did not answer as it should" >&2; exit 1; }
# The web app draws it, in a browser if this machine has one: nothing else shows that what this release builds a web app out of runs where it is to.
browser=; for one in "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" /usr/bin/google-chrome; do [ ! -x "$one" ] || browser=$one; done
if [ -n "$browser" ]; then
  # (A Mac's keychain is in the home folder, and this one has none: Chrome would wait for somebody to make one.)
  "$browser" --headless --disable-gpu --no-first-run --use-mock-keychain --user-data-dir="$home/browser" --enable-logging=stderr --virtual-time-budget=10000 --dump-dom "$APPD_URL/library/main/desk" > page.html 2> browser.log & opened=$!
  n=0; while kill -0 "$opened" 2> /dev/null; do n=$((n + 1)); if [ $n -gt 60 ]; then kill "$opened"; fi; sleep 1; done
  grep -q 'id="brand">desk<' page.html || { echo "tried: the web app shows nothing" >&2; grep CONSOLE browser.log >&2; exit 1; }
  seen=", and its web app was looked at"
else
  seen=". No browser is here to look at its web app"
fi
echo "tried: appd works ${image:+on $image, }with nothing beside it$seen"
