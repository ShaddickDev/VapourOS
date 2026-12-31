if [ "$(tty)" = "/dev/tty1" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
  export XDG_RUNTIME_DIR="/run/user/$(id -u)"
  mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"
  export XDG_SESSION_TYPE=wayland
  export WLR_RENDERER_ALLOW_SOFTWARE=1
  if [ -x /usr/bin/vapour-notify ]; then
    /usr/bin/vapour-notify serve >/tmp/vapour-notify.log 2>&1 &
  fi
  if [ -x /usr/bin/vapourwc ] && [ -x /usr/bin/vapour-desk ]; then
    echo "Launching VapourOS Pure Blood Wayland Compositor (vapourwc + vapour-desk)..."
    /usr/bin/vapourwc -- /usr/bin/vapour-desk || echo "vapourwc exited ($?). Re-run: /usr/bin/vapourwc -- /usr/bin/vapour-desk"
  fi
fi
if [ -x /usr/bin/vapour ]; then
  /usr/bin/vapour status
fi
echo "Commands: vapour gaming status | sudo vapour update | vapour themes | vapour usb list | vapour github login | vapourwc -- vapour-desk"
