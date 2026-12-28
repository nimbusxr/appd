#!/bin/sh
# Installs appd, or brings it up to date:
#
#   curl -fsSL https://github.com/nimbusxr/appd/releases/latest/download/install.sh | sh
#
# Everything comes from appd's releases on GitHub, and this file does too. It asks for nothing else.
#
#   APPD_VERSION   which one, such as 0.1.0. Left out: the latest
#   APPD_PREFIX    where to: the program goes to lib/appd there, and bin/appd leads to it. Left out: /usr/local
#                  where you may write to it, and ~/.local otherwise
#   APPD_RELEASES  where the releases are, if not at https://github.com/nimbusxr/appd/releases: a mirror of your
#                  own that has the same files at the same places below it
set -eu

say() { printf 'appd-install: %s\n' "$*" >&2; }
die() { say "$*"; exit 1; }
has() { command -v "$1" > /dev/null 2>&1; }

GITHUB=https://github.com/nimbusxr/appd/releases
releases=${APPD_RELEASES:-$GITHUB}
releases=${releases%/}

case "$(uname -s)" in
  Darwin) os=darwin ;;
  Linux) os=linux ;;
  MINGW* | MSYS* | CYGWIN*) die "appd is not there for Windows yet. Nobody has tried it in the Windows Subsystem for Linux, which has what it needs" ;;
  *) die "appd is not there for $(uname -s): it is for macOS and Linux" ;;
esac
case "$(uname -m)" in
  arm64 | aarch64) arch=arm64 ;;
  x86_64 | amd64) arch=amd64 ;;
  *) die "appd is not there for $(uname -m): it is for arm64 and x86_64" ;;
esac
# What runs under Rosetta says that it is another processor.
if [ "$os" = darwin ] && [ "$(sysctl -n hw.optional.arm64 2> /dev/null || true)" = 1 ]; then arch=arm64; fi
# workerd is made for the C library that most have.
if [ "$os" = linux ] && ! getconf GNU_LIBC_VERSION > /dev/null 2>&1; then die "appd needs a Linux with glibc, such as Debian, Ubuntu or Fedora, and this one has another C library"; fi

if has curl; then
  fetch() { curl -fsSL --retry 3 -o "$2" "$1"; }
elif has wget; then
  fetch() { wget -q -O "$2" "$1"; }
else
  die "curl or wget is needed"
fi
if has sha256sum; then
  sum() { sha256sum "$1" | cut -d ' ' -f 1; }
elif has shasum; then
  sum() { shasum -a 256 "$1" | cut -d ' ' -f 1; }
else
  die "sha256sum or shasum is needed: what is downloaded is checked with it"
fi

version=${APPD_VERSION:-}
version=${version#v}
if [ -n "$version" ]; then from=$releases/download/v$version; else from=$releases/latest/download; fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM

fetch "$from/checksums.txt" "$tmp/checksums.txt" || die "$from/checksums.txt cannot be reached"
# The latest says there which one it is.
file=$(cut -c 67- "$tmp/checksums.txt" | grep "^appd_.*_${os}_${arch}\.tar\.gz\$" | head -n 1) || true
[ -n "$file" ] || die "that release has nothing for $os on $arch"
version=${file#appd_}
version=${version%"_${os}_${arch}.tar.gz"}

say "fetching appd $version for $os on $arch"
# (By its own version: another may be released in between.)
fetch "$releases/download/v$version/$file" "$tmp/$file" || die "$releases/download/v$version/$file cannot be reached"
[ "$(sum "$tmp/$file")" = "$(grep " $file\$" "$tmp/checksums.txt" | cut -d ' ' -f 1)" ] || die "$file is not what checksums.txt says it is: nothing was installed"
# Whoever has GitHub's own command, and is signed in, hears as well whether it was built by appd's workflow. (That asks api.github.com.)
if [ "$releases" = "$GITHUB" ] && has gh; then
  if gh attestation verify "$tmp/$file" --repo nimbusxr/appd > /dev/null 2>&1; then say "it was built by appd's own workflow (gh attestation verify)"; else say "gh could not say where it was built. Its checksum is right, and this goes on"; fi
fi

prefix=${APPD_PREFIX:-}
if [ -z "$prefix" ]; then
  prefix=$HOME/.local
  if [ -w /usr/local/bin ] && [ -w /usr/local/lib ]; then prefix=/usr/local; fi
fi
mkdir -p "$prefix/bin" "$prefix/lib"
if { [ -e "$prefix/bin/appd" ] || [ -L "$prefix/bin/appd" ]; } && [ "$(readlink "$prefix/bin/appd" || true)" != ../lib/appd/appd ]; then die "$prefix/bin/appd is there already, and this did not put it there. (Homebrew did? brew upgrade appd)"; fi
if [ -e "$prefix/lib/appd" ] && [ ! -x "$prefix/lib/appd/appd" ]; then die "$prefix/lib/appd is there already, and this did not put it there"; fi

# All of it is there before any of it is used, and what was there goes afterwards.
rm -rf "$prefix/lib/appd.new" "$prefix/lib/appd.old"
mkdir "$prefix/lib/appd.new"
tar -xzf "$tmp/$file" -C "$prefix/lib/appd.new"
"$prefix/lib/appd.new/appd" --version > /dev/null || { rm -rf "$prefix/lib/appd.new"; die "it does not run on this machine: nothing was installed"; }
if [ -e "$prefix/lib/appd" ]; then mv "$prefix/lib/appd" "$prefix/lib/appd.old"; fi
mv "$prefix/lib/appd.new" "$prefix/lib/appd"
ln -sf ../lib/appd/appd "$prefix/bin/appd"
rm -rf "$prefix/lib/appd.old"

say "$("$prefix/bin/appd" --version) is at $prefix/bin/appd"
case ":$PATH:" in
  *":$prefix/bin:"*) ;;
  *) say "this terminal does not look there yet: export PATH=\"$prefix/bin:\$PATH\"" ;;
esac
