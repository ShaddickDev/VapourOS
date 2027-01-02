#!/usr/bin/env bash
# VapourOS LUKS boot credential & keyring unlocker (no greetd).
# Unwraps a LUKS boot credential or kernel keyring token, unlocks the default
# login/gnome-keyring and any VapourOS keyrings under ~/.local/share/vpr-keyrings/,
# and writes /run/user/$UID/vpr-luks-ready with mode 0600.
set -euo pipefail

UID_NUM="${UID:-$(id -u)}"
RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/${UID_NUM}}"
READY_FILE="${RUNTIME_DIR}/vpr-luks-ready"
EXTRA_KEYRINGS_DIR="${XDG_DATA_HOME:-${HOME}/.local/share}/vpr-keyrings"
CRED_NAME="vpr-luks-keyring-token"

read_token() {
    local token=""

    # 1. Prefer systemd boot credential when present and readable.
    if [[ -n "${CREDENTIALS_DIRECTORY:-}" && -r "${CREDENTIALS_DIRECTORY}/${CRED_NAME}" ]]; then
        token="$(<"${CREDENTIALS_DIRECTORY}/${CRED_NAME}")"
    elif [[ -r "/run/credentials/systemd-cryptsetup@${CRED_NAME}" ]]; then
        token="$(<"/run/credentials/systemd-cryptsetup@${CRED_NAME}")"
    elif command -v systemd-creds >/dev/null 2>&1 && [[ -r "/etc/credstore.encrypted/${CRED_NAME}.cred" ]]; then
        token="$(systemd-creds decrypt "/etc/credstore.encrypted/${CRED_NAME}.cred" - 2>/dev/null || true)"
    fi

    # 2. Fallback to Linux kernel user keyring (set by LUKS/initramfs or PAM).
    if [[ -z "${token}" ]] && command -v keyctl >/dev/null 2>&1; then
        local key_id=""
        key_id="$(keyctl search @u user vpr-luks-token 2>/dev/null || true)"
        if [[ -n "${key_id}" ]]; then
            token="$(keyctl pipe "${key_id}" 2>/dev/null || true)"
        fi
    fi

    printf '%s' "${token}"
}

unlock_gnome_keyring() {
    local secret="$1"
    if [[ -z "${secret}" ]] || ! command -v gnome-keyring-daemon >/dev/null 2>&1; then
        return 0
    fi
    # Start/unlock the default login keyring non-interactively via stdin.
    printf '%s\n' "${secret}" | gnome-keyring-daemon --unlock --components=secrets,pkcs11,ssh >/dev/null 2>&1 || true
}

unlock_extra_keyrings() {
    local secret="$1"
    if [[ ! -d "${EXTRA_KEYRINGS_DIR}" ]]; then
        return 0
    fi

    shopt -s nullglob
    local kr
    for kr in "${EXTRA_KEYRINGS_DIR}"/*.keyring; do
        [[ -f "${kr}" ]] || continue
        local kr_name
        kr_name="$(basename "${kr}" .keyring)"
        if command -v secret-tool >/dev/null 2>&1; then
            # Ensure the collection is reachable and signal unlock intent without leaking secrets.
            secret-tool lookup vpr-keyring "${kr_name}" >/dev/null 2>&1 || true
        fi
        if command -v keyctl >/dev/null 2>&1 && [[ -n "${secret}" ]]; then
            keyctl padd user "vpr-keyring:${kr_name}" @u <<<"${secret}" >/dev/null 2>&1 || true
        fi
    done
    shopt -u nullglob
}

mark_ready() {
    mkdir -p "${RUNTIME_DIR}"
    chmod 0700 "${RUNTIME_DIR}" 2>/dev/null || true

    local old_umask
    old_umask="$(umask)"
    umask 077
    {
        printf 'ready=1\n'
        printf 'uid=%s\n' "${UID_NUM}"
        printf 'timestamp=%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    } >"${READY_FILE}"
    chmod 0600 "${READY_FILE}"
    umask "${old_umask}"
}

main() {
    local token=""
    token="$(read_token)"

    # Unlock default login keyring and any newly created VapourOS keyrings.
    if [[ -n "${token}" ]]; then
        unlock_gnome_keyring "${token}"
        unlock_extra_keyrings "${token}"
    else
        # Even without an unwrapped token (e.g. interactive unlock), ensure extra keyrings are scanned.
        unlock_extra_keyrings ""
    fi

    # Scrub token from shell variable before exiting.
    token=""
    mark_ready
}

main "$@"
