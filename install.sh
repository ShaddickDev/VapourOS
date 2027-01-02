#!/usr/bin/env bash
# VapourOS Independent Installer Bootstrap (Omarchy / Ryoku 2 style)
# Runs directly on an existing Arch Linux / CachyOS system — no live-to-disk ISO copy required.
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/ShaddickDev/VapourOS/main/install.sh | bash
#   bash install.sh --dry-run
#   bash install.sh --profile full --theme stardust --compositor vapourwc
#   bash install.sh --uninstall
set -euo pipefail

REPO_URL="${VAPOUR_REPO_URL:-https://github.com/ShaddickDev/VapourOS.git}"
INSTALL_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/vapouros/repo"
STATE_DIR="${XDG_STATE_HOME:-$HOME/.local/state}/vapour"
CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"

DRY_RUN=0
UNINSTALL=0
NO_TUI=0
PROFILE="full"
THEME="stardust"
COMPOSITOR="vapourwc"

usage() {
  cat <<'EOF'
VapourOS Independent Installer (Omarchy / Ryoku 2 interface + VapourOS rice)

Usage:
  install.sh [OPTIONS]

Options:
  --dry-run                   Preview every step without modifying the system
  --profile full|minimal|gaming  Arch building-block profile (default: full)
  --theme NAME                VapourOS rice theme: stardust|mosslight|lilywater|moss|starlight|lily|stormglow
  --compositor NAME           Primary compositor: vapourwc|hyprland|niri (default: vapourwc)
  --no-tui                    Apply non-interactively without opening the TUI
  --uninstall                 Restore backed-up user configs from the latest VapourOS backup
  -h, --help                  Show this help
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --dry-run) DRY_RUN=1 ;;
    --uninstall) UNINSTALL=1 ;;
    --no-tui) NO_TUI=1 ;;
    --profile) PROFILE="${2:?missing profile}"; shift ;;
    --theme) THEME="${2:?missing theme}"; shift ;;
    --compositor) COMPOSITOR="${2:?missing compositor}"; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "error: unknown option '$1'" >&2; usage >&2; exit 1 ;;
  esac
  shift
done

run_cmd() {
  if [ "$DRY_RUN" -eq 1 ]; then
    printf '[dry-run] %s\n' "$*"
  else
    "$@"
  fi
}

if [ "$UNINSTALL" -eq 1 ]; then
  LATEST="$(ls -1dt "${STATE_DIR}"/backup-* 2>/dev/null | head -n 1 || true)"
  if [ -z "$LATEST" ]; then
    echo "No VapourOS config backup found under ${STATE_DIR}." >&2
    exit 1
  fi
  echo "Restoring backed-up user configs from ${LATEST}..."
  for item in foot fuzzel mako starship.toml noctalia gtk-3.0 gtk-4.0 kdeglobals hypr niri; do
    if [ -e "${LATEST}/${item}" ]; then
      run_cmd rm -rf "${CONFIG_DIR}/${item}"
      run_cmd cp -a "${LATEST}/${item}" "${CONFIG_DIR}/${item}"
    fi
  done
  echo "VapourOS user rice configs restored from ${LATEST}."
  exit 0
fi

if [ "$(id -u)" -eq 0 ]; then
  echo "Run install.sh as your normal user (not root). It invokes sudo/run0 only for package/system steps." >&2
  exit 1
fi

if [ ! -f /etc/arch-release ] && [ "$DRY_RUN" -eq 0 ]; then
  echo "error: VapourOS targets Arch Linux (x86_64). /etc/arch-release was not found." >&2
  exit 1
fi

echo "==> VapourOS Independent Installer (profile=${PROFILE}, theme=${THEME}, compositor=${COMPOSITOR})"

# 1. Locate or clone VapourOS repository
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
if [ -d "${SCRIPT_DIR}/packaging/arch/building-blocks" ]; then
  SRC_DIR="${SCRIPT_DIR}"
else
  SRC_DIR="${INSTALL_DIR}"
  if [ -d "${SRC_DIR}/.git" ]; then
    run_cmd git -C "${SRC_DIR}" pull --ff-only
  else
    run_cmd mkdir -p "$(dirname "${SRC_DIR}")"
    run_cmd git clone --depth 1 "${REPO_URL}" "${SRC_DIR}"
  fi
fi

# 2. If vapour-installer is available (or can be built from apps/), launch it
if [ "$NO_TUI" -eq 0 ]; then
  if command -v vapour-installer >/dev/null 2>&1; then
    exec vapour-installer --mode overlay --profile "${PROFILE}" --theme "${THEME}" --compositor "${COMPOSITOR}" $([ "$DRY_RUN" -eq 1 ] && echo "--dry-run")
  elif [ -f "${SRC_DIR}/apps/Cargo.toml" ] && command -v cargo >/dev/null 2>&1; then
    echo "==> Building vapour-installer and vapour-cc..."
    run_cmd cargo build --manifest-path "${SRC_DIR}/apps/Cargo.toml" --release --bin vapour-installer --bin vapour-cc
    if [ "$DRY_RUN" -eq 0 ] && [ -x "${SRC_DIR}/apps/target/release/vapour-installer" ]; then
      exec "${SRC_DIR}/apps/target/release/vapour-installer" --mode overlay --profile "${PROFILE}" --theme "${THEME}" --compositor "${COMPOSITOR}"
    fi
  fi
fi

# 3. Pre-install Btrfs/Snapper snapshot & user config backup (Ryoku 2 / Omarchy safety)
if command -v snapper >/dev/null 2>&1; then
  echo "==> Creating pre-install Snapper snapshot..."
  run_cmd sudo snapper create --type single --description "pre-vapouros-install" || true
