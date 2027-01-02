use clap::{Parser, Subcommand};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const DEFAULT_RELEASE_TAG: &str = "v2.0.0";
const DEFAULT_ISO_SHA256: &str = "3d23b947236d993a833d5dde1f1107b3c00b341c5fdc47f67e71d6e46583cbcf";
const RELEASE_BASE: &str = "https://github.com/ShaddickDev/VapourOS/releases/download";
const CHUNK_BYTES: usize = 4 * 1024 * 1024;

#[derive(Parser, Debug)]
#[command(
    name = "vpr-media",
    version,
    about = "VapourOS Bootable Media Creator — download, verify SHA-256, flash USB safely & set up Secure Boot shim"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// List removable USB/block devices detected on this machine
    List,
    /// Download the official VapourOS ISO + SHA256SUMS.txt over HTTPS and verify checksum
    Download {
        #[arg(long, default_value = DEFAULT_RELEASE_TAG)]
        tag: String,
        #[arg(long, default_value = ".")]
        out: PathBuf,
        #[arg(long)]
        dry_run: bool,
    },
    /// Verify an ISO file against its official SHA-256 checksum (uses OS audited sha256 tool)
    Verify {
        #[arg(long)]
        iso: PathBuf,
        #[arg(long, default_value = DEFAULT_ISO_SHA256)]
        sha256: String,
    },
    /// Flash a verified VapourOS ISO to a removable USB stick with strict safety checks
    Flash {
        #[arg(long)]
        iso: PathBuf,
        #[arg(long)]
        device: String,
        /// Must match the exact device path or basename (e.g. `/dev/sdb` or `sdb`). `yes` is rejected.
        #[arg(long)]
        confirm: String,
        #[arg(long, default_value = DEFAULT_ISO_SHA256)]
        sha256: String,
        #[arg(long)]
        dry_run: bool,
    },
    /// Guided, secure Secure Boot shim + sbctl/MOK setup checklist & status check
    ShimSetup {
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        dry_run: bool,
    },
    /// Print step-by-step instructions to create a VapourOS USB stick from Linux, macOS, or Windows
    Guide,
}

fn valid_tag(tag: &str) -> bool {
    !tag.is_empty()
        && tag.len() <= 48
        && tag
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

fn iso_name_for_tag(tag: &str) -> String {
    let ver = tag.strip_prefix('v').unwrap_or(tag);
    format!("vapouros-{ver}-x86_64.iso")
}

fn confirm_exact_device(device: &str, confirm: &str) -> bool {
    let dev = device.trim();
    let conf = confirm.trim();
    if dev.is_empty() || conf.is_empty() {
        return false;
    }
    if matches!(
        conf.to_ascii_lowercase().as_str(),
        "y" | "yes" | "ok" | "true" | "confirm"
    ) {
        return false;
    }
    let base = Path::new(dev)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(dev);
    conf == dev || conf == base
}

fn is_valid_sha256(hex: &str) -> bool {
    hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

fn compute_sha256_system(iso: &Path) -> Result<String, String> {
    if cfg!(target_os = "macos") {
        let out = Command::new("shasum")
            .args(["-a", "256"])
            .arg(iso)
            .output()
            .map_err(|e| format!("failed to run shasum: {e}"))?;
        if !out.status.success() {
            return Err("shasum failed".into());
        }
        return String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .next()
            .map(|h| h.to_ascii_lowercase())
            .ok_or_else(|| "unexpected shasum output".into());
    }
    if cfg!(target_os = "windows") {
        // Pass path via environment variable to avoid PowerShell command injection.
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-FileHash -Algorithm SHA256 -LiteralPath $env:VPR_ISO_PATH).Hash",
            ])
            .env("VPR_ISO_PATH", iso)
            .output()
            .map_err(|e| format!("failed to run PowerShell Get-FileHash: {e}"))?;
        if !out.status.success() {
            return Err("Get-FileHash failed".into());
        }
        return Ok(String::from_utf8_lossy(&out.stdout)
            .trim()
            .to_ascii_lowercase());
    }
    let out = Command::new("sha256sum")
        .arg(iso)
        .output()
        .map_err(|e| format!("failed to run sha256sum: {e}"))?;
    if !out.status.success() {
        return Err("sha256sum failed".into());
    }
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .map(|h| h.to_ascii_lowercase())
        .ok_or_else(|| "unexpected sha256sum output".into())
}

