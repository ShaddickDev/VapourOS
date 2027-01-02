use clap::{Parser, Subcommand};
use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

const DEFAULT_RELEASE_TAG: &str = "v2.0.0";
const DEFAULT_ISO_SHA256: &str = "3d23b947236d993a833d5dde1f1107b3c00b341c5fdc47f67e71d6e46583cbcf";
const RELEASE_BASE: &str = "https://github.com/ShaddickDev/VapourOS/releases/download";
const CHUNK_BYTES: usize = 4 * 1024 * 1024;

// ANSI 256-color accents for the Ship -> Rust -> Blood gradient.
const ANSI_RESET: &str = "\x1b[0m";
const ANSI_BOLD: &str = "\x1b[1m";
const ANSI_DIM: &str = "\x1b[2m";
const ANSI_SHIP: &str = "\x1b[38;5;110m";
const ANSI_RUST: &str = "\x1b[38;5;173m";
const ANSI_BLOOD: &str = "\x1b[38;5;160m";
const ANSI_OK: &str = "\x1b[38;5;114m";

fn use_color() -> bool {
    io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none()
}

fn format_banner(subtitle: &str, color: bool) -> String {
    if color {
        format!(
            "{ANSI_BOLD}vpr-media{ANSI_RESET}  {ANSI_SHIP}Ship{ANSI_RESET} → {ANSI_RUST}Rust{ANSI_RESET} → {ANSI_BLOOD}Blood{ANSI_RESET}  {ANSI_DIM}·{ANSI_RESET}  {subtitle}\n\
             {ANSI_SHIP}━━━━━━{ANSI_RUST}━━━━━━{ANSI_BLOOD}━━━━━━{ANSI_RESET}{ANSI_DIM}──────────────────────────────────────────{ANSI_RESET}"
        )
    } else {
        format!(
            "vpr-media | Ship -> Rust -> Blood | {subtitle}\n\
             ------------------------------------------------------------"
        )
    }
}

fn print_banner(subtitle: &str) {
    println!("{}", format_banner(subtitle, use_color()));
}

fn print_step(step: usize, total: usize, msg: &str) {
    if use_color() {
        println!("{ANSI_SHIP}[{step}/{total}]{ANSI_RESET} {ANSI_BOLD}{msg}{ANSI_RESET}");
    } else {
        println!("[{step}/{total}] {msg}");
    }
}

fn print_ok(msg: &str) {
    if use_color() {
        println!("{ANSI_OK}OK:{ANSI_RESET} {msg}");
    } else {
        println!("OK: {msg}");
    }
}

fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let b = bytes as f64;
    if b >= GIB {
        format!("{:.2} GiB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MiB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

fn format_eta(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return "--:--".to_string();
    }
    let total = seconds.round() as u64;
    let hours = total / 3600;
    let mins = (total % 3600) / 60;
    let secs = total % 60;
    if hours > 0 {
        format!("{hours}h {mins:02}m")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

fn format_progress_line(
    label: &str,
    done: u64,
    total: u64,
    bytes_per_sec: f64,
    width: usize,
    color: bool,
) -> String {
    let pct = if total > 0 {
        ((done as f64 / total as f64) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let bar_width = width.max(8);
    let filled = if total > 0 {
        ((done as f64 / total as f64) * bar_width as f64)
            .round()
            .clamp(0.0, bar_width as f64) as usize
    } else {
        0
    };
    let empty = bar_width.saturating_sub(filled);
    let (fill_ch, empty_ch) = if color { ('█', '░') } else { ('#', '-') };
    let bar: String = std::iter::repeat_n(fill_ch, filled)
        .chain(std::iter::repeat_n(empty_ch, empty))
        .collect();

    let speed = if bytes_per_sec.is_finite() && bytes_per_sec > 0.0 {
        format!("{}/s", format_bytes(bytes_per_sec as u64))
    } else {
        "--/s".to_string()
    };
    let eta = if total > done && bytes_per_sec.is_finite() && bytes_per_sec > 0.0 {
        format_eta((total - done) as f64 / bytes_per_sec)
    } else if total > 0 && done >= total {
        "00:00".to_string()
    } else {
        "--:--".to_string()
    };

    if color {
        format!(
            "{ANSI_RUST}{label}{ANSI_RESET} [{ANSI_SHIP}{bar}{ANSI_RESET}] {pct:5.1}%  {} / {}  {ANSI_DIM}{speed}  ETA {eta}{ANSI_RESET}",
            format_bytes(done),
            format_bytes(total)
        )
    } else {
        format!(
            "{label} [{bar}] {pct:5.1}%  {} / {}  {speed}  ETA {eta}",
            format_bytes(done),
            format_bytes(total)
        )
    }
}

fn format_next_steps_card(device: &str, color: bool) -> String {
    if color {
        format!(
            "{ANSI_BLOOD}╭─{ANSI_RESET} {ANSI_BOLD}Next Steps{ANSI_RESET} {ANSI_DIM}({device}){ANSI_RESET}\n\
             {ANSI_BLOOD}│{ANSI_RESET}  {ANSI_SHIP}1. UEFI Boot{ANSI_RESET}     Reboot and open your firmware boot menu (F12/F11/F8/Esc/Del).\n\
             {ANSI_BLOOD}│{ANSI_RESET}                   Select the USB entry labeled {ANSI_BOLD}UEFI{ANSI_RESET}.\n\
             {ANSI_BLOOD}│{ANSI_RESET}  {ANSI_RUST}2. Fast Install{ANSI_RESET}  Boot the VapourOS live ISO and launch the guided installer.\n\
             {ANSI_BLOOD}│{ANSI_RESET}                   Pick your target disk, compositor & theme, then reboot.\n\
             {ANSI_BLOOD}│{ANSI_RESET}  {ANSI_BLOOD}3. Secure Boot{ANSI_RESET}   After first boot, run: {ANSI_SHIP}vpr-media shim-setup{ANSI_RESET}\n\
             {ANSI_BLOOD}│{ANSI_RESET}                   Enroll keys with {ANSI_DIM}sbctl enroll-keys --microsoft{ANSI_RESET} (or MOK).\n\
             {ANSI_BLOOD}╰──────────────────────────────────────────────────────────────{ANSI_RESET}"
        )
    } else {
        format!(
            "+- Next Steps ({device})\n\
             |  1. UEFI Boot     Reboot and open your firmware boot menu (F12/F11/F8/Esc/Del).\n\
             |                   Select the USB entry labeled UEFI.\n\
             |  2. Fast Install  Boot the VapourOS live ISO and launch the guided installer.\n\
             |                   Pick your target disk, compositor & theme, then reboot.\n\
             |  3. Secure Boot   After first boot, run: vpr-media shim-setup\n\
             |                   Enroll keys with sbctl enroll-keys --microsoft (or MOK).\n\
             +--------------------------------------------------------------"
        )
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "vpr-media",
    version,
    about = "Create a bootable VapourOS USB drive"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Guided setup: find a USB drive, download VapourOS, and write it safely (default)
    Auto {
        #[arg(long, default_value = DEFAULT_RELEASE_TAG)]
        tag: String,
        #[arg(long, default_value = ".")]
        out: PathBuf,
        #[arg(long)]
        dry_run: bool,
    },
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

fn parse_sha256_sum(contents: &str, filename: &str) -> Option<String> {
    contents.lines().find_map(|line| {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            return None;
        }
        let mut parts = trimmed.split_whitespace();
        let hash = parts.next()?.to_ascii_lowercase();
        let raw_name = parts.next()?;
        let name = raw_name.strip_prefix('*').unwrap_or(raw_name);
        if name == filename && is_valid_sha256(&hash) {
            Some(hash)
        } else {
            None
        }
    })
}

fn source_matches_device(src: &str, dev_str: &str, dev_base: &str) -> bool {
    if src == dev_str {
        return true;
    }
    if dev_base.is_empty() {
        return false;
    }
    let prefix = format!("/dev/{dev_base}");
    let Some(rest) = src.strip_prefix(&prefix) else {
        return false;
    };
    if rest.is_empty() {
        return true;
    }
    let bytes = rest.as_bytes();
    bytes[0].is_ascii_digit() || (bytes[0] == b'p' && bytes.len() > 1 && bytes[1].is_ascii_digit())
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
        source_matches_device(src, dev_str.as_ref(), dev_base)
    })
}

fn check_linux_block_safety(device: &str, min_bytes: u64) -> Result<PathBuf, String> {
    let canon =
        fs::canonicalize(device).map_err(|e| format!("cannot resolve device `{device}`: {e}"))?;
    let base = canon
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("invalid device path: {}", canon.display()))?;

    // Reject partitions (flash whole removable block device only) and loop/nvme/dm system disks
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
    let size_sectors = fs::read_to_string(sys_dir.join("size"))
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .ok_or_else(|| {
            format!(
                "Safety guard: cannot read capacity for `{}`.",
                canon.display()
            )
        })?;
    let device_bytes = size_sectors.saturating_mul(512);
    if device_bytes < min_bytes {
        return Err(format!(
            "Safety guard: `{}` ({}) is smaller than the ISO ({}).",
            canon.display(),
            format_bytes(device_bytes),
            format_bytes(min_bytes)
        ));
    }
    if is_mounted_linux(&canon) {
        return Err(format!(
            "Refusing to flash mounted device `{}`. Unmount all partitions first.",
            canon.display()
        ));
    }
    Ok(canon)
}

#[cfg(target_os = "macos")]
fn check_non_linux_block_safety(device: &str, min_bytes: u64) -> Result<PathBuf, String> {
    let dev = device.trim();
    let suffix = dev
        .strip_prefix("/dev/rdisk")
        .or_else(|| dev.strip_prefix("/dev/disk"))
        .ok_or_else(|| {
            format!("Safety guard: `{dev}` must be a whole macOS disk path like /dev/rdisk2.")
        })?;
    if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!(
            "Safety guard: `{dev}` is not a whole disk (do not pass a partition slice like disk2s1)."
        ));
    }
    if suffix == "0" {
        return Err("Safety guard: refusing to touch internal boot disk 0.".into());
    }
    let info_target = format!("/dev/disk{suffix}");
    let out = Command::new("diskutil")
        .args(["info", &info_target])
        .output()
        .map_err(|e| format!("failed to run diskutil info: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Safety guard: diskutil could not inspect `{info_target}`."
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let is_external =
        text.contains("External") || text.contains("Removable Media:           Removable");
    if !is_external {
        return Err(format!(
            "Safety guard: `{info_target}` does not appear to be an external/removable USB disk."
        ));
    }
    if text.contains("Mounted:                   Yes") {
        return Err(format!(
            "Refusing to flash mounted disk `{info_target}`. Run `diskutil unmountDisk {info_target}` first."
        ));
    }
    if let Some(bytes_line) = text.lines().find(|l| l.contains("Disk Size:")) {
        if let Some(idx) = bytes_line.find('(') {
            let num: String = bytes_line[idx + 1..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if let Ok(cap) = num.parse::<u64>() {
                if cap < min_bytes {
                    return Err(format!(
                        "Safety guard: `{info_target}` ({}) is smaller than the ISO ({}).",
                        format_bytes(cap),
                        format_bytes(min_bytes)
                    ));
                }
            }
        }
    }
    Ok(PathBuf::from(dev))
}

#[cfg(target_os = "windows")]
fn check_non_linux_block_safety(device: &str, min_bytes: u64) -> Result<PathBuf, String> {
    let dev = device.trim();
    let num = dev.strip_prefix("\\\\.\\PhysicalDrive").ok_or_else(|| {
        format!(
            "Safety guard: `{dev}` must match \\\\.\\PhysicalDriveN (e.g. \\\\.\\PhysicalDrive1)."
        )
    })?;
    if num.is_empty() || !num.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("Safety guard: invalid Windows disk path `{dev}`."));
    }
    if num == "0" {
        return Err("Safety guard: refusing to touch PhysicalDrive0.".into());
    }
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "$d = Get-Disk -Number ([int]$env:VPR_DISK_NUM) -ErrorAction Stop; if ($d.BusType -ne 'USB' -or $d.IsBoot -or $d.IsSystem) { exit 2 }; Write-Output $d.Size",
        ])
        .env("VPR_DISK_NUM", num)
        .output()
        .map_err(|e| format!("failed to run PowerShell Get-Disk safety check: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Safety guard: `{dev}` is not verified as a non-system USB disk."
        ));
    }
    let size_bytes: u64 = String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse()
        .map_err(|_| format!("Safety guard: cannot read capacity for `{dev}`."))?;
    if size_bytes < min_bytes {
        return Err(format!(
            "Safety guard: `{dev}` ({}) is smaller than the ISO ({}).",
            format_bytes(size_bytes),
            format_bytes(min_bytes)
        ));
    }
    Ok(PathBuf::from(dev))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn check_non_linux_block_safety(device: &str, _min_bytes: u64) -> Result<PathBuf, String> {
    Err(format!(
        "Safety guard: raw USB flashing is not verified on this OS for `{device}`."
    ))
}

