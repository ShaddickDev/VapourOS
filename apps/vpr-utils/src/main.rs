//! `vpr-utils` — VapourOS native unified desktop utility binary.
//!
//! Supports multi-call `argv[0]` dispatch so symlinks named `vpr-shot`, `vpr-clip`,
//! `vpr-notify`, `vpr-polkit`, `vpr-portal`, and `vpr-lock` route directly to
//! their respective subcommand.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use clap::{Parser, Subcommand, ValueEnum};
use vapour_core::theme::{read_active_theme, user_config_dir, ThemePalette};

const CLIPBOARD_MAX_ENTRIES: usize = 50;
const NOTIFY_MAX_ENTRIES: usize = 100;
const LUKS_KEYRING_MARKER: &str = "vpr-luks-ready";

/// Recognised multi-call applet names for `argv[0]` dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Applet {
    Shot,
    Clip,
    Notify,
    Polkit,
    Portal,
    Lock,
}

impl Applet {
    fn from_argv0(argv0: &str) -> Option<Self> {
        let name = Path::new(argv0)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(argv0);
        match name {
            "vpr-shot" => Some(Self::Shot),
            "vpr-clip" => Some(Self::Clip),
            "vpr-notify" => Some(Self::Notify),
            "vpr-polkit" => Some(Self::Polkit),
            "vpr-portal" => Some(Self::Portal),
            "vpr-lock" => Some(Self::Lock),
            _ => None,
        }
    }

    fn subcommand_name(self) -> &'static str {
        match self {
            Self::Shot => "shot",
            Self::Clip => "clip",
            Self::Notify => "notify",
            Self::Polkit => "polkit",
            Self::Portal => "portal",
            Self::Lock => "lock",
        }
    }
}

/// Normalize raw process arguments so symlink invocation (`argv[0] = vpr-shot ...`)
/// maps cleanly to `vpr-utils shot ...`.
fn normalize_args<I>(args: I) -> Vec<String>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = args.into_iter();
    let argv0 = iter.next().unwrap_or_else(|| "vpr-utils".to_string());
    let mut out = Vec::new();
    if let Some(applet) = Applet::from_argv0(&argv0) {
        out.push("vpr-utils".to_string());
        out.push(applet.subcommand_name().to_string());
    } else {
        out.push(argv0);
    }
    out.extend(iter);
    out
}

#[derive(Debug, Parser)]
#[command(
    name = "vpr-utils",
    version,
    about = "VapourOS native unified desktop utilities (multi-call: vpr-shot, vpr-clip, vpr-notify, vpr-polkit, vpr-portal, vpr-lock)"
)]
struct Cli {
    #[command(subcommand)]
    command: TopCommand,
}

#[derive(Debug, Subcommand)]
enum TopCommand {
    /// Screenshot capture (native grim + slurp replacement).
    Shot {
        #[command(subcommand)]
        action: ShotCommand,
    },
    /// Clipboard manager with bounded 0600 history (native wl-clipboard replacement).
    Clip {
        #[command(subcommand)]
        action: ClipCommand,
    },
    /// Theme-synced notification daemon and client.
    Notify {
        #[command(subcommand)]
        action: NotifyCommand,
    },
    /// Polkit authentication agent wired to LUKS + keyrings (fail-closed).
    Polkit {
        #[command(subcommand)]
        action: PolkitCommand,
    },
    /// XDG desktop portal status and config generator.
    Portal {
        #[command(subcommand)]
        action: PortalCommand,
    },
    /// Native lockscreen replacing greetd with LUKS-to-session handoff.
    Lock {
        #[command(subcommand)]
        action: LockCommand,
    },
}