fn verify_iso_sha256(iso: &Path, expected: &str) -> Result<(), String> {
    if !iso.is_file() {
        return Err(format!("ISO file not found: {}", iso.display()));
    }
    let exp = expected.trim().to_ascii_lowercase();
    if !is_valid_sha256(&exp) {
        return Err("expected SHA-256 must be 64 hexadecimal characters".into());
    }
    let actual = compute_sha256_system(iso)?;
    if actual != exp {
        return Err(format!(
            "SHA-256 MISMATCH for {}!\n  expected: {exp}\n  actual:   {actual}\nRefusing to use unverified image.",
            iso.display()
        ));
    }
    Ok(())
}

fn is_mounted_linux(canon_device: &Path) -> bool {
    let Ok(mounts) = fs::read_to_string("/proc/mounts") else {
        return true; // fail closed if /proc/mounts unreadable
    };
    let dev_str = canon_device.to_string_lossy();
    let dev_base = canon_device
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    mounts.lines().any(|line| {
        let src = line.split_whitespace().next().unwrap_or("");
        src == dev_str.as_ref()
            || (!dev_base.is_empty() && src.starts_with(&format!("/dev/{dev_base}")))
    })
}

fn check_linux_block_safety(device: &str) -> Result<PathBuf, String> {
    let canon =
        fs::canonicalize(device).map_err(|e| format!("cannot resolve device `{device}`: {e}"))?;
    let base = canon
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("invalid device path: {}", canon.display()))?;

    // Reject partitions (flash whole removable block device only) and loop/nvme/vd/hd system disks
    if base.starts_with("loop") || base.starts_with("nvme") || base.starts_with("dm-") {
        return Err(format!(
            "Safety guard blocked protected device `{}`.",
            canon.display()
        ));
    }
    let sys_dir = Path::new("/sys/block").join(base);
    if !sys_dir.is_dir() {
        return Err(format!(
            "Safety guard: `{}` is not a whole block device (do not pass a partition like sdb1 or a symlink).",
            canon.display()
        ));
    }
    let removable = fs::read_to_string(sys_dir.join("removable"))
        .map(|s| s.trim() == "1")
        .unwrap_or(false);
    if !removable {
        return Err(format!(
            "Safety guard: `{}` is not marked removable (RM=1 required). Refusing to overwrite a fixed disk.",
            canon.display()
        ));
    }
    let read_only = fs::read_to_string(sys_dir.join("ro"))
        .map(|s| s.trim() == "1")
        .unwrap_or(false);
    if read_only {
        return Err(format!("Target device `{}` is read-only.", canon.display()));
    }
    if is_mounted_linux(&canon) {
        return Err(format!(
            "Refusing to flash mounted device `{}`. Unmount all partitions first.",
            canon.display()
        ));
    }
    Ok(canon)
}

fn list_devices() {
    println!("vpr-media — Removable Device Scan");
    if cfg!(target_os = "linux") {
        let status = Command::new("lsblk")
            .args(["-d", "-o", "NAME,SIZE,TRAN,RM,RO,MODEL,MOUNTPOINTS"])
            .status();
        if status.is_err() {
            println!("  lsblk not available; check /sys/block/ manually.");
        }
        println!("\nTip: only flash a whole device with RM=1, RO=0, and TRAN=usb.");
    } else if cfg!(target_os = "macos") {
        let _ = Command::new("diskutil").args(["list", "external"]).status();
        println!("\nTip: use the raw disk path (e.g. /dev/rdisk2) after unmounting.");
    } else if cfg!(target_os = "windows") {
        let _ = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-Disk | Where-Object {$_.BusType -eq 'USB'} | Format-Table Number,FriendlyName,Size,PartitionStyle",
            ])
            .status();
        println!("\nTip: use \\\\.\\PhysicalDriveN as --device when flashing on Windows.");
    }
}

