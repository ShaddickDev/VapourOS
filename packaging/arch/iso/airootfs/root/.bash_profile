if [ "$(tty)" = "/dev/tty1" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
  export XDG_RUNTIME_DIR="/run/user/$(id -u)"
  mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"
  export WLR_NO_HARDWARE_CURSORS=1
  export WLR_RENDERER_ALLOW_SOFTWARE=1
  if [ -x /usr/bin/vapourwc ] && [ -x /usr/bin/vapour-desk ]; then
    echo "Launching VapourOS Pure Blood Wayland Compositor (vapourwc + vapour-desk)..."
    /usr/bin/vapourwc -- /usr/bin/vapour-desk || echo "vapourwc exited ($?). Re-run: /usr/bin/vapourwc -- /usr/bin/vapour-desk"
  elif [ -x /usr/bin/cage ] && [ -x /usr/bin/vapour-desk ]; then
    echo "Launching VapourOS Desktop (cage + vapour-desk)..."
    cage -s -- /usr/bin/vapour-desk || echo "vapour-desk exited ($?)"
  fi
fi
if [ -x /usr/bin/vapour ]; then
  /usr/bin/vapour status
fi
echo "Commands: vapour themes | vapour recovery | vapourwc -- vapour-desk"
