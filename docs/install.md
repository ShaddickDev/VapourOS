# Install VapourOS to disk

The published ISO is a live image. Booting it does not write a disk. Boot opens the installer. The live environment is opened from that installer.

## Start

1. Boot the live ISO (BIOS or UEFI). The live user is `vapour`. tty1 opens the installer.
2. Choose **Install VapourOS to disk**, or **Open the live environment**.
3. Opening the live environment starts `/usr/bin/vapourwc -- /usr/bin/vapour-desk`. When that session exits, the installer choice returns.
4. From a live shell, `sudo vapour-install` or `vapour setup` starts the same installer. The Super+Space menu can still open **Install to disk**.

`vapour-install --plan` lists disks and the planned layout. It writes nothing and does not start the desktop. Unattended flags also skip the desktop.

## What the installer asks

The flow is a text installer: welcome, a few questions, a summary, then a disk, then confirmation.

1. Welcome: install, or open the live environment without writing a disk
2. Keyboard layout, such as `us` or `gb`
3. Locale, such as `C.UTF-8` or `en_GB.UTF-8`
4. Timezone, such as `UTC` or `Europe/London`
5. Network, only if the live session has no default route. The live copy can continue offline.
6. Hostname
7. User name
8. Password, typed twice
9. Summary of those answers. Accept it, or change the answers and review again. Nothing is written here.
10. Disk, such as `/dev/vda` or `/dev/nvme0n1`
11. Partition layout: `whole` or `free`
12. Optional LUKS encryption. If encryption is chosen, the account password may be the disk passphrase when that password is long enough. Otherwise a passphrase is typed twice.
13. The same disk path again, then `WIPE` for a whole-disk install or `INSTALL` for a free-space install

Nothing is partitioned until both confirmations match. A missing or wrong answer leaves the disk untouched. A whole-disk wipe happens only after `WIPE`. A free-space install keeps existing partitions and does not call `wipefs` on the whole disk.

The live USB or ISO, a mounted disk, a partition name, and a disk under 32 GiB are refused. A free-space install also needs a GPT table and a free region of at least 32 GiB.

## What it writes

After confirmation the installer:

- writes a GPT label on a whole-disk install, or adds partitions in free space
- creates or reuses a FAT32 EFI/boot partition and a btrfs root
- optionally formats the root partition as LUKS2 with Arch `cryptsetup` and opens mapper `vapour-root`
- copies the live system with Arch `rsync`
- sets keyboard, locale, timezone, hostname, and the user, and sets the password with `chpasswd`
- writes the installed user's `.bash_profile` and `/etc/skel/.bash_profile` so tty1 starts `/usr/bin/vapourwc -- /usr/bin/vapour-desk`
- writes an installed MOTD that names `sudo` and `run0`
- enables `vapourised.service` on the installed target only
- rebuilds the initramfs without archiso hooks, adding the `encrypt` hook when LUKS is chosen
- writes `/etc/vapour/vapouros-boot.conf` and installs systemd-boot on UEFI, or syslinux on BIOS, using the vapouros-boot contract. Those loaders start stock Arch `linux`. `linux-vapour` is not built
- adds a Windows systemd-boot entry when a reused EFI partition already holds `EFI/Microsoft/Boot/bootmgfw.efi`
- offers to reboot

Remove the live media before the installed system starts.

Blood does not partition, format, encrypt, generate locales, join Wi-Fi, or write firmware boot files. Those steps call Arch `parted`, `mkfs.fat`, `mkfs.btrfs`, `cryptsetup`, `locale-gen`, `localectl` or `loadkeys`, `iwctl`, `bootctl`, and `syslinux`.

This path does not enroll a LUKS PIN or install `linux-vapour`. A LUKS unlock at boot uses the passphrase typed during install. A successful compile and unit tests are not a booted install.

## Installed first boot

Log in on tty1. The installed profile starts the desktop. `vapourised.service` waits for a network, then provisions the deferred desktop and gaming packages. The desktop shows waiting, running, done, or error for the session, including first use. A missing network leaves the desktop usable. `sudo vapour update` or `run0 vapour update` remains a retry path.

The live ISO keeps `vapourised` disabled. Live `sudo` stays passwordless for `vapour`. The installed system uses passworded `%wheel` sudo. `run0` is available on both.

## Unattended form

Whole disk, no encryption:

```sh
printf '%s\n' 'the-password' | sudo vapour-install --disk /dev/vda --hostname vapouros --user ada --password-stdin --confirm WIPE
```

Whole disk with LUKS, locale, and timezone:

```sh
printf '%s\n%s\n' 'the-password' 'the-luks-passphrase' | sudo vapour-install --disk /dev/vda --hostname vapouros --user ada --keymap gb --locale en_GB.UTF-8 --timezone Europe/London --layout whole --encrypt --password-stdin --confirm WIPE
```

Free space:

```sh
printf '%s\n' 'the-password' | sudo vapour-install --disk /dev/vda --hostname vapouros --user ada --layout free --password-stdin --confirm INSTALL
```

`--confirm WIPE` is required for `whole`. `--confirm INSTALL` is required for `free`. Without the matching word the installer refuses and writes nothing.

## Evidence

A successful compile and unit tests are not a booted install. Treat the path as unverified until a live ISO has been booted and `vapour-install` has written a spare disk, then that disk has been booted.