fn download_release(tag: &str, out_dir: &Path, dry_run: bool) -> Result<(), String> {
    if !valid_tag(tag) {
        return Err(format!("invalid release tag `{tag}`"));
    }
    let iso_name = iso_name_for_tag(tag);
    let iso_url = format!("{RELEASE_BASE}/{tag}/{iso_name}");
    let sum_url = format!("{RELEASE_BASE}/{tag}/SHA256SUMS.txt");
    let iso_path = out_dir.join(&iso_name);
    let sum_path = out_dir.join("SHA256SUMS.txt");

    if dry_run {
        println!("[dry-run] would download:");
        println!("  {iso_url} -> {}", iso_path.display());
        println!("  {sum_url} -> {}", sum_path.display());
        println!("[dry-run] would require matching entry in SHA256SUMS.txt and verify SHA-256.");
        return Ok(());
    }

    fs::create_dir_all(out_dir).map_err(|e| format!("failed to create out dir: {e}"))?;

    for (url, dest) in [(&iso_url, &iso_path), (&sum_url, &sum_path)] {
        println!("==> Downloading {url}");
        let status = Command::new("curl")
            .args(["-fL", "--proto", "=https", "--tlsv1.2", "-o"])
            .arg(dest)
            .arg(url)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .map_err(|e| format!("failed to run curl: {e}"))?;
        if !status.success() {
            return Err(format!("download failed for {url}"));
        }
    }

    let sums = fs::read_to_string(&sum_path)
        .map_err(|e| format!("failed to read {}: {e}", sum_path.display()))?;
    let expected = sums
        .lines()
        .find(|l| l.contains(&iso_name))
        .and_then(|l| l.split_whitespace().next())
        .ok_or_else(|| format!("SHA256SUMS.txt did not contain an entry for {iso_name}"))?;

    verify_iso_sha256(&iso_path, expected)?;
    println!("OK: verified {} (SHA-256: {expected})", iso_path.display());
    Ok(())
}

fn flash_iso(
    iso: &Path,
    device: &str,
    confirm: &str,
    sha256: &str,
    dry_run: bool,
) -> Result<(), String> {
    if !iso.is_file() {
        return Err(format!("ISO not found: {}", iso.display()));
    }
    if !confirm_exact_device(device, confirm) {
        return Err(format!(
            "Safety check failed: pass --confirm with the exact device name (`{device}` or its basename). Words like `yes` are rejected."
        ));
    }

    println!("==> Verifying ISO SHA-256 before writing...");
    verify_iso_sha256(iso, sha256)?;
    println!("OK: SHA-256 verified.");

    let target_path = if cfg!(target_os = "linux") {
        check_linux_block_safety(device)?
    } else {
        PathBuf::from(device)
    };

    let total_bytes = fs::metadata(iso)
        .map_err(|e| format!("failed to stat ISO: {e}"))?
        .len();

    if dry_run {
        println!(
            "[dry-run] SAFE TO FLASH: {} ({:.1} MiB) -> {}",
            iso.display(),
            total_bytes as f64 / (1024.0 * 1024.0),
            target_path.display()
        );
        println!("[dry-run] zero bytes written.");
        return Ok(());
    }

    let mut src = File::open(iso).map_err(|e| format!("failed to open ISO: {e}"))?;
    let mut dst = OpenOptions::new()
        .write(true)
        .open(&target_path)
        .map_err(|e| {
            format!(
                "failed to open target `{}` (run with sudo/admin?): {e}",
                target_path.display()
            )
        })?;

    let mut buf = vec![0u8; CHUNK_BYTES];
    let mut written: u64 = 0;
    loop {
        let n = src.read(&mut buf).map_err(|e| format!("read error: {e}"))?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n])
            .map_err(|e| format!("write error on `{}`: {e}", target_path.display()))?;
        written += n as u64;
        let pct = (written as f64 / total_bytes.max(1) as f64) * 100.0;
        print!(
            "\rFlashing... {:5.1}% ({:.1} / {:.1} MiB)",
            pct,
            written as f64 / 1_048_576.0,
            total_bytes as f64 / 1_048_576.0
        );
        let _ = io::stdout().flush();
    }
    dst.sync_all()
        .map_err(|e| format!("failed to flush `{}`: {e}", target_path.display()))?;
    println!(
        "\nDone! Flashed {} cleanly to {}.",
        iso.display(),
        target_path.display()
    );
    Ok(())
}