fn list_devices() {
    print_banner("Removable Device Scan");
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
    print_banner(&format!("Download Release {tag}"));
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

    let iso_part = out_dir.join(format!("{iso_name}.part"));
    let sum_part = out_dir.join("SHA256SUMS.txt.part");
    let downloads = [
        (1, "Downloading ISO image", &iso_url, &iso_part),
        (2, "Downloading SHA256SUMS.txt", &sum_url, &sum_part),
    ];
    for (step, label, url, dest) in downloads {
        print_step(step, 3, &format!("{label}: {url}"));
        let started = Instant::now();
        let mut cmd = Command::new("curl");
        cmd.args([
            "-fL",
            "--proto",
            "=https",
            "--tlsv1.2",
            "--connect-timeout",
            "15",
            "--retry",
            "3",
            "--retry-delay",
            "2",
            "--retry-connrefused",
        ]);
        if use_color() {
            cmd.arg("--progress-bar");
        } else {
            cmd.args(["--silent", "--show-error"]);
        }
        let status = cmd
            .arg("-o")
            .arg(dest)
            .arg(url)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .map_err(|e| {
                let _ = fs::remove_file(&iso_part);
                let _ = fs::remove_file(&sum_part);
                format!("failed to run curl: {e}")
            })?;
        if !status.success() {
            let _ = fs::remove_file(&iso_part);
            let _ = fs::remove_file(&sum_part);
            return Err(format!("download failed for {url}"));
        }
        let elapsed = started.elapsed().as_secs_f64().max(0.001);
        if let Ok(meta) = fs::metadata(dest) {
            let rate = meta.len() as f64 / elapsed;
            print_ok(&format!(
                "downloaded {} ({} in {:.1}s, {}/s)",
                dest.display(),
                format_bytes(meta.len()),
                elapsed,
                format_bytes(rate as u64)
            ));
        }
    }

    let sums = fs::read_to_string(&sum_part).map_err(|e| {
        let _ = fs::remove_file(&iso_part);
        let _ = fs::remove_file(&sum_part);
        format!("failed to read {}: {e}", sum_part.display())
    })?;
    let expected = parse_sha256_sum(&sums, &iso_name).ok_or_else(|| {
        let _ = fs::remove_file(&iso_part);
        let _ = fs::remove_file(&sum_part);
        format!("SHA256SUMS.txt did not contain an exact entry for {iso_name}")
    })?;

    print_step(3, 3, "Verifying SHA-256 checksum...");
    let verify_start = Instant::now();
    if let Err(e) = verify_iso_sha256(&iso_part, &expected) {
        let _ = fs::remove_file(&iso_part);
        let _ = fs::remove_file(&sum_part);
        return Err(e);
    }
    let verify_secs = verify_start.elapsed().as_secs_f64().max(0.001);
    let iso_bytes = fs::metadata(&iso_part).map(|m| m.len()).unwrap_or(0);
    if iso_bytes == 0 {
        let _ = fs::remove_file(&iso_part);
        let _ = fs::remove_file(&sum_part);
        return Err("downloaded ISO is empty (0 bytes)".into());
    }
    fs::rename(&iso_part, &iso_path).map_err(|e| {
        let _ = fs::remove_file(&iso_part);
        let _ = fs::remove_file(&sum_part);
        format!("failed to finalize {}: {e}", iso_path.display())
    })?;
    fs::rename(&sum_part, &sum_path).map_err(|e| {
        let _ = fs::remove_file(&sum_part);
        format!("failed to finalize {}: {e}", sum_path.display())
    })?;
    print_ok(&format!(
        "verified {} in {:.1}s ({}/s) — SHA-256: {expected}",
        iso_path.display(),
        verify_secs,
        format_bytes((iso_bytes as f64 / verify_secs) as u64)
    ));
    Ok(())
}

