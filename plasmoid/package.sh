#!/usr/bin/env bash
set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
output="$script_dir/vxe-r1-battery.plasmoid"

cd "$script_dir/package"
zip -qr "$output" .
echo "Created $output"
