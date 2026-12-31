# Install VapourOS to disk

The published ISO is a live image. Booting it does not write a disk. The install path is a guided text flow on that live session.

## Start

1. Boot the live ISO (BIOS or UEFI). The live user is `vapour`.
2. Open a terminal, or pick **Install to disk** in the Super+Space menu.
3. Run `sudo vapour-install`, or `vapour setup`.

`vapour-install --plan` lists disks and the planned layout. It writes nothing.

## What the installer asks

The flow is a text installer in the Omarchy sense: a few questions, then a disk, then the install.

1. Hostname
2. User name
3. Password, typed twice
4. Whole disk, such as `/dev/vda` or `/dev/nvme0n1`
5. The same disk path again, then the word `WIPE`

Nothing is partitioned until both confirmations match. A missing or wrong answer leaves the disk untouched.

The live USB or ISO, a mounted disk, a partition name, and a disk under 32 GiB are refused.

## What it writes

After confirmation the installer:

- writes a GPT label
- creates a 2 GiB FAT32 EFI/boot partition and a btrfs root
- copies the live system with Arch `rsync`
- sets hostname, creates the user, and sets the password with `chpasswd`
- rebuilds the initramfs without archiso hooks
- installs systemd-boot on UEFI, or syslinux on BIOS
- offers to reboot

Remove the live media before the installed system starts.

This path does not enable LUKS, enroll a PIN, or install `linux-vapour`. Dual-boot and free-space installs are not in this flow. The full-disk option wipes the chosen drive.

## Unattended form

```sh
printf '%s\n' 'the-password' | sudo vapour-install --disk /dev/vda --hostname vapouros --user ada --password-stdin --confirm WIPE
```

`--confirm WIPE` is required. Without it the installer refuses and writes nothing.

## Evidence

A successful compile and unit tests are not a booted install. Treat the path as unverified until a live ISO has been booted and `vapour-install` has written a spare disk, then that disk has been booted.
