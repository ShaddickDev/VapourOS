if [ "$(tty)" = "/dev/tty1" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
  export XDG_RUNTIME_DIR="/run/user/$(id -u)"
  mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"
  export XDG_SESSION_TYPE=wayland
  export WLR_RENDERER_ALLOW_SOFTWARE=1
  export WGPU_BACKEND=vulkan
  # The live image ships lavapipe and virtio. Use lavapipe so the desk can
  # compile its UI shaders when virtio Vulkan is incomplete.
  if [ -f /usr/share/vulkan/icd.d/lvp_icd.json ]; then
    export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
  elif [ -f /usr/share/vulkan/icd.d/virtio_icd.json ]; then
    export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/virtio_icd.json
  fi
  export LD_LIBRARY_PATH="/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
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
echo "Commands: vapour gaming status | sudo vapour update | sudo vapour-install | vapour themes | vapour usb list | vapour github login | vapourwc -- vapour-desk"