fn flash_iso(
    iso: &Path,
    device: &str,
    confirm: &str,
    sha256: &str,
    dry_run: bool,
) -> Result<(), String> {
    print_banner("Verified USB Flasher");
    if !iso.is_file() {
        return Err(format!("ISO not found: {}", iso.display()));
    }
    if !confirm_exact_device(device, confirm) {
        return Err(format!(
            "Safety check failed: pass --confirm with the exact device name (`{device}` or its basename). Words like `yes` are rejected."
        ));
    }

    let total_bytes = fs::metadata(iso)
        .map_err(|e| format!("failed to stat ISO: {e}"))?
        .len();
    if total_bytes == 0 {
        return Err(format!("ISO is empty (0 bytes): {}", iso.display()));
    }

    print_step(1, 4, "Verifying ISO SHA-256 before writing...");
    let verify_start = Instant::now();
    verify_iso_sha256(iso, sha256)?;
    let verify_secs = verify_start.elapsed().as_secs_f64().max(0.001);
    print_ok(&format!(
        "SHA-256 verified ({} in {:.1}s, {}/s)",
        format_bytes(total_bytes),
        verify_secs,
        format_bytes((total_bytes as f64 / verify_secs) as u64)
    ));

    print_step(2, 4, "Checking block device safety guards...");
    #[cfg(target_os = "linux")]
    let target_path = check_linux_block_safety(device, total_bytes)?;
    #[cfg(not(target_os = "linux"))]
    let target_path = check_non_linux_block_safety(device, total_bytes)?;
    print_ok(&format!(
        "target `{}` passed safety checks",
        target_path.display()
    ));

    if dry_run {
        println!(
            "[dry-run] SAFE TO FLASH: {} ({}) -> {}",
            iso.display(),
            format_bytes(total_bytes),
            target_path.display()
        );
        println!("[dry-run] zero bytes written.");
        return Ok(());
    }

    print_step(
        3,
        4,
        &format!(
            "Writing {} to {}...",
            format_bytes(total_bytes),
            target_path.display()
        ),
    );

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
    let color = use_color();
    let flash_start = Instant::now();
    loop {
        let n = src.read(&mut buf).map_err(|e| format!("read error: {e}"))?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n])
            .map_err(|e| format!("write error on `{}`: {e}", target_path.display()))?;
        written += n as u64;
        let elapsed = flash_start.elapsed().as_secs_f64().max(0.001);
        let rate = written as f64 / elapsed;
        let line = format_progress_line("Flashing", written, total_bytes, rate, 22, color);
        if color {
            print!("\r{line}");
        } else if written == total_bytes || (written % (64 * 1024 * 1024) < CHUNK_BYTES as u64) {
            println!("{line}");
        }
        let _ = io::stdout().flush();
    }
    if color {
        println!();
    }

    print_step(
        4,
        4,
        &format!("Syncing write buffers to {}...", target_path.display()),
    );
    dst.sync_all()
        .map_err(|e| format!("failed to flush `{}`: {e}", target_path.display()))?;

    let total_secs = flash_start.elapsed().as_secs_f64().max(0.001);
    let avg_rate = written as f64 / total_secs;
    print_ok(&format!(
        "Flashed {} to {} ({} in {:.1}s, avg {}/s)",
        iso.display(),
        target_path.display(),
        format_bytes(written),
        total_secs,
        format_bytes(avg_rate as u64)
    ));
    println!(
        "\n{}",
        format_next_steps_card(&target_path.display().to_string(), color)
    );
    Ok(())
}

