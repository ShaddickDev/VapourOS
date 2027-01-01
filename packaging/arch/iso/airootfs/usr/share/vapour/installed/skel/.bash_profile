# Installed tty1 starts the desktop. The live installer is not opened here.
if [ "$(tty)" = "/dev/tty1" ] && [ -z "$WAYLAND_DISPLAY" ]; then
  uid="$(id -u)"
  if [ -z "$XDG_RUNTIME_DIR" ]; then
    export XDG_RUNTIME_DIR="/run/user/$uid"
  fi
  export XDG_SESSION_TYPE=wayland
  export WLR_RENDERER_ALLOW_SOFTWARE=1
  export WGPU_BACKEND=vulkan
  if [ -z "$LD_LIBRARY_PATH" ]; then
    export LD_LIBRARY_PATH=/usr/lib
  else
    export LD_LIBRARY_PATH="/usr/lib:$LD_LIBRARY_PATH"
  fi
  if [ -f /usr/share/vulkan/icd.d/intel_icd.json ] || [ -f /usr/share/vulkan/icd.d/intel_hasvk_icd.json ] || [ -f /usr/share/vulkan/icd.d/radeon_icd.json ] || [ -f /usr/share/vulkan/icd.d/nouveau_icd.json ]; then
    unset VK_ICD_FILENAMES
  elif [ -f /usr/share/vulkan/icd.d/virtio_icd.json ]; then
    export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/virtio_icd.json
  elif [ -f /usr/share/vulkan/icd.d/lvp_icd.json ]; then
    export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
  fi
  mkdir -p "$XDG_RUNTIME_DIR"
  chmod 700 "$XDG_RUNTIME_DIR" 2>/dev/null || true
  if [ -x /usr/bin/vapour-notify ]; then
    /usr/bin/vapour-notify serve >/dev/null 2>&1 &
  fi
  if [ -x /usr/bin/vapourwc ] && [ -x /usr/bin/vapour-desk ]; then
    /usr/bin/vapourwc -- /usr/bin/vapour-desk
  fi
fi