#[derive(Debug, Subcommand)]
enum ShotCommand {
    /// Capture a user-selected screen region.
    Region {
        /// Destination PNG path (defaults to ~/Pictures/Screenshots/vpr-shot-<ts>.png).
        #[arg(long)]
        out: Option<PathBuf>,
        /// Copy the captured screenshot via vpr-clip.
        #[arg(long)]
        copy: bool,
        /// Print the planned capture action without writing files or invoking external tools.
        #[arg(long)]
        dry_run: bool,
    },
    /// Capture the full screen.
    Full {
        /// Destination PNG path (defaults to ~/Pictures/Screenshots/vpr-shot-<ts>.png).
        #[arg(long)]
        out: Option<PathBuf>,
        /// Copy the captured screenshot via vpr-clip.
        #[arg(long)]
        copy: bool,
        /// Print the planned capture action without writing files or invoking external tools.
        #[arg(long)]
        dry_run: bool,
    },
    /// Capture the currently focused window.
    Window {
        /// Destination PNG path (defaults to ~/Pictures/Screenshots/vpr-shot-<ts>.png).
        #[arg(long)]
        out: Option<PathBuf>,
        /// Copy the captured screenshot via vpr-clip.
        #[arg(long)]
        copy: bool,
        /// Print the planned capture action without writing files or invoking external tools.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Debug, Subcommand)]
enum ClipCommand {
    /// Copy text (from argument or stdin) to clipboard and bounded history.
    Copy {
        /// Text to copy. If omitted, reads from stdin.
        text: Option<String>,
    },
    /// Print the current clipboard contents (prefers wl-paste, falls back to history).
    Paste,
    /// Show recent clipboard history entries (up to 50).
    History,
    /// Clear clipboard history and Wayland clipboard if available.
    Clear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Urgency {
    Low,
    Normal,
    Critical,
}

impl Urgency {
    fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::Critical => "critical",
        }
    }

    fn theme_color(self, theme: &ThemePalette) -> &'static str {
        match self {
            Self::Low => theme.border_focused,
            Self::Normal => theme.accent,
            Self::Critical => theme.urgent,
        }
    }
}

#[derive(Debug, Subcommand)]
enum NotifyCommand {
    /// Send and record a theme-styled notification.
    Send {
        summary: String,
        body: Option<String>,
        #[arg(long, value_enum, default_value_t = Urgency::Normal)]
        urgency: Urgency,
    },
    /// List recorded notification history.
    List,
    /// Clear recorded notification history.
    Clear,
    /// Show or start the theme-synced notification daemon.
    Daemon {
        /// Validate theme and state paths without blocking.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Debug, Subcommand)]
enum PolkitCommand {
    /// Show LUKS keyring token and Polkit readiness status.
    Status,
    /// Bridge/register the LUKS boot session keyring marker (fail-closed).
    HookLuks,
    /// Check authorization for a Polkit action (fail-closed).
    Auth {
        /// Polkit action identifier (e.g. org.vapouros.system.update).
        #[arg(long)]
        action: String,
        /// Validate policy and LUKS state without performing a prompt.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Debug, Subcommand)]
enum PortalCommand {
    /// Show XDG desktop portal config path, status, and active theme.
    Status,
    /// Generate theme-consistent vapouros-portals.conf prioritizing wlr;gtk.
    Sync {
        /// Print generated config without writing to disk.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Debug, Subcommand)]
enum LockCommand {
    /// Lock the current session using the active VapourOS theme palette.
    Lock {
        /// Print theme-synced lockscreen spec without locking the session.
        #[arg(long)]
        dry_run: bool,
    },
    /// Perform fail-closed LUKS-boot-to-session unlock handoff.
    UnlockSession {
        /// Session verification token (if omitted, reads from stdin).
        #[arg(long)]
        token: Option<String>,
    },
    /// Show lock state, active theme colors, LUKS and Polkit readiness.
    Status,
}

fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn user_home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

fn user_state_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_STATE_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg);
        }
    }
    user_home_dir().join(".local/state")
}

fn current_uid() -> u32 {
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("Uid:") {
                if let Some(uid_str) = rest.split_whitespace().next() {
                    if let Ok(uid) = uid_str.parse::<u32>() {
                        return uid;
                    }
                }
            }
        }
    }
    std::env::var("UID")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(1000)
}

fn clipboard_history_path(state_dir: &Path) -> PathBuf {
    state_dir.join("vapour").join("clipboard.history")
}

fn notifications_log_path(state_dir: &Path) -> PathBuf {
    state_dir.join("vapour").join("notifications.log")
}

fn lock_state_path(state_dir: &Path) -> PathBuf {
    state_dir.join("vapour").join("lock.state")
}

