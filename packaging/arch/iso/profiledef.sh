#!/usr/bin/env bash
# VapourOS live image. Arch builds it. This tree does not run mkarchiso.
iso_name="vapouros"
iso_label="VAPOUROS"
iso_publisher="VapourOS <https://tangled.org/shaddickdev.tngl.sh/VapourOS>"
iso_application="VapourOS"
iso_version="0.1.0"
install_dir="arch"
buildmodes=('iso')
bootmodes=('uefi.systemd-boot')
arch="x86_64"
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'xz' '-Xbcj' 'x86' '-b' '1M' '-Xdict-size' '1M')
file_permissions=()
