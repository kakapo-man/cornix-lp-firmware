#!/usr/bin/env bash
# Build the left, right and settings-reset UF2 files into dist/.
# Needs a west workspace set up from config/west.yml; see README.md.
set -euo pipefail
repo=$(cd "$(dirname "$0")" && pwd)
base=${CORNIX_ZMK_HOME:-$HOME/.cache/cornix-zmk}
export ZEPHYR_TOOLCHAIN_VARIANT=zephyr ZEPHYR_SDK_INSTALL_DIR=$base/zephyr-sdk-0.17.0
export Zephyr_DIR=$base/ws/zephyr/share/zephyr-package/cmake
export PATH=$base/venv/bin:$PATH
cd "$base/ws"
mkdir -p "$repo/dist"

build() { # name board shield snippet
  local args=(-DZMK_CONFIG="$repo/config" -DZMK_EXTRA_MODULES="$repo" -DSHIELD="$3")
  west build -p -s zmk/app -d "$base/build/$1" -b "$2" ${4:+-S "$4"} -- "${args[@]}"
  cp "$base/build/$1/zephyr/zmk.uf2" "$repo/dist/$1.uf2"
}
build zmk-left  cornix_left//zmk  cornix_indicator studio-rpc-usb-uart
build zmk-right cornix_right//zmk cornix_indicator ""
build zmk-reset cornix_right//zmk settings_reset   ""
sha256sum "$repo"/dist/*.uf2