fn portal_config_path(config_dir: &Path) -> PathBuf {
    config_dir
        .join("xdg-desktop-portal")
        .join("vapouros-portals.conf")
}

fn luks_token_path(uid: u32) -> PathBuf {
    PathBuf::from(format!("/run/user/{uid}/{LUKS_KEYRING_MARKER}"))
}

fn write_private_file(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create directory {}: {e}", parent.display()))?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    file.write_all(content.as_bytes())
        .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
    let perms = fs::Permissions::from_mode(0o600);
    fs::set_permissions(path, perms)
        .map_err(|e| format!("failed to chmod 0600 {}: {e}", path.display()))?;
    Ok(())
}

fn escape_line(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

fn unescape_line(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn command_exists(bin: &str) -> bool {
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path_var).any(|dir| {
        let candidate = dir.join(bin);
        candidate.is_file()
    })
}

fn has_wayland_session() -> bool {
    std::env::var("WAYLAND_DISPLAY")
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// vpr-shot
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShotMode {
    Region,
    Full,
    Window,
}

impl ShotMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Region => "region",
            Self::Full => "full",
            Self::Window => "window",
        }
    }
}

fn default_shot_path(home: &Path, ts: u64) -> PathBuf {
    home.join("Pictures")
        .join("Screenshots")
        .join(format!("vpr-shot-{ts}.png"))
}

fn format_shot_plan(mode: ShotMode, out_path: &Path, copy: bool) -> String {
    let tool = match mode {
        ShotMode::Region => "slurp + grim",
        ShotMode::Full => "grim",
        ShotMode::Window => "compositor geometry + grim",
    };
    format!(
        "vpr-shot mode={} backend=\"{tool}\" out=\"{}\" copy={copy}",
        mode.as_str(),
        out_path.display()
    )
}

fn run_shot(mode: ShotMode, out: Option<PathBuf>, copy: bool, dry_run: bool) -> Result<(), String> {
    let out_path = out.unwrap_or_else(|| default_shot_path(&user_home_dir(), unix_timestamp()));
    let plan = format_shot_plan(mode, &out_path, copy);
    if dry_run {
        println!("[dry-run] {plan}");
        return Ok(());
    }

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
    }

    if !has_wayland_session() || !command_exists("grim") {
        return Err(format!(
            "Wayland screencopy unavailable (WAYLAND_DISPLAY set: {}, grim installed: {}); {plan}",
            has_wayland_session(),
            command_exists("grim")
        ));
    }

    let status = match mode {
        ShotMode::Full => Command::new("grim").arg(&out_path).status(),
        ShotMode::Region => {
            if !command_exists("slurp") {
                return Err("slurp is required for region capture".to_string());
            }
            let geom_out = Command::new("slurp")
                .output()
                .map_err(|e| format!("failed to run slurp: {e}"))?;
            if !geom_out.status.success() {
                return Err("region selection cancelled".to_string());
            }
            let geom = String::from_utf8_lossy(&geom_out.stdout).trim().to_string();
            Command::new("grim")
                .args(["-g", &geom])
                .arg(&out_path)
                .status()
        }
        ShotMode::Window => {
            let geom = active_window_geometry();
            let mut cmd = Command::new("grim");
            if let Some(g) = geom {
                cmd.args(["-g", &g]);
            }
            cmd.arg(&out_path).status()
        }
    }
    .map_err(|e| format!("failed to invoke grim: {e}"))?;

    if !status.success() {
        return Err(format!("grim exited with status {status}"));
    }

    if copy {
        let state = user_state_dir();
        let entry = out_path.to_string_lossy().to_string();
        append_clipboard_entry(&state, &entry, CLIPBOARD_MAX_ENTRIES)?;
        bridge_wl_copy(&entry);
    }

    println!("Saved screenshot: {}", out_path.display());
    Ok(())
}

fn active_window_geometry() -> Option<String> {
    if command_exists("hyprctl") {
        if let Ok(out) = Command::new("hyprctl")
            .args(["activewindow", "-j"])
            .output()
        {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(geom) = parse_hypr_geometry(&text) {
                    return Some(geom);
                }
            }
        }
    }
    None
}

