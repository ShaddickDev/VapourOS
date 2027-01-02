#!/usr/bin/env bash
# VapourOS native boot theme sync (Plymouth-independent).
# Syncs real theme background plates between:
#   1. ISO / installed plates:   /usr/share/vapour/plates/<slug>.jpg
#   2. ESP bootloader plate:     /boot/vapour/plates/<slug>.jpg
#   3. Native vpr-splash theme:  /usr/share/vapour/boot/themes/<slug>/background.jpg
#   4. Boot config:              /boot/vprboot.conf (or /boot/limine.conf)
set -euo pipefail

THEME_SLUG="${1:-stardust}"
PLATES_SRC="${VPR_PLATES_DIR:-/usr/share/vapour/plates}"
BOOT_DIR="${VPR_BOOT_DIR:-/boot}"
SPLASH_DIR="${VPR_SPLASH_THEMES_DIR:-/usr/share/vapour/boot/themes}/${THEME_SLUG}"

PLATE_FILE="${PLATES_SRC}/${THEME_SLUG}.jpg"
if [[ ! -s "${PLATE_FILE}" ]]; then
    echo "vpr-boot-sync: missing or empty theme plate: ${PLATE_FILE}" >&2
    exit 1
fi

install -Dm644 "${PLATE_FILE}" "${BOOT_DIR}/vapour/plates/${THEME_SLUG}.jpg"
install -Dm644 "${PLATE_FILE}" "${SPLASH_DIR}/background.jpg"

cat > "${SPLASH_DIR}/vpr-splash.toml" <<EOF
# VapourOS Native Boot Splash Manifest (Plymouth-independent)
[splash]
engine = "vpr-splash"
theme = "${THEME_SLUG}"
background = "/usr/share/vapour/plates/${THEME_SLUG}.jpg"
esp_plate = "boot():/vapour/plates/${THEME_SLUG}.jpg"
emblem = "/usr/share/vapour/vpr-phoenix.png"
plymouth_independent = true

[transition]
curve = "cubic_ease_out"
initial_veil_permille = 550
final_veil_permille = 0
emblem_fade_start_permille = 720
emblem_final_permille = 0
retain_frame = true
loop_animation = false

[handoff]
boot_menu = "vpr-boot"
lock = "vpr-lock"
compositor = "vpr-wc"
wallpaper = "vpr-wall"
EOF

for conf_file in "${BOOT_DIR}/vprboot.conf" "${BOOT_DIR}/limine.conf"; do
    if [[ -f "${conf_file}" ]]; then
        if grep -q '^wallpaper:' "${conf_file}"; then
            sed -i "s|^wallpaper:.*|wallpaper: boot():/vapour/plates/${THEME_SLUG}.jpg|" "${conf_file}"
        else
            printf '\nwallpaper: boot():/vapour/plates/%s.jpg\n' "${THEME_SLUG}" >> "${conf_file}"
        fi
    fi
done

echo "vpr-boot-sync: synced '${THEME_SLUG}' (Plymouth-independent) from ${PLATE_FILE}"
