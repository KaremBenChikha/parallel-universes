#!/bin/sh
# Run the engine locked down: no network, read-only, no capabilities. Extra Podman flags in PU_FLAGS.
dir=$(cd "$(dirname "$0")/.." && pwd)
exec nice -n 19 podman run --rm --network none --read-only --cap-drop ALL --security-opt no-new-privileges \
  --cpus "${PU_CPUS:-4}" --memory "${PU_MEM:-2g}" --memory-swap "${PU_MEM:-2g}" --pids-limit 64 ${PU_FLAGS:-} \
  -v "$dir/universes":/universes:ro -v "$dir/minds":/minds:ro ${PU_IMAGE:-pu-engine:dev} "$@"
