#!/bin/sh
# Builds web/index.html: the whole game in one page that opens anywhere.
# The web target comes with rust-toolchain.toml. On Windows, use Git Bash.
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked -p game --target wasm32-unknown-unknown
loader=$(find "${CARGO_HOME:-$HOME/.cargo}/registry/src" -path '*macroquad-0.4*/js/mq_js_bundle.js' | sort | tail -n 1)
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
base64 < target/wasm32-unknown-unknown/release/before-now-2.wasm > "$work/wasm"
sed -e "/@@LOADER@@/{r $loader" -e 'd;}' -e "/@@WASM@@/{r $work/wasm" -e 'd;}' web/shell.html > web/index.html
echo "wrote web/index.html"
