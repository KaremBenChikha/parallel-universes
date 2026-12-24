#!/bin/sh
# Tests and static build in the pinned Rust image already on Citadel (no network), then a rootless Podman image.
set -eu
dir=$(cd "$(dirname "$0")" && pwd)
rust=rust@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d
target=x86_64-unknown-linux-gnu
mkdir -p "$dir/build"
docker run --rm --name pu-engine-build --network none --user 1000:1000 --memory 4g --cpus 4 \
  -v "$dir":/app -e CARGO_HOME=/tmp/cargo -w /app "$rust" \
  sh -c "export RUSTFLAGS='-C target-feature=+crt-static'
         cargo test --release --locked --offline --target $target &&
         cargo build --release --locked --offline --target $target &&
         cp target/$target/release/engine build/engine"
podman build -q --network none -t pu-engine:dev "$dir"
ls -l "$dir/build/engine"
