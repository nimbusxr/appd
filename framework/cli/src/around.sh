#!/bin/sh
# The compiler, for the crates of one workspace: what `appd build` tells cargo to run in its place (`around` in framework/cli/src/make.rs).
# Two things that cargo and the linker would put into a module have to do with the folder it is built in: the hash of a crate, and
# the name of the file. Here they are the crate's name, its version, and where it is in its workspace.
root=ROOT
last= wasm= module=
for it do
  shift
  case "$last $it" in
    "-C metadata="*) it="metadata=$CARGO_PKG_NAME-$CARGO_PKG_VERSION-${CARGO_MANIFEST_DIR#"$root"}" ;;
    "--target wasm32-"*) wasm=yes ;;
    "--crate-type cdylib") module=yes ;;
  esac
  last=$it
  set -- "$@" "$it"
done
[ "$wasm$module" != yesyes ] || set -- "$@" -C "link-arg=--soname=$CARGO_CRATE_NAME.wasm"
exec THEIRS "$@"
