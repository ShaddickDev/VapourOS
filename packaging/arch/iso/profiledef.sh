#!/usr/bin/env bash
# VapourOS slim live image. Arch builds it. Installed first boot provisions online.
iso_name="vapouros"
iso_label="VAPOUROS"
iso_publisher="VapourOS <https://github.com/ShaddickDev/VapourOS>"
iso_application="VapourOS"
iso_version="0.1.2"
install_dir="arch"
buildmodes=('iso')
bootmodes=('bios.syslinux' 'uefi.systemd-boot')
arch="x86_64"
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'zstd' '-Xcompression-level' '19' '-b' '1M')
file_permissions=(
  ["/usr/bin/vapour"]="0:0:755"
  ["/usr/bin/vapourised"]="0:0:755"
  ["/usr/bin/vapourwc"]="0:0:755"
  ["/usr/bin/vapour-desk"]="0:0:755"
  ["/usr/bin/vapour-usb-helper"]="0:0:755"
  ["/usr/bin/vapour-sign-helper"]="0:0:755"
  ["/usr/bin/vapour-net"]="0:0:755"
  ["/usr/bin/vapour-display"]="0:0:755"
  ["/usr/bin/vapour-session"]="0:0:755"
  ["/usr/bin/vapour-notify"]="0:0:755"
  ["/usr/bin/vapour-radio"]="0:0:755"
  ["/usr/bin/vapour-install"]="0:0:755"
  ["/usr/bin/vapouros-boot"]="0:0:755"
  ["/usr/lib/libwgpu_native.so"]="0:0:755"
  ["/etc/vapour/eac-cmdline"]="0:0:644"
  ["/etc/vapour/vapouros-boot.conf"]="0:0:644"
  ["/etc/sudoers.d/vapour-live"]="0:0:440"
  ["/root/.bash_profile"]="0:0:644"
  ["/etc/skel/.bash_profile"]="0:0:644"
)
