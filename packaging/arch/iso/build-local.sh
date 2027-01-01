#!/usr/bin/env bash
# Containerized VapourOS live ISO build. vapour media build-local mounts the
# repository at /src (read-only) and the output directory at /out.
set -euo pipefail

pacman --config /src/packaging/arch/ci/pacman.conf -Syyuu --noconfirm --needed --quiet --noprogressbar \
  git clang lld curl tar unzip archiso wayland wlroots0.20 libxcb libxkbcommon dbus fontconfig freetype2 harfbuzz

BLOOD_VER=$(sed -n 's/^toolchain = "\(.*\)"/\1/p' /src/Blood.toml)
BLOOD_SHA=$(sed -n 's/^sha256_linux_x86_64 = "\(.*\)"/\1/p' /src/Blood.toml)
curl -fsSL -o /tmp/blood.tar.gz "https://github.com/anomalyco/blood/releases/download/v${BLOOD_VER}/blood-${BLOOD_VER}-linux-x86_64.tar.gz"
echo "${BLOOD_SHA}  /tmp/blood.tar.gz" | sha256sum -c -
mkdir -p /tmp/blood
tar -xzf /tmp/blood.tar.gz -C /tmp/blood

curl -fsSL -o /tmp/wgpu.zip https://github.com/gfx-rs/wgpu-native/releases/download/v29.0.1.1/wgpu-linux-x86_64-release.zip
echo '95a4d90c071005a98d03eab348beaa6b07e16eb00d1dcdb9f8348f75eb97ec5a  /tmp/wgpu.zip' | sha256sum -c -
unzip -oq /tmp/wgpu.zip -d /tmp/wgpu
mkdir -p /usr/include/webgpu
cp -a /tmp/wgpu/include/webgpu/* /usr/include/webgpu/
cp -a /tmp/wgpu/lib/libwgpu_native.so* /usr/lib/
ldconfig

cp -a /src /build
cd /build
export PATH="/tmp/blood:$PATH" BLOOD_TOOLCHAIN=local BLOOD_CPU=generic
export CPATH="/usr/include/freetype2:/usr/include/harfbuzz:/usr/include/dbus-1.0:/usr/lib/dbus-1.0/include"
blood pkg fetch
export BLOOD_OFFLINE=1
blood run vapour_index.main

mkdir -p \
  packaging/arch/iso/airootfs/usr/bin \
  packaging/arch/iso/airootfs/usr/lib \
  packaging/arch/iso/airootfs/etc/vapour \
  packaging/arch/iso/airootfs/usr/share/polkit-1/actions \
  packaging/arch/iso/airootfs/usr/share/wayland-sessions \
  packaging/arch/iso/airootfs/usr/share/vapour \
  packaging/arch/iso/airootfs/usr/share/vapour/plates \
  packaging/arch/iso/airootfs/usr/share/vapour/cinematics
cp -a packages/vapour-render/plates/. packaging/arch/iso/airootfs/usr/share/vapour/plates/
cp -a packages/vapour-render/cinematics/. packaging/arch/iso/airootfs/usr/share/vapour/cinematics/
cp packages/vapour-render/logo-bar-512.png packaging/arch/iso/airootfs/usr/share/vapour/logo-bar-512.png

blood build vapour_cli.main --release -o packaging/arch/iso/airootfs/usr/bin/vapour
blood build vapourised.main --release -o packaging/arch/iso/airootfs/usr/bin/vapourised
blood build vapour_usb_helper.main --release -o packaging/arch/iso/airootfs/usr/bin/vapour-usb-helper
blood build vapour_sign_helper.main --release -o packaging/arch/iso/airootfs/usr/bin/vapour-sign-helper
blood build vapour_net_host.main --release -o packaging/arch/iso/airootfs/usr/bin/vapour-net
blood build vapour_display_host.main --release -o packaging/arch/iso/airootfs/usr/bin/vapour-display
blood build vapour_session_host.main --release -o packaging/arch/iso/airootfs/usr/bin/vapour-session
blood build vapour_notifyd.main --release -o packaging/arch/iso/airootfs/usr/bin/vapour-notify
blood build vapour_radio_host.main --release -o packaging/arch/iso/airootfs/usr/bin/vapour-radio
blood build vapour_install_host.main --release -o packaging/arch/iso/airootfs/usr/bin/vapour-install
blood build vapour_boot_host.main --release -o packaging/arch/iso/airootfs/usr/bin/vapouros-boot
blood build vapour_wc.main --release --export-rt -o packaging/arch/iso/airootfs/usr/bin/vapourwc
blood build vapour_desk.main --release -o packaging/arch/iso/airootfs/usr/bin/vapour-desk

cp -a /tmp/wgpu/lib/libwgpu_native.so* packaging/arch/iso/airootfs/usr/lib/
cp packaging/arch/vapour.preset packaging/arch/iso/airootfs/etc/vapour/vapour.preset
cp packaging/arch/eac-cmdline packaging/arch/iso/airootfs/etc/vapour/eac-cmdline
test -f packaging/arch/iso/airootfs/etc/vapour/vapouros-boot.conf
cp packaging/arch/polkit/org.vapouros.usb.policy packaging/arch/iso/airootfs/usr/share/polkit-1/actions/org.vapouros.usb.policy
cp packaging/arch/polkit/org.vapouros.sign.policy packaging/arch/iso/airootfs/usr/share/polkit-1/actions/org.vapouros.sign.policy
printf '%s\n' \
  '[Desktop Entry]' \
  'Name=VapourOS' \
  'Comment=VapourOS Wayland Compositor & Session' \
  'Exec=/usr/bin/vapourwc -- /usr/bin/vapour-desk' \
  'Type=Application' \
  'DesktopNames=VapourOS' \
  > packaging/arch/iso/airootfs/usr/share/wayland-sessions/vapouros.desktop
cp /src/packaging/arch/ci/pacman.conf packaging/arch/iso/pacman.conf
mkarchiso -v -w /tmp/archiso-work -o /out packaging/arch/iso
