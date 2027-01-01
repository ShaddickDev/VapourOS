# Live autologin on tty1 opens the installer. The live desktop is opened from that installer.
if [ "$(tty)" = "/dev/tty1" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
  if [ -x /usr/bin/vapour-install ]; then
    echo "Starting the VapourOS installer..."
    sudo /usr/bin/vapour-install || echo "vapour-install exited ($?). Re-run: sudo vapour-install"
  fi
fi
if [ -x /usr/bin/vapour ]; then
  /usr/bin/vapour status
fi
echo "Commands: boot opens the installer; open the live environment from the installer | vapour gaming status | sudo vapour update | sudo vapour-install | vapour themes | vapour usb list | vapour github login"
