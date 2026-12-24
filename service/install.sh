#!/bin/sh
# Dashboard as karem's own user service (no sudo). Undo: service/install.sh remove
set -eu
dir=$(cd "$(dirname "$0")" && pwd); u=$HOME/.config/systemd/user
if [ "${1:-}" = remove ]; then systemctl --user disable --now pu-web.socket pu-web.service || true; rm -f "$u/pu-web.socket" "$u/pu-web.service"; systemctl --user daemon-reload; exit; fi
podman image exists finrs-finance-rs:dev || podman load -q -i "$HOME/Documents/Research/minibox/finance-rs/dist/finance-rs-image.tar"
cp "$dir/pu-web.socket" "$dir/pu-web.service" "$u/"
systemctl --user daemon-reload
systemctl --user enable --now pu-web.socket