fi

STAMP="$(date +%Y%m%d-%H%M%S)"
BACKUP_DIR="${STATE_DIR}/backup-${STAMP}"
run_cmd mkdir -p "${BACKUP_DIR}" "${CONFIG_DIR}"
for item in foot fuzzel mako starship.toml noctalia gtk-3.0 gtk-4.0 kdeglobals hypr niri; do
  if [ -e "${CONFIG_DIR}/${item}" ]; then
    run_cmd cp -a "${CONFIG_DIR}/${item}" "${BACKUP_DIR}/${item}"
  fi
done
echo "==> User configs backed up to ${BACKUP_DIR}"

# 4. Collect Arch building blocks
PKGS=()
collect_pkgs() {
  local f="$1"
  [ -f "$f" ] || return 0
  while IFS= read -r line; do
    line="${line%%#*}"
    line="$(echo "$line" | xargs)"
    [ -n "$line" ] && PKGS+=("$line")
  done < "$f"
}

collect_pkgs "${SRC_DIR}/packaging/arch/building-blocks/00-base.pkgs"
collect_pkgs "${SRC_DIR}/packaging/arch/building-blocks/10-graphics-wayland.pkgs"
collect_pkgs "${SRC_DIR}/packaging/arch/building-blocks/20-portals-security.pkgs"
collect_pkgs "${SRC_DIR}/packaging/arch/building-blocks/30-audio-net-bt.pkgs"
collect_pkgs "${SRC_DIR}/packaging/arch/building-blocks/40-desktop-rice.pkgs"
if [ "$PROFILE" = "full" ] || [ "$PROFILE" = "gaming" ]; then
  collect_pkgs "${SRC_DIR}/packaging/arch/building-blocks/50-dev-cli.pkgs"
fi
if [ "$PROFILE" = "gaming" ]; then
  collect_pkgs "${SRC_DIR}/packaging/arch/building-blocks/60-gaming-optional.pkgs"
fi
if [ "$COMPOSITOR" != "vapourwc" ]; then
  collect_pkgs "${SRC_DIR}/packaging/arch/building-blocks/70-compositors-shell-optional.pkgs"
fi

echo "==> Installing ${#PKGS[@]} Arch building-block packages..."
run_cmd sudo pacman -Syu --needed --noconfirm "${PKGS[@]}"

# 5. Deploy VapourOS rice configs
RICE_DIR="${SRC_DIR}/packaging/arch/rice"
run_cmd mkdir -p "${CONFIG_DIR}/vapour" "${CONFIG_DIR}/foot" "${CONFIG_DIR}/fuzzel" \
  "${CONFIG_DIR}/mako" "${CONFIG_DIR}/noctalia" "${CONFIG_DIR}/hypr" "${CONFIG_DIR}/niri" \
  "${CONFIG_DIR}/fontconfig/conf.d" "${CONFIG_DIR}/xdg-desktop-portal"
run_cmd cp -f "${RICE_DIR}/foot/foot.ini" "${CONFIG_DIR}/foot/foot.ini"
run_cmd cp -f "${RICE_DIR}/fuzzel/fuzzel.ini" "${CONFIG_DIR}/fuzzel/fuzzel.ini"
run_cmd cp -f "${RICE_DIR}/mako/config" "${CONFIG_DIR}/mako/config"
run_cmd cp -f "${RICE_DIR}/starship/starship.toml" "${CONFIG_DIR}/starship.toml"
run_cmd cp -f "${RICE_DIR}/noctalia/settings.toml" "${CONFIG_DIR}/noctalia/settings.toml"
run_cmd cp -f "${RICE_DIR}/noctalia/context-menu.toml" "${CONFIG_DIR}/noctalia/context-menu.toml"
run_cmd cp -f "${RICE_DIR}/hypr/vapouros.conf" "${CONFIG_DIR}/hypr/vapouros.conf"
run_cmd cp -f "${RICE_DIR}/niri/vapouros.kdl" "${CONFIG_DIR}/niri/vapouros.kdl"
run_cmd cp -f "${RICE_DIR}/fontconfig/99-vapour-fonts.conf" "${CONFIG_DIR}/fontconfig/conf.d/99-vapour-fonts.conf"
run_cmd cp -f "${RICE_DIR}/xdg-desktop-portal/vapouros-portals.conf" "${CONFIG_DIR}/xdg-desktop-portal/vapouros-portals.conf"
if command -v fc-cache >/dev/null 2>&1; then
  run_cmd fc-cache -f || true
fi

if [ "$DRY_RUN" -eq 0 ]; then
  printf '%s\n' "${THEME}" > "${CONFIG_DIR}/vapour/theme"
  printf '%s\n' "${COMPOSITOR}" > "${CONFIG_DIR}/vapour/compositor"
else
  printf '[dry-run] write %s -> %s/vapour/theme\n' "${THEME}" "${CONFIG_DIR}"
  printf '[dry-run] write %s -> %s/vapour/compositor\n' "${COMPOSITOR}" "${CONFIG_DIR}"
fi

# 6. Enable core Arch desktop services
for svc in NetworkManager bluetooth nftables apparmor; do
  run_cmd sudo systemctl enable --now "${svc}.service" || true
done

# 7. Auto-detect locale, timezone & keyboard when online (offline falls back safely)
if command -v vapour-cc >/dev/null 2>&1; then
  run_cmd vapour-cc auto-region || true
fi

ELAPSED="${SECONDS:-0}"
echo "==> VapourOS environment ready in ${ELAPSED}s! Launch Control Centre with: vapour-cc (or Ctrl+Space)"
