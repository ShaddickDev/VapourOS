#!/usr/bin/env bash
# VapourOS Vapour-Boot <-> Plymouth <-> Desktop Cinematic Sync Helper
#
# Syncs the active theme plate across:
#   1. ESP bootloader plate:   /boot/vapour/plates/<slug>.jpg
#   2. Plymouth cinematic art: /usr/share/plymouth/themes/vapour-cinematic/wallpaper.jpg
#   3. vprboot configuration:  /boot/vprboot.conf (and /boot/limine.conf if present)
#
# Seamless Handoff Guidance:
#   Configure the display manager / compositor handoff (greetd / vapourwc / vapour-walld)
#   to release Plymouth with:
#       plymouth quit --retain-splash
#   so the final, unobstructed wallpaper frame (progress == 1.0, veil == 0.0, emblem == 0.0)
#   remains on screen with zero black frame and zero animation loop until the desktop paints.

set -euo pipefail

THEME_SLUG="${1:-}"
if [[ -z "${THEME_SLUG}" ]]; then
    if [[ -n "${XDG_CONFIG_HOME:-}" && -f "${XDG_CONFIG_HOME}/vapour/theme" ]]; then
        THEME_SLUG="$(tr -d '[:space:]' < "${XDG_CONFIG_HOME}/vapour/theme")"
    elif [[ -f "${HOME:-/root}/.config/vapour/theme" ]]; then
        THEME_SLUG="$(tr -d '[:space:]' < "${HOME:-/root}/.config/vapour/theme")"
    else
        THEME_SLUG="stardust"
    fi
fi

# Resolve source desktop plate (canonical /usr/share/vapouros/plates, fallback /usr/share/vapour/plates)
SRC_PLATE=""
for candidate in \
    "/usr/share/vapouros/plates/${THEME_SLUG}.jpg" \
    "/usr/share/vapour/plates/${THEME_SLUG}.jpg"; do
    if [[ -f "${candidate}" ]]; then
        SRC_PLATE="${candidate}"
        break
    fi
done

if [[ -z "${SRC_PLATE}" ]]; then
    echo "vapour-boot-sync: plate not found for theme '${THEME_SLUG}'" >&2
    exit 1
fi

ESP_PLATES_DIR="${VPRBOOT_ESP_PLATES_DIR:-/boot/vapour/plates}"
PLYMOUTH_THEME_DIR="${VPRBOOT_PLYMOUTH_DIR:-/usr/share/plymouth/themes/vapour-cinematic}"
VPRBOOT_CONF="${VPRBOOT_CONF:-/boot/vprboot.conf}"
LIMINE_CONF="${LIMINE_CONF:-/boot/limine.conf}"
GENERATED_BUNDLE_DIR="${VPRBOOT_BUNDLE_DIR:-}"

install -d -m 0755 "${ESP_PLATES_DIR}" "${PLYMOUTH_THEME_DIR}"

# 1. Sync exact plate to ESP and Plymouth cinematic theme
install -m 0644 "${SRC_PLATE}" "${ESP_PLATES_DIR}/${THEME_SLUG}.jpg"
install -m 0644 "${SRC_PLATE}" "${PLYMOUTH_THEME_DIR}/wallpaper.jpg"

# 2. Optionally install freshly generated bundle files (vprboot.conf, .plymouth, .script)
if [[ -n "${GENERATED_BUNDLE_DIR}" && -d "${GENERATED_BUNDLE_DIR}" ]]; then
    if [[ -f "${GENERATED_BUNDLE_DIR}/vapour-cinematic.plymouth" ]]; then
        install -m 0644 "${GENERATED_BUNDLE_DIR}/vapour-cinematic.plymouth" \
            "${PLYMOUTH_THEME_DIR}/vapour-cinematic.plymouth"
    fi
    if [[ -f "${GENERATED_BUNDLE_DIR}/vapour-cinematic.script" ]]; then
        install -m 0644 "${GENERATED_BUNDLE_DIR}/vapour-cinematic.script" \
            "${PLYMOUTH_THEME_DIR}/vapour-cinematic.script"
    fi
    if [[ -f "${GENERATED_BUNDLE_DIR}/vprboot.conf" ]]; then
        install -m 0644 "${GENERATED_BUNDLE_DIR}/vprboot.conf" "${VPRBOOT_CONF}"
    fi
fi

# 3. Update wallpaper path in vprboot.conf (and limine.conf if present)
update_conf_wallpaper() {
    local conf_file="$1"
    if [[ -f "${conf_file}" ]]; then
        if grep -q '^wallpaper:' "${conf_file}"; then
            sed -i "s|^wallpaper:.*|wallpaper: boot():/vapour/plates/${THEME_SLUG}.jpg|" "${conf_file}"
        else
            printf '\nwallpaper: boot():/vapour/plates/%s.jpg\n' "${THEME_SLUG}" >> "${conf_file}"
        fi
    fi
}

update_conf_wallpaper "${VPRBOOT_CONF}"
update_conf_wallpaper "${LIMINE_CONF}"

# 4. Activate Plymouth theme if plymouth-set-default-theme is installed
if command -v plymouth-set-default-theme >/dev/null 2>&1; then
    plymouth-set-default-theme vapour-cinematic || true
fi

echo "vapour-boot-sync: synced '${THEME_SLUG}' plate to ${ESP_PLATES_DIR}/${THEME_SLUG}.jpg and ${PLYMOUTH_THEME_DIR}/wallpaper.jpg"
echo "vapour-boot-sync: ensure display manager / compositor exits splash via: plymouth quit --retain-splash"
