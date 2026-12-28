# VapourOS

A gaming-first desktop Linux distribution on an Arch Linux base. The system is written in Rust, and the desktop environment in Rust and [Blood](https://blood-lang.org).

**Status: planning.** Nothing here can be installed yet.

What it is meant to be:

- a disk install in 20 seconds on a fast NVMe drive
- graphics, Wi-Fi, controllers and laptops set up by themselves
- its own Wayland compositor, VapourWC, in Rust on Smithay with its own window manager, and a tuned kernel, `linux-vapour`
- Steam, GE-Proton and `umu-launcher` from one button
- AI throughout the desktop, in text, search, files, sound and settings, private by default and entirely optional
- every part swappable, and changed by describing what you want to an AI of your choice, or none
- one living painting from boot to desktop, lock screen, shutdown and back through a restart, drawn in Blood
- a default boot built to meet the published requirements of Easy Anti-Cheat for Linux
- LUKS disk encryption that is always on, opened with a PIN, with one lock screen and no login greeter
- a firewall and Secure Boot support

[PLAN.md](PLAN.md) is the complete plan. [PROMPT.md](PROMPT.md) starts a coding agent on it.

Licensed under the [MIT licence](LICENSE).
