#!/bin/sh
# Tests and static build in the pinned Rust image, which must be there already (no network), then a rootless Podman image and the pu command.
# The only shell left: something has to call the compiler. First time: engine/build.sh, later: ./pu build
set -eu
dir=$(cd "$(dirname "$0")" && pwd)
rust=rust@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d
target=x86_64-unknown-linux-gnu
mkdir -p "$dir/build"
podman run --rm --name pu-engine-build --network none --userns=keep-id --user 1000:1000 --memory 4g --cpus 4 \
  -v "$dir":/app -e CARGO_HOME=/tmp/cargo -w /app "$rust" \
  sh -c "export RUSTFLAGS='-C target-feature=+crt-static'
         cargo test --release --locked --offline --target $target &&
         cargo build --release --locked --offline --target $target &&
         cp target/$target/release/engine target/$target/release/pu build/"
podman build -q --network none -t pu-engine:dev "$dir"
mv "$dir/build/pu" "$dir/../pu"
ls -l "$dir/build/engine" "$dir/../pu"