fn shim_setup(apply: bool, dry_run: bool) -> Result<(), String> {
    let efi = Path::new("/sys/firmware/efi").exists();
    print_banner("Secure Boot shim & vprboot Setup");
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
        println!("\nRunning read-only `sbctl status` check (keys are never auto-enrolled)...");
        match Command::new("sbctl").arg("status").status() {
            Ok(s) if s.success() => {}
            Ok(s) => println!("  sbctl status exited with {s}"),
            Err(_) => println!("  sbctl not installed — install with step 1 above."),
        }
    } else if dry_run {
        println!("\n[dry-run] no keys created or enrolled.");
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UsbDrive {
    device: String,
    name: String,
    size_bytes: u64,
}

#[allow(dead_code)]
fn parse_lsblk_usb_lines(output: &str) -> Vec<UsbDrive> {
    let mut drives = Vec::new();
    for line in output.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 4 {
            continue;
        }
        let dev_name = tokens[0];
        if dev_name.starts_with("loop")
            || dev_name.starts_with("nvme")
            || dev_name.starts_with("dm-")
        {
            continue;
        }
        let Ok(size_bytes) = tokens[1].parse::<u64>() else {
            continue;
        };
        if size_bytes == 0 {
            continue;
        }
        // `lsblk -dn -b -o NAME,SIZE,TRAN,RM,RO,MODEL` may leave TRAN blank on some devices.
        let (rm, ro, model_tokens) = if tokens.len() >= 5
            && matches!(tokens[3], "0" | "1")
            && matches!(tokens[4], "0" | "1")
            && !matches!(tokens[2], "0" | "1")
        {
            (tokens[3], tokens[4], &tokens[5..])
        } else if matches!(tokens[2], "0" | "1") && matches!(tokens[3], "0" | "1") {
            (tokens[2], tokens[3], &tokens[4..])
        } else {
            continue;
        };
        if rm != "1" || ro != "0" {
            continue;
        }
        let model = model_tokens.join(" ");
        let name = if model.trim().is_empty() {
            "USB Drive".to_string()
        } else {
            model.trim().to_string()
        };
        drives.push(UsbDrive {
            device: format!("/dev/{dev_name}"),
            name,
            size_bytes,
        });
    }
    drives
}

#[allow(dead_code)]
fn parse_windows_usb_lines(output: &str) -> Vec<UsbDrive> {
    let mut drives = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.splitn(3, '|');
        let Some(num) = parts.next().map(str::trim) else {
            continue;
        };
        let Some(size_str) = parts.next().map(str::trim) else {
            continue;
        };
        let friendly = parts.next().map(str::trim).unwrap_or("");
        if num.is_empty() || !num.bytes().all(|b| b.is_ascii_digit()) || num == "0" {
            continue;
        }
        let Ok(size_bytes) = size_str.parse::<u64>() else {
            continue;
        };
        if size_bytes == 0 {
            continue;
        }
        let name = if friendly.is_empty() {
            "USB Drive".to_string()
        } else {
            friendly.to_string()
        };
        drives.push(UsbDrive {
            device: format!("\\\\.\\PhysicalDrive{num}"),
            name,
            size_bytes,
        });
    }
    drives
}

#[cfg(target_os = "linux")]
fn detect_usb_drives() -> Result<Vec<UsbDrive>, String> {
    let out = Command::new("lsblk")
        .args(["-dn", "-b", "-o", "NAME,SIZE,TRAN,RM,RO,MODEL"])
        .output()
        .map_err(|e| format!("Could not scan for USB drives: {e}"))?;
    if !out.status.success() {
        return Err("Could not scan for USB drives on this system.".into());
    }
    Ok(parse_lsblk_usb_lines(&String::from_utf8_lossy(&out.stdout)))
}

#[cfg(target_os = "windows")]
fn detect_usb_drives() -> Result<Vec<UsbDrive>, String> {
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-Disk | Where-Object {$_.BusType -eq 'USB' -and -not $_.IsBoot -and -not $_.IsSystem} | ForEach-Object { \"$($_.Number)|$($_.Size)|$($_.FriendlyName)\" }",
        ])
        .output()
        .map_err(|e| format!("Could not scan for USB drives: {e}"))?;
    if !out.status.success() {
        return Err("Could not scan for USB drives on this system.".into());
    }
    Ok(parse_windows_usb_lines(&String::from_utf8_lossy(
        &out.stdout,
    )))
}

#[cfg(target_os = "macos")]
fn detect_usb_drives() -> Result<Vec<UsbDrive>, String> {
    let out = Command::new("diskutil")
        .args(["list", "external", "physical"])
        .output()
        .map_err(|e| format!("Could not scan for USB drives: {e}"))?;
    if !out.status.success() {
        return Err("Could not scan for USB drives on this system.".into());
    }
    let mut drives = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("/dev/disk") else {
            continue;
        };
        let suffix: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if suffix.is_empty() || suffix == "0" {
            continue;
        }
        let info_target = format!("/dev/disk{suffix}");
        let Ok(info) = Command::new("diskutil")
            .args(["info", &info_target])
            .output()
        else {
            continue;
        };
        if !info.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&info.stdout);
        let name = text
            .lines()
            .find_map(|l| l.split_once("Device / Media Name:"))
            .map(|(_, v)| v.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "USB Drive".to_string());
        let size_bytes = text
            .lines()
            .find(|l| l.contains("Disk Size:"))
            .and_then(|l| l.find('(').map(|idx| &l[idx + 1..]))
            .map(|s| {
                s.chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
            })
            .and_then(|num| num.parse::<u64>().ok())
            .unwrap_or(0);
        if size_bytes > 0 {
            drives.push(UsbDrive {
                device: format!("/dev/rdisk{suffix}"),
                name,
                size_bytes,
            });
        }
    }
    Ok(drives)
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn detect_usb_drives() -> Result<Vec<UsbDrive>, String> {
    Ok(Vec::new())
}