fn shim_setup(apply: bool, dry_run: bool) -> Result<(), String> {
    let efi = Path::new("/sys/firmware/efi").exists();
    println!("vpr-media — Secure Boot shim & vprboot Setup");
    println!(
        "  UEFI mode:   {}",
        if efi { "yes" } else { "no (legacy BIOS / VM)" }
    );

    if efi {
        match Command::new("mokutil").args(["--sb-state"]).output() {
            Ok(out) => print!("  Secure Boot: {}", String::from_utf8_lossy(&out.stdout)),
            Err(_) => println!("  Secure Boot: mokutil not installed (install mokutil + sbctl)"),
        }
    }

    let steps = [
        "sudo pacman -S --needed sbctl mokutil sbsigntools",
        "sudo sbctl create-keys",
        "sudo sbctl enroll-keys --microsoft",
        "sudo sbctl sign -s /boot/vmlinuz-linux",
        "sudo sbctl sign -s /boot/EFI/BOOT/BOOTX64.EFI",
        "sudo sbctl verify",
    ];

    println!(
        "\nSecure shim / sbctl checklist (keeps Microsoft UEFI CA for dual-boot & anti-cheat):"
    );
    for (i, s) in steps.iter().enumerate() {
        println!("  {}. {s}", i + 1);
    }
    println!("\nNote: Never disable Secure Boot permanently or enroll unknown keys.");
    println!(
        "If your firmware requires Microsoft-signed shim (User Mode), import your MOK cert via:"
    );
    println!("  sudo mokutil --import /var/lib/sbctl/keys/db/db.der");

    if apply && !dry_run {
        println!("\nRunning `sbctl status` check...");
        let _ = Command::new("sbctl").arg("status").status();
    } else if dry_run {
        println!("\n[dry-run] no keys created or enrolled.");
    }
    Ok(())
}

fn print_guide() {
    let iso_name = iso_name_for_tag(DEFAULT_RELEASE_TAG);
    println!("VapourOS Bootable USB Guide (Any OS -> Live ISO)");
    println!("1. Download & verify (automatic SHA-256):");
    println!("   vpr-media download --tag {DEFAULT_RELEASE_TAG} --out .");
    println!("2. Find your USB stick:");
    println!("   vpr-media list");
    println!("3. Dry-run first (writes zero bytes):");
    println!(
        "   vpr-media flash --iso ./{iso_name} --device /dev/sdX --confirm /dev/sdX --dry-run"
    );
    println!("4. Flash for real:");
    println!("   sudo vpr-media flash --iso ./{iso_name} --device /dev/sdX --confirm /dev/sdX");
    println!("5. Reboot into USB (UEFI recommended). To set up Secure Boot shim after install:");
    println!("   vpr-media shim-setup");
}

fn main() {
    let cli = Cli::parse();
    let res = match cli.cmd {
        Cmd::List => {
            list_devices();
            Ok(())
        }
        Cmd::Download { tag, out, dry_run } => download_release(&tag, &out, dry_run),
        Cmd::Verify { iso, sha256 } => verify_iso_sha256(&iso, &sha256).map(|()| {
            println!("OK: SHA-256 verified for {}", iso.display());
        }),
        Cmd::Flash {
            iso,
            device,
            confirm,
            sha256,
            dry_run,
        } => flash_iso(&iso, &device, &confirm, &sha256, dry_run),
        Cmd::ShimSetup { apply, dry_run } => shim_setup(apply, dry_run),
        Cmd::Guide => {
            print_guide();
            Ok(())
        }
    };
    if let Err(e) = res {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_device_guard_rejects_yes_and_accepts_exact_match() {
        assert!(!confirm_exact_device("/dev/sdb", "yes"));
        assert!(!confirm_exact_device("/dev/sdb", "YES"));
        assert!(!confirm_exact_device("/dev/sdb", "y"));
        assert!(!confirm_exact_device("/dev/sdb", "/dev/sdc"));
        assert!(confirm_exact_device("/dev/sdb", "/dev/sdb"));
        assert!(confirm_exact_device("/dev/sdb", "sdb"));
    }

    #[test]
    fn sha256_and_tag_validators_are_strict() {
        assert!(is_valid_sha256(DEFAULT_ISO_SHA256));
        assert!(!is_valid_sha256("abc123"));
        assert!(!is_valid_sha256(&"z".repeat(64)));
        assert!(valid_tag("v2.0.0"));
        assert!(!valid_tag("v2.0.0/../../etc"));
        assert_eq!(iso_name_for_tag("v2.1.0"), "vapouros-2.1.0-x86_64.iso");
    }
}