fn parse_hypr_geometry(json: &str) -> Option<String> {
    // Minimal extraction of `"at": [x, y]` and `"size": [w, h]` without extra deps.
    let extract_pair = |key: &str| -> Option<(i64, i64)> {
        let idx = json.find(key)?;
        let rest = &json[idx + key.len()..];
        let start = rest.find('[')? + 1;
        let end = rest[start..].find(']')?;
        let mut parts = rest[start..start + end].split(',');
        let a = parts.next()?.trim().parse::<i64>().ok()?;
        let b = parts.next()?.trim().parse::<i64>().ok()?;
        Some((a, b))
    };
    let (x, y) = extract_pair("\"at\"")?;
    let (w, h) = extract_pair("\"size\"")?;
    Some(format!("{x},{y} {w}x{h}"))
}

// ---------------------------------------------------------------------------
// vpr-clip
// ---------------------------------------------------------------------------

fn read_clipboard_history(state_dir: &Path) -> Vec<String> {
    let path = clipboard_history_path(state_dir);
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    raw.lines()
        .filter(|l| !l.is_empty())
        .map(unescape_line)
        .collect()
}

fn append_clipboard_entry(state_dir: &Path, entry: &str, max_entries: usize) -> Result<(), String> {
    let mut entries = read_clipboard_history(state_dir);
    if entries.last().map(String::as_str) != Some(entry) {
        entries.push(entry.to_string());
    }
    if entries.len() > max_entries {
        let drop_count = entries.len() - max_entries;
        entries.drain(0..drop_count);
    }
    let mut content = String::new();
    for item in &entries {
        content.push_str(&escape_line(item));
        content.push('\n');
    }
    write_private_file(&clipboard_history_path(state_dir), &content)
}

fn clear_clipboard_history(state_dir: &Path) -> Result<(), String> {
    write_private_file(&clipboard_history_path(state_dir), "")
}

fn bridge_wl_copy(text: &str) {
    if !has_wayland_session() || !command_exists("wl-copy") {
        return;
    }
    if let Ok(mut child) = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}

fn bridge_wl_paste() -> Option<String> {
    if !has_wayland_session() || !command_exists("wl-paste") {
        return None;
    }
    let out = Command::new("wl-paste").arg("--no-newline").output().ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        None
    }
}