#[cfg(target_os = "linux")]
fn mounted_sources_for_device(canon_device: &Path) -> Result<Vec<String>, String> {
    let mounts = fs::read_to_string("/proc/mounts")
        .map_err(|_| "Could not check whether the USB drive is currently in use.".to_string())?;
    let dev_str = canon_device.to_string_lossy();
    let dev_base = canon_device
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let mut sources = Vec::new();
    for line in mounts.lines() {
        let src = line.split_whitespace().next().unwrap_or("");
        if source_matches_device(src, dev_str.as_ref(), dev_base)
            && !sources.iter().any(|s| s == src)
        {
            sources.push(src.to_string());
        }
    }
    Ok(sources)
}

#[cfg(target_os = "linux")]
fn prepare_drive_for_write(device: &str) -> Result<(), String> {
    let canon =
        fs::canonicalize(device).map_err(|e| format!("Could not locate `{device}`: {e}"))?;
    let mounted = mounted_sources_for_device(&canon)?;
    if mounted.is_empty() {
        return Ok(());
    }
    println!("Unmounting {} before writing...", canon.display());
    for src in &mounted {
        let status = Command::new("umount").arg(src).status();
        match status {
            Ok(s) if s.success() => {}
            _ => {
                return Err(format!(
                    "Could not unmount `{src}`. Close any open files or file manager windows using this USB drive, or run again with sudo."
                ));
            }
        }
    }
    if is_mounted_linux(&canon) {
        return Err(format!(
            "`{}` is still in use. Close any open files using this USB drive and try again.",
            canon.display()
        ));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn prepare_drive_for_write(device: &str) -> Result<(), String> {
    let suffix = device
        .trim()
        .strip_prefix("/dev/rdisk")
        .or_else(|| device.trim().strip_prefix("/dev/disk"));
    if let Some(num) = suffix {
        let target = format!("/dev/disk{num}");
        println!("Unmounting {target} before writing...");
        let status = Command::new("diskutil")
            .args(["unmountDisk", &target])
            .status();
        match status {
            Ok(s) if s.success() => {}
            _ => {
                return Err(format!(
                    "Could not unmount `{target}`. Close any Finder windows using this USB drive and try again."
                ));
            }
        }
    }
    Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn prepare_drive_for_write(_device: &str) -> Result<(), String> {
    // On Windows, never auto-force Clear-Disk or offline without explicit user action;
    // fail-closed safety checks in flash_iso remain enforced.
    Ok(())
}

fn prompt_line(prompt: &str) -> Result<String, String> {
    print!("{prompt}");
    io::stdout()
        .flush()
        .map_err(|e| format!("Could not display prompt: {e}"))?;
    let mut input = String::new();
    let n = io::stdin()
        .read_line(&mut input)
        .map_err(|e| format!("Could not read response: {e}"))?;
    if n == 0 {
        return Err("Cancelled (no input received).".into());
    }
    Ok(input.trim().to_string())
}

fn auto_create(tag: &str, out_dir: &Path, dry_run: bool) -> Result<(), String> {
    if !valid_tag(tag) {
        return Err(format!("invalid release tag `{tag}`"));
    }
    print_banner("USB Media Creator");

    print_step(1, 5, "Looking for connected USB drives...");
    let drives = detect_usb_drives()?;
    if drives.is_empty() {
        println!("No removable USB drives were found.");
        println!("Plug in a USB drive (at least 4 GiB) and run `vpr-media` again.");
        return Ok(());
    }

    print_step(2, 5, "Choose your USB drive");
    for (i, d) in drives.iter().enumerate() {
        println!(
            "  {}. {} ({})  [{}]",
            i + 1,
            d.name,
            format_bytes(d.size_bytes),
            d.device
        );
    }
    let choice_str = prompt_line(&format!(
        "Select a drive [1-{}] (or press Enter to cancel): ",
        drives.len()
    ))?;
    if choice_str.is_empty() {
        println!("Cancelled. No changes were made.");
        return Ok(());
    }
    let choice_idx: usize = choice_str
        .parse()
        .ok()
        .filter(|&n| n >= 1 && n <= drives.len())
        .ok_or_else(|| "Invalid selection. No changes were made.".to_string())?;
    let chosen = &drives[choice_idx - 1];
    print_ok(&format!(
        "Selected {} ({}) [{}]",
        chosen.name,
        format_bytes(chosen.size_bytes),
        chosen.device
    ));

    print_step(3, 5, &format!("Preparing VapourOS {tag}..."));
    let iso_name = iso_name_for_tag(tag);
    let iso_path = out_dir.join(&iso_name);
    let sum_path = out_dir.join("SHA256SUMS.txt");

    let mut expected_sha = sum_path
        .is_file()
        .then(|| fs::read_to_string(&sum_path).ok())
        .flatten()
        .and_then(|sums| parse_sha256_sum(&sums, &iso_name))
        .or_else(|| {
            if tag == DEFAULT_RELEASE_TAG {
                Some(DEFAULT_ISO_SHA256.to_string())
            } else {
                None
            }
        });

    let iso_already_verified = if iso_path.is_file() {
        if let Some(ref sha) = expected_sha {
            verify_iso_sha256(&iso_path, sha).is_ok()
        } else {
            false
        }
    } else {
        false
    };

    if iso_already_verified {
        print_ok(&format!(
            "Using verified image already at {} (download skipped)",
            iso_path.display()
        ));
    } else {
        download_release(tag, out_dir, dry_run)?;
        if !dry_run {
            let sums = fs::read_to_string(&sum_path)
                .map_err(|e| format!("Could not read {}: {e}", sum_path.display()))?;
            expected_sha = Some(parse_sha256_sum(&sums, &iso_name).ok_or_else(|| {
                format!("SHA256SUMS.txt did not contain an exact entry for {iso_name}")
            })?);
        }
    }

    print_step(4, 5, "Confirm target USB drive");
    println!(
        "Everything on {} ({}) [{}] will be erased.",
        chosen.name,
        format_bytes(chosen.size_bytes),
        chosen.device
    );
    let confirm = prompt_line(&format!(
        "Type `{}` to continue (or press Enter to cancel): ",
        chosen.device
    ))?;
    if confirm.is_empty() {
        println!("Cancelled. No changes were made.");
        return Ok(());
    }
    if !confirm_exact_device(&chosen.device, &confirm) {
        return Err(format!(
            "Confirmation did not match `{}`. No changes were made.",
            chosen.device
        ));
    }

    print_step(5, 5, &format!("Writing VapourOS to {}...", chosen.name));
    if dry_run && !iso_path.is_file() {
        println!(
            "[dry-run] Would write {} to {} ({}). No files were downloaded or written.",
            iso_path.display(),
            chosen.name,
            chosen.device
        );
        return Ok(());
    }

    if !dry_run {
        prepare_drive_for_write(&chosen.device)?;
    }

    let sha = expected_sha
        .as_deref()
        .ok_or_else(|| "Missing expected checksum for VapourOS image.".to_string())?;
    flash_iso(&iso_path, &chosen.device, &confirm, sha, dry_run)
}

fn print_guide() {
    let iso_name = iso_name_for_tag(DEFAULT_RELEASE_TAG);
    print_banner("Bootable USB Guide (Any OS -> Live ISO)");
    println!("Guided mode (recommended — Linux, macOS, or Windows):");
    println!("   vpr-media");
    println!();
    println!("Manual steps:");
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
        None => auto_create(DEFAULT_RELEASE_TAG, Path::new("."), false),
        Some(Cmd::Auto { tag, out, dry_run }) => auto_create(&tag, &out, dry_run),
        Some(Cmd::List) => {
            list_devices();
            Ok(())
        }
        Some(Cmd::Download { tag, out, dry_run }) => download_release(&tag, &out, dry_run),
        Some(Cmd::Verify { iso, sha256 }) => {
            print_banner("SHA-256 Image Verification");
            let started = Instant::now();
            verify_iso_sha256(&iso, &sha256).map(|()| {
                let secs = started.elapsed().as_secs_f64().max(0.001);
                let size = fs::metadata(&iso).map(|m| m.len()).unwrap_or(0);
                print_ok(&format!(
                    "SHA-256 verified for {} ({} in {:.1}s, {}/s)",
                    iso.display(),
                    format_bytes(size),
                    secs,
                    format_bytes((size as f64 / secs) as u64)
                ));
            })
        }
        Some(Cmd::Flash {
            iso,
            device,
            confirm,
            sha256,
            dry_run,
        }) => flash_iso(&iso, &device, &confirm, &sha256, dry_run),
        Some(Cmd::ShimSetup { apply, dry_run }) => shim_setup(apply, dry_run),
        Some(Cmd::Guide) => {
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

    #[test]
    fn banner_is_plain_ascii_when_non_tty() {
        let plain = format_banner("Test Step", false);
        assert!(plain.is_ascii());
        assert!(!plain.contains("\x1b["));
        assert!(plain.contains("Ship -> Rust -> Blood"));

        let styled = format_banner("Test Step", true);
        assert!(styled.contains("\x1b["));
        assert!(styled.contains("Ship"));
        assert!(styled.contains("Rust"));
        assert!(styled.contains("Blood"));
    }

    #[test]
    fn format_bytes_and_eta_are_readable() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KiB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MiB");
        assert_eq!(format_bytes(2 * 1024 * 1024 * 1024), "2.00 GiB");

        assert_eq!(format_eta(-1.0), "--:--");
        assert_eq!(format_eta(f64::NAN), "--:--");
        assert_eq!(format_eta(45.2), "00:45");
        assert_eq!(format_eta(125.0), "02:05");
        assert_eq!(format_eta(3840.0), "1h 04m");
    }

    #[test]
    fn format_progress_line_handles_normal_and_edge_cases() {
        let line = format_progress_line(
            "Flashing",
            512 * 1024 * 1024,
            1024 * 1024 * 1024,
            128.0 * 1024.0 * 1024.0,
            10,
            false,
        );
        assert!(line.contains("[#####-----]"));
        assert!(line.contains("50.0%"));
        assert!(line.contains("512.0 MiB / 1.00 GiB"));
        assert!(line.contains("128.0 MiB/s"));
        assert!(line.contains("ETA 00:04"));

        let zero = format_progress_line("Flashing", 0, 0, 0.0, 8, false);
        assert!(zero.contains("--/s"));
        assert!(zero.contains("ETA --:--"));
    }

    #[test]
    fn next_steps_card_covers_uefi_shim_and_install() {
        let plain = format_next_steps_card("/dev/sdb", false);
        assert!(plain.is_ascii());
        assert!(plain.contains("/dev/sdb"));
        assert!(plain.contains("UEFI Boot"));
        assert!(plain.contains("Fast Install"));
        assert!(plain.contains("vpr-media shim-setup"));
        assert!(plain.contains("sbctl enroll-keys --microsoft"));
    }

    #[test]
    fn parse_sha256_sum_requires_exact_filename() {
        let h = DEFAULT_ISO_SHA256;
        let bad = "0000000000000000000000000000000000000000000000000000000000000000";
        let sums = format!(
            "# comment vapouros-2.0.0-x86_64.iso\n\
             {bad}  vapouros-2.0.0-x86_64.iso.sig\n\
             {bad}  old-vapouros-2.0.0-x86_64.iso\n\
             {h} *vapouros-2.0.0-x86_64.iso\n"
        );
        assert_eq!(
            parse_sha256_sum(&sums, "vapouros-2.0.0-x86_64.iso").as_deref(),
            Some(h)
        );
        assert_eq!(parse_sha256_sum(&sums, "missing.iso"), None);
        assert_eq!(
            parse_sha256_sum(
                "not-a-hash  vapouros-2.0.0-x86_64.iso",
                "vapouros-2.0.0-x86_64.iso"
            ),
            None
        );
    }

    #[test]
    fn source_matches_device_avoids_prefix_collisions() {
        assert!(source_matches_device("/dev/sda", "/dev/sda", "sda"));
        assert!(source_matches_device("/dev/sda1", "/dev/sda", "sda"));
        assert!(source_matches_device(
            "/dev/mmcblk0p1",
            "/dev/mmcblk0",
            "mmcblk0"
        ));
        assert!(!source_matches_device("/dev/sdaa1", "/dev/sda", "sda"));
        assert!(!source_matches_device("/dev/sdb1", "/dev/sda", "sda"));
    }

    #[test]
    fn parse_lsblk_usb_lines_filters_removable_writable_usb_drives() {
        let sample = "\
sda     500107862016 sata 0 0 Samsung SSD 870
sdb      31029460992 usb  1 0 SanDisk Ultra
sdc      16000000000 usb  1 1 Locked USB
sdd      64000000000 usb  1 0
nvme0n1 1000204886016 nvme 0 0 WD Black
loop0     1073741824      1 0
dm-0    500000000000      1 0
mmcblk0  32000000000      1 0 SD Card
";
        let drives = parse_lsblk_usb_lines(sample);
        assert_eq!(
            drives,
            vec![
                UsbDrive {
                    device: "/dev/sdb".into(),
                    name: "SanDisk Ultra".into(),
                    size_bytes: 31_029_460_992,
                },
                UsbDrive {
                    device: "/dev/sdd".into(),
                    name: "USB Drive".into(),
                    size_bytes: 64_000_000_000,
                },
                UsbDrive {
                    device: "/dev/mmcblk0".into(),
                    name: "SD Card".into(),
                    size_bytes: 32_000_000_000,
                },
            ]
        );
    }

    #[test]
    fn parse_windows_usb_lines_maps_physical_drive_and_skips_drive_zero() {
        let sample = "\
0|512110190592|Internal Boot Disk\r
1|31029460992|SanDisk Ultra USB 3.0\r
2|64000000000|\r
bad|line
3|0|Zero Size
abc|16000000000|Invalid Number
";
        let drives = parse_windows_usb_lines(sample);
        assert_eq!(
            drives,
            vec![
                UsbDrive {
                    device: "\\\\.\\PhysicalDrive1".into(),
                    name: "SanDisk Ultra USB 3.0".into(),
                    size_bytes: 31_029_460_992,
                },
                UsbDrive {
                    device: "\\\\.\\PhysicalDrive2".into(),
                    name: "USB Drive".into(),
                    size_bytes: 64_000_000_000,
                },
            ]
        );
    }

    #[test]
    fn cli_without_subcommand_defaults_to_auto() {
        let cli = Cli::try_parse_from(["vpr-media"]).expect("parse bare vpr-media");
        assert!(cli.cmd.is_none());

        let cli_auto = Cli::try_parse_from(["vpr-media", "auto", "--dry-run"]).expect("parse auto");
        assert!(matches!(
            cli_auto.cmd,
            Some(Cmd::Auto { dry_run: true, .. })
        ));
    }
}
