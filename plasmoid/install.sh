#!/usr/bin/env bash
set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
project_dir=$(cd -- "$script_dir/.." && pwd)
cli_manifest="$project_dir/Cargo.toml"
cli_binary="$project_dir/target/release/vxe-r1-battery"
install_binary="${HOME}/.local/bin/vxe-r1-battery"
package_dir="$script_dir/package"

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required to build vxe-r1-battery" >&2
    exit 1
fi

if ! command -v kpackagetool6 >/dev/null 2>&1; then
    echo "error: kpackagetool6 is required (install the Plasma 6 development/tools package)" >&2
    exit 1
fi

CCACHE_DISABLE=1 cargo build --release --manifest-path "$cli_manifest"
install -Dm755 "$cli_binary" "$install_binary"

if kpackagetool6 --type Plasma/Applet --upgrade "$package_dir"; then
    echo "Updated the VXE R1 Battery plasmoid."
else
    kpackagetool6 --type Plasma/Applet --install "$package_dir"
    echo "Installed the VXE R1 Battery plasmoid."
fi

echo "Installed battery reader at $install_binary"
echo "Enable 'VXE R1 Battery' in System Tray Settings -> Entries."