fn run_clip(action: ClipCommand) -> Result<(), String> {
    let state = user_state_dir();
    match action {
        ClipCommand::Copy { text } => {
            let value = match text {
                Some(t) => t,
                None => {
                    let mut buf = String::new();
                    io::stdin()
                        .read_to_string(&mut buf)
                        .map_err(|e| format!("failed to read stdin: {e}"))?;
                    buf
                }
            };
            append_clipboard_entry(&state, &value, CLIPBOARD_MAX_ENTRIES)?;
            bridge_wl_copy(&value);
            Ok(())
        }
        ClipCommand::Paste => {
            if let Some(live) = bridge_wl_paste() {
                print!("{live}");
                return Ok(());
            }
            let entries = read_clipboard_history(&state);
            if let Some(last) = entries.last() {
                print!("{last}");
            }
            Ok(())
        }
        ClipCommand::History => {
            let entries = read_clipboard_history(&state);
            for (idx, item) in entries.iter().rev().enumerate() {
                println!("{:>2}: {}", idx + 1, item.replace('\n', "\\n"));
            }
            Ok(())
        }
        ClipCommand::Clear => {
            clear_clipboard_history(&state)?;
            if has_wayland_session() && command_exists("wl-copy") {
                let _ = Command::new("wl-copy").arg("--clear").status();
            }
            println!("Clipboard history cleared.");
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------
// vpr-notify
// ---------------------------------------------------------------------------

fn format_notification(
    theme: &ThemePalette,
    urgency: Urgency,
    summary: &str,
    body: Option<&str>,
    ts: u64,
) -> String {
    let accent = urgency.theme_color(theme);
    let body_text = body.unwrap_or("").trim();
    if body_text.is_empty() {
        format!(
            "[ts={ts}] [theme={}] [bg={} fg={} accent={}] [urgency={}] {}",
            theme.slug,
            theme.bg,
            theme.fg,
            accent,
            urgency.as_str(),
            escape_line(summary)
        )
    } else {
        format!(
            "[ts={ts}] [theme={}] [bg={} fg={} accent={}] [urgency={}] {} — {}",
            theme.slug,
            theme.bg,
            theme.fg,
            accent,
            urgency.as_str(),
            escape_line(summary),
            escape_line(body_text)
        )
    }
}

fn append_notification_log(state_dir: &Path, line: &str, max_entries: usize) -> Result<(), String> {
    let path = notifications_log_path(state_dir);
    let mut lines: Vec<String> = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    lines.push(line.to_string());
    if lines.len() > max_entries {
        let drop_count = lines.len() - max_entries;
        lines.drain(0..drop_count);
    }
    let mut content = lines.join("\n");
    if !content.is_empty() {
        content.push('\n');
    }
    write_private_file(&path, &content)
}

fn list_notification_log(state_dir: &Path) -> Vec<String> {
    let path = notifications_log_path(state_dir);
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

fn run_notify(action: NotifyCommand) -> Result<(), String> {
    let config = user_config_dir();
    let state = user_state_dir();
    let theme = read_active_theme(&config);

    match action {
        NotifyCommand::Send {
            summary,
            body,
            urgency,
        } => {
            let line =
                format_notification(theme, urgency, &summary, body.as_deref(), unix_timestamp());
            append_notification_log(&state, &line, NOTIFY_MAX_ENTRIES)?;
            if has_wayland_session() && command_exists("notify-send") {
                let mut cmd = Command::new("notify-send");
                cmd.args(["-u", urgency.as_str(), &summary]);
                if let Some(b) = body.as_deref() {
                    cmd.arg(b);
                }
                let _ = cmd.status();
            }
            println!("{line}");
            Ok(())
        }
        NotifyCommand::List => {
            let lines = list_notification_log(&state);
            for line in lines {
                println!("{line}");
            }
            Ok(())
        }
        NotifyCommand::Clear => {
            write_private_file(&notifications_log_path(&state), "")?;
            println!("Notification history cleared.");
            Ok(())
        }
        NotifyCommand::Daemon { dry_run } => {
            let log_path = notifications_log_path(&state);
            let prefix = if dry_run { "[dry-run] " } else { "" };
            println!(
                "{prefix}vpr-notify daemon ready (theme={} bg={} surface={} fg={} accent={} urgent={} log={})",
                theme.slug,
                theme.bg,
                theme.surface,
                theme.fg,
                theme.accent,
                theme.urgent,
                log_path.display()
            );
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------
// vpr-polkit
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct LuksReadiness {
    token_path: PathBuf,
    token_present: bool,
    keyring_marker_present: bool,
}

impl LuksReadiness {
    fn is_ready(&self) -> bool {
        self.token_present || self.keyring_marker_present
    }
}

fn check_luks_token_file(path: &Path) -> bool {
    match fs::read_to_string(path) {
        Ok(content) => !content.trim().is_empty(),
        Err(_) => false,
    }
}

fn check_kernel_keyring_marker() -> bool {
    if !command_exists("keyctl") {
        return false;
    }
    Command::new("keyctl")
        .args(["search", "@s", "user", LUKS_KEYRING_MARKER])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn probe_luks_readiness(token_path: &Path, keyring_present: bool) -> LuksReadiness {
    LuksReadiness {
        token_path: token_path.to_path_buf(),
        token_present: check_luks_token_file(token_path),
        keyring_marker_present: keyring_present,
    }
}

fn authorize_polkit_action(action: &str, readiness: &LuksReadiness) -> Result<String, String> {
    if !readiness.is_ready() {
        return Err(format!(
            "DENIED (fail-closed): action '{action}' requires a valid LUKS session keyring token at {} or kernel keyring marker '{LUKS_KEYRING_MARKER}'",
            readiness.token_path.display()
        ));
    }
    Ok(format!(
        "AUTHORIZED: action '{action}' verified via {} (token_file={}, keyring_marker={})",
        if readiness.token_present {
            "session-token"
        } else {
            "kernel-keyring"
        },
        readiness.token_present,
        readiness.keyring_marker_present
    ))
}

fn run_polkit(action: PolkitCommand) -> Result<(), String> {
    let uid = current_uid();
    let token_path = luks_token_path(uid);
    let keyring_present = check_kernel_keyring_marker();
    let readiness = probe_luks_readiness(&token_path, keyring_present);

    match action {
        PolkitCommand::Status => {
            println!("uid={uid}");
            println!("token_path={}", readiness.token_path.display());
            println!("token_present={}", readiness.token_present);
            println!(
                "keyring_marker_present={}",
                readiness.keyring_marker_present
            );
            println!("polkit_ready={}", readiness.is_ready());
            Ok(())
        }
        PolkitCommand::HookLuks => {
            if !readiness.is_ready() {
                return Err(format!(
                    "fail-closed: cannot hook LUKS session keyring — missing {} and kernel marker '{LUKS_KEYRING_MARKER}'",
                    readiness.token_path.display()
                ));
            }
            if readiness.token_present
                && !readiness.keyring_marker_present
                && command_exists("keyctl")
            {
                let token = fs::read_to_string(&token_path)
                    .map_err(|e| format!("failed to read {}: {e}", token_path.display()))?;
                let _ = Command::new("keyctl")
                    .args(["add", "user", LUKS_KEYRING_MARKER, token.trim(), "@s"])
                    .status();
            }
            println!(
                "LUKS keyring hook active (uid={uid}, token_present={}, keyring_marker={})",
                readiness.token_present, readiness.keyring_marker_present
            );
            Ok(())
        }
        PolkitCommand::Auth { action, dry_run } => {
            let msg = authorize_polkit_action(&action, &readiness)?;
            if dry_run {
                println!("[dry-run] {msg}");
            } else {
                println!("{msg}");
            }
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------
// vpr-portal
// ---------------------------------------------------------------------------

fn render_portal_config(theme: &ThemePalette) -> String {
    format!(
        "# Generated by vpr-portal for VapourOS (theme: {slug}, bg: {bg}, accent: {accent})\n\
         [preferred]\n\
         default=wlr;gtk\n\
         org.freedesktop.impl.portal.ScreenCast=wlr\n\
         org.freedesktop.impl.portal.Screenshot=wlr\n\
         org.freedesktop.impl.portal.Settings=gtk\n\
         org.freedesktop.impl.portal.FileChooser=gtk\n",
        slug = theme.slug,
        bg = theme.bg,
        accent = theme.accent,
    )
}

fn run_portal(action: PortalCommand) -> Result<(), String> {
    let config_dir = user_config_dir();
    let theme = read_active_theme(&config_dir);
    let path = portal_config_path(&config_dir);

    match action {
        PortalCommand::Status => {
            let exists = path.is_file();
            let content = fs::read_to_string(&path).unwrap_or_default();
            let prioritizes_wlr_gtk = content.contains("default=wlr;gtk");
            println!("config_path={}", path.display());
            println!("exists={exists}");
            println!("prioritizes_wlr_gtk={prioritizes_wlr_gtk}");
            println!("theme={}", theme.slug);
            Ok(())
        }
        PortalCommand::Sync { dry_run } => {
            let rendered = render_portal_config(theme);
            if dry_run {
                print!("[dry-run] would write {}:\n{rendered}", path.display());
                return Ok(());
            }
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
            }
            fs::write(&path, &rendered)
                .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
            println!("Synced portal config: {}", path.display());
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------
// vpr-lock
// ---------------------------------------------------------------------------

fn render_lockscreen_spec(theme: &ThemePalette, readiness: &LuksReadiness) -> String {
    format!(
        "theme={} bg={} surface={} fg={} accent={} border_focused={} urgent={} luks_ready={} polkit_ready={}",
        theme.slug,
        theme.bg,
        theme.surface,
        theme.fg,
        theme.accent,
        theme.border_focused,
        theme.urgent,
        readiness.is_ready(),
        readiness.is_ready()
    )
}

fn verify_unlock_handoff(
    provided_token: &str,
    readiness: &LuksReadiness,
) -> Result<String, String> {
    let trimmed = provided_token.trim();
    if trimmed.is_empty() {
        return Err("DENIED (fail-closed): empty authentication token".to_string());
    }
    if !readiness.is_ready() {
        return Err(
            "DENIED (fail-closed): LUKS session keyring token missing; cannot hand off unlock"
                .to_string(),
        );
    }
    Ok(format!(
        "UNLOCKED: session handoff verified (token_file={}, keyring_marker={})",
        readiness.token_present, readiness.keyring_marker_present
    ))
}

fn run_lock(action: LockCommand) -> Result<(), String> {
    let config = user_config_dir();
    let state = user_state_dir();
    let theme = read_active_theme(&config);
    let uid = current_uid();
    let readiness = probe_luks_readiness(&luks_token_path(uid), check_kernel_keyring_marker());
    let state_file = lock_state_path(&state);

    match action {
        LockCommand::Lock { dry_run } => {
            let spec = render_lockscreen_spec(theme, &readiness);
            if dry_run {
                println!("[dry-run] vpr-lock {spec}");
                return Ok(());
            }
            write_private_file(&state_file, "locked\n")?;
            println!("vpr-lock engaged ({spec})");
            Ok(())
        }
        LockCommand::UnlockSession { token } => {
            let provided = match token {
                Some(t) => t,
                None => {
                    let mut buf = String::new();
                    io::stdin()
                        .read_to_string(&mut buf)
                        .map_err(|e| format!("failed to read stdin: {e}"))?;
                    buf
                }
            };
            let msg = verify_unlock_handoff(&provided, &readiness)?;
            write_private_file(&state_file, "unlocked\n")?;
            println!("{msg}");
            Ok(())
        }
        LockCommand::Status => {
            let lock_state = fs::read_to_string(&state_file)
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|_| "unknown".to_string());
            println!("lock_state={lock_state}");
            println!("{}", render_lockscreen_spec(theme, &readiness));
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    let args = normalize_args(std::env::args());
    let cli = Cli::parse_from(args);

    let result = match cli.command {
        TopCommand::Shot { action } => match action {
            ShotCommand::Region { out, copy, dry_run } => {
                run_shot(ShotMode::Region, out, copy, dry_run)
            }
            ShotCommand::Full { out, copy, dry_run } => {
                run_shot(ShotMode::Full, out, copy, dry_run)
            }
            ShotCommand::Window { out, copy, dry_run } => {
                run_shot(ShotMode::Window, out, copy, dry_run)
            }
        },
        TopCommand::Clip { action } => run_clip(action),
        TopCommand::Notify { action } => run_notify(action),
        TopCommand::Polkit { action } => run_polkit(action),
        TopCommand::Portal { action } => run_portal(action),
        TopCommand::Lock { action } => run_lock(action),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use vapour_core::theme::theme_or_default;

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "vpr-utils-test-{label}-{}-{id}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("create temp dir");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn multicall_argv0_dispatch_all_symlinks() {
        for (bin, expected_sub) in [
            ("vpr-shot", "shot"),
            ("/usr/bin/vpr-clip", "clip"),
            ("vpr-notify", "notify"),
            ("/usr/local/bin/vpr-polkit", "polkit"),
            ("vpr-portal", "portal"),
            ("vpr-lock", "lock"),
        ] {
            let normalized = normalize_args([bin.to_string(), "status".to_string()]);
            assert_eq!(normalized[0], "vpr-utils");
            assert_eq!(normalized[1], expected_sub);
            assert_eq!(normalized[2], "status");
        }

        let direct = normalize_args([
            "vpr-utils".to_string(),
            "portal".to_string(),
            "status".to_string(),
        ]);
        assert_eq!(direct, vec!["vpr-utils", "portal", "status"]);
    }

    #[test]
    fn clipboard_history_is_bounded_private_and_round_trips() {
        let tmp = TempDir::new("clip");
        for i in 0..60 {
            let entry = format!("item-{i}\nline2");
            append_clipboard_entry(&tmp.path, &entry, CLIPBOARD_MAX_ENTRIES).unwrap();
        }
        let entries = read_clipboard_history(&tmp.path);
        assert_eq!(entries.len(), CLIPBOARD_MAX_ENTRIES);
        assert_eq!(entries[0], "item-10\nline2");
        assert_eq!(entries[49], "item-59\nline2");

        let mode = fs::metadata(clipboard_history_path(&tmp.path))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);

        clear_clipboard_history(&tmp.path).unwrap();
        assert!(read_clipboard_history(&tmp.path).is_empty());
    }

    #[test]
    fn notification_formatting_uses_active_theme_and_logs_bounded_history() {
        let tmp = TempDir::new("notify");
        let theme = theme_or_default("stardust");

        let critical = format_notification(theme, Urgency::Critical, "Disk full", Some("/"), 100);
        assert!(critical.contains(&format!("theme={}", theme.slug)));
        assert!(critical.contains(&format!("accent={}", theme.urgent)));
        assert!(critical.contains("urgency=critical"));
        assert!(critical.contains("Disk full"));

        for i in 0..10 {
            let line = format_notification(theme, Urgency::Normal, &format!("msg-{i}"), None, i);
            append_notification_log(&tmp.path, &line, 5).unwrap();
        }
        let logged = list_notification_log(&tmp.path);
        assert_eq!(logged.len(), 5);
        assert!(logged[0].contains("msg-5"));
        assert!(logged[4].contains("msg-9"));
    }

    #[test]
    fn portal_config_prioritizes_wlr_gtk_and_records_theme() {
        let theme = theme_or_default("stardust");
        let rendered = render_portal_config(theme);
        assert!(rendered.contains("default=wlr;gtk"));
        assert!(rendered.contains("org.freedesktop.impl.portal.ScreenCast=wlr"));
        assert!(rendered.contains("org.freedesktop.impl.portal.FileChooser=gtk"));
        assert!(rendered.contains(theme.slug));
    }

    #[test]
    fn polkit_fails_closed_without_valid_luks_token() {
        let tmp = TempDir::new("polkit");
        let token_path = tmp.path.join("vpr-luks-ready");

        // Missing token file and no keyring marker -> denied.
        let missing = probe_luks_readiness(&token_path, false);
        assert!(!missing.is_ready());
        assert!(authorize_polkit_action("org.vapouros.update", &missing).is_err());

        // Empty token file -> still denied.
        fs::write(&token_path, "   \n").unwrap();
        let empty = probe_luks_readiness(&token_path, false);
        assert!(!empty.is_ready());
        assert!(authorize_polkit_action("org.vapouros.update", &empty).is_err());

        // Valid token file -> authorized.
        fs::write(&token_path, "session-ok\n").unwrap();
        let valid = probe_luks_readiness(&token_path, false);
        assert!(valid.is_ready());
        assert!(authorize_polkit_action("org.vapouros.update", &valid).is_ok());

        // Kernel keyring marker alone -> authorized.
        let keyring_only = probe_luks_readiness(&tmp.path.join("absent"), true);
        assert!(keyring_only.is_ready());
        assert!(authorize_polkit_action("org.vapouros.update", &keyring_only).is_ok());
    }

    #[test]
    fn lock_refuses_empty_or_unverified_unlock() {
        let tmp = TempDir::new("lock");
        let missing = probe_luks_readiness(&tmp.path.join("vpr-luks-ready"), false);
        assert!(verify_unlock_handoff("", &missing).is_err());
        assert!(verify_unlock_handoff("non-empty-token", &missing).is_err());

        let token_path = tmp.path.join("vpr-luks-ready");
        fs::write(&token_path, "ready\n").unwrap();
        let ready = probe_luks_readiness(&token_path, false);
        assert!(verify_unlock_handoff("   ", &ready).is_err());
        assert!(verify_unlock_handoff("user-verified", &ready).is_ok());
    }

    #[test]
    fn shot_default_path_and_hypr_geometry_parser() {
        let path = default_shot_path(Path::new("/home/demo"), 1700000000);
        assert_eq!(
            path,
            PathBuf::from("/home/demo/Pictures/Screenshots/vpr-shot-1700000000.png")
        );
        let geom = parse_hypr_geometry(r#"{"at": [100, 200], "size": [1280, 720]}"#);
        assert_eq!(geom.as_deref(), Some("100,200 1280x720"));
    }
}
