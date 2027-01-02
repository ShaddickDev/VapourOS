use serde::{Deserialize, Serialize};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, IsTerminal, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = "\
vpr — VapourOS package manager and universal desktop command

Usage:
  vpr -S [--dry-run] <pkg...>      Install packages (official repos, AUR fallback)
  vpr -Syu [--dry-run]             Update system (snapshot, pacman, cache, hooks)
  vpr -R [--dry-run] <pkg...>      Remove packages and unused dependencies
  vpr -Ss <query>                  Search official repositories (notes AUR option)
  vpr -Qi <pkg>                    Show installed package details
  vpr update [--dry-run]           Run the VapourOS updater (same as -Syu)
  vpr menu                         Open the Super+Space command palette
  vpr keys [--query <term>]        Show or filter the Super+K hotkey sheet
  vpr keyring [init|unlock|status|add <name>]
                                   Manage LUKS-linked user keyrings
  vpr -h | --help                  Show this help
  vpr -V | --version               Show version
";

#[derive(Debug, Clone, PartialEq, Eq)]
enum CliCommand {
    Install {
        packages: Vec<String>,
        dry_run: bool,
    },
    Update {
        dry_run: bool,
    },
    Remove {
        packages: Vec<String>,
        dry_run: bool,
    },
    Search {
        query: String,
    },
    Info {
        package: String,
    },
    Menu,
    Keys {
        query: Option<String>,
    },
    Keyring(KeyringCmd),
    Help,
    Version,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum KeyringCmd {
    Init,
    Unlock,
    Status,
    Add { name: String },
}

#[derive(Debug, Clone, Copy)]
struct MenuItem {
    label: &'static str,
    description: &'static str,
    command: &'static [&'static str],
}

const MENU_ITEMS: &[MenuItem] = &[
    MenuItem {
        label: "Apps",
        description: "Launch application picker",
        command: &["fuzzel"],
    },
    MenuItem {
        label: "Themes",
        description: "Switch VapourOS theme",
        command: &["vapour-cc", "--section", "themes"],
    },
    MenuItem {
        label: "Settings",
        description: "Open VapourOS Control Center",
        command: &["vapour-cc"],
    },
    MenuItem {
        label: "Update",
        description: "Run VapourOS system update",
        command: &["vpr", "update"],
    },
    MenuItem {
        label: "Welcome",
        description: "Open VapourOS Welcome",
        command: &["vapour-welcome"],
    },
    MenuItem {
        label: "Keybinds",
        description: "Search keyboard shortcuts",
        command: &["vpr", "keys"],
    },
    MenuItem {
        label: "Lock",
        description: "Lock current session",
        command: &["vpr-lock"],
    },
    MenuItem {
        label: "Screenshot",
        description: "Capture screen or region",
        command: &["vpr-shot"],
    },
    MenuItem {
        label: "Suspend",
        description: "Suspend the machine",
        command: &["systemctl", "suspend"],
    },
    MenuItem {
        label: "Reboot",
        description: "Reboot the machine",
        command: &["systemctl", "reboot"],
    },
    MenuItem {
        label: "Power Off",
        description: "Shut down the machine",
        command: &["systemctl", "poweroff"],
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Hotkey {
    binding: &'static str,
    category: &'static str,
    action: &'static str,
}

const HOTKEYS: &[Hotkey] = &[
    Hotkey {
        binding: "Super+Space",
        category: "Shell",
        action: "Open universal command palette (vpr menu)",
    },
    Hotkey {
        binding: "Super+K",
        category: "Shell",
        action: "Open hotkey cheat sheet (vpr keys)",
    },
    Hotkey {
        binding: "Super+Return",
        category: "Apps",
        action: "Open terminal",
    },
    Hotkey {
        binding: "Super+E",
        category: "Apps",
        action: "Open file manager",
    },
    Hotkey {
        binding: "Super+,",
        category: "Shell",
        action: "Open Control Center (vapour-cc)",
    },
    Hotkey {
        binding: "Super+L",
        category: "Session",
        action: "Lock screen (vpr-lock)",
    },
    Hotkey {
        binding: "Super+Shift+S",
        category: "Capture",
        action: "Take screenshot (vpr-shot)",
    },
    Hotkey {
        binding: "Super+Q",
        category: "Windows",
        action: "Close focused window",
    },
    Hotkey {
        binding: "Super+F",
        category: "Windows",
        action: "Toggle fullscreen",
    },
    Hotkey {
        binding: "Super+H/J/K/L",
        category: "Windows",
        action: "Move focus left/down/up/right",
    },
    Hotkey {
        binding: "Super+1..9",
        category: "Workspaces",
        action: "Switch to workspace 1..9",
    },
    Hotkey {
        binding: "Super+Shift+1..9",
        category: "Workspaces",
        action: "Move focused window to workspace 1..9",
    },
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct KeyringEntry {
    name: String,
    luks_linked: bool,
    created_by: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
struct KeyringRegistry {
    default_keyring: String,
    luks_session_slot: String,
    keyrings: Vec<KeyringEntry>,
}

fn valid_pkg_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 128 {
        return false;
    }
    if name.starts_with('-') || name.contains("..") {
        return false;
    }
    name.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'@' | b'.' | b'_' | b'+' | b'-'))
}

fn valid_keyring_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 64 {
        return false;
    }
    if name.starts_with('-') || name.contains("..") {
        return false;
    }
    name.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn has_binary(name: &str) -> bool {
    let Some(path_var) = env::var_os("PATH") else {
        return false;
    };
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if let Ok(meta) = fs::metadata(&candidate) {
            if meta.is_file() && (meta.permissions().mode() & 0o111 != 0) {
                return true;
            }
        }
    }
    false
}

fn privilege_cmd_with<F>(has_bin: F, pref: Option<&str>) -> &'static str
where
    F: Fn(&str) -> bool,
{
    match pref.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("sudo") if has_bin("sudo") => "sudo",
        Some("run0") if has_bin("run0") => "run0",
        _ => {
            if has_bin("run0") {
                "run0"
            } else {
                "sudo"
            }
        }
    }
}

fn privilege_cmd() -> &'static str {
    let pref = std::env::var("VPR_PRIVILEGE").ok();
    privilege_cmd_with(has_binary, pref.as_deref())
}

fn parse_args(args: &[String]) -> Result<CliCommand, String> {
    if args.is_empty() {
        return Ok(CliCommand::Help);
    }

    let first = args[0].as_str();
    match first {
        "-h" | "--help" | "help" => Ok(CliCommand::Help),
        "-V" | "--version" | "version" => Ok(CliCommand::Version),
        "-Syu" => {
            let mut dry_run = false;
            for arg in &args[1..] {
                if arg == "--dry-run" {
                    dry_run = true;
                } else {
                    return Err(format!("unknown option for -Syu: {arg}"));
                }
            }
            Ok(CliCommand::Update { dry_run })
        }
        "update" => {
            let mut dry_run = false;
            for arg in &args[1..] {
                if arg == "--dry-run" {
                    dry_run = true;
                } else {
                    return Err(format!("unknown option for update: {arg}"));
                }
            }
            Ok(CliCommand::Update { dry_run })
        }
        "-S" => {
            let mut dry_run = false;
            let mut packages = Vec::new();
            for arg in &args[1..] {
                if arg == "--dry-run" {
                    dry_run = true;
                } else {
                    if !valid_pkg_name(arg) {
                        return Err(format!("invalid package name: {arg}"));
                    }
                    packages.push(arg.clone());
                }
            }
            if packages.is_empty() {
                return Err("-S requires at least one package name".to_string());
            }
            Ok(CliCommand::Install { packages, dry_run })
        }
        "-R" => {
            let mut dry_run = false;
            let mut packages = Vec::new();
            for arg in &args[1..] {
                if arg == "--dry-run" {
                    dry_run = true;
                } else {
                    if !valid_pkg_name(arg) {
                        return Err(format!("invalid package name: {arg}"));
                    }
                    packages.push(arg.clone());
                }
            }
            if packages.is_empty() {
                return Err("-R requires at least one package name".to_string());
            }
            Ok(CliCommand::Remove { packages, dry_run })
        }
        "-Ss" => {
            if args.len() < 2 {
                return Err("-Ss requires a search query".to_string());
            }
            let query = args[1..].join(" ").trim().to_string();
            if query.is_empty() {
                return Err("-Ss requires a non-empty search query".to_string());
            }
            if query.starts_with('-') {
                return Err(format!("invalid search query: {query}"));
            }
            Ok(CliCommand::Search { query })
        }
        "-Qi" => {
            if args.len() != 2 {
                return Err("-Qi requires exactly one package name".to_string());
            }
            let pkg = &args[1];
            if !valid_pkg_name(pkg) {
                return Err(format!("invalid package name: {pkg}"));
            }
            Ok(CliCommand::Info {
                package: pkg.clone(),
            })
        }
        "menu" => {
            if args.len() != 1 {
                return Err("menu takes no arguments".to_string());
            }
            Ok(CliCommand::Menu)
        }
        "keys" => {
            let rest = &args[1..];
            if rest.is_empty() {
                return Ok(CliCommand::Keys { query: None });
            }
            if rest.len() == 2 && (rest[0] == "--query" || rest[0] == "-q") {
                return Ok(CliCommand::Keys {
                    query: Some(rest[1].clone()),
                });
            }
            Err("usage: vpr keys [--query <term>]".to_string())
        }
        "keyring" => parse_keyring_args(&args[1..]),
        other => Err(format!("unknown command or flag: {other}")),
    }
}

fn parse_keyring_args(args: &[String]) -> Result<CliCommand, String> {
    if args.is_empty() {
        return Ok(CliCommand::Keyring(KeyringCmd::Status));
    }
    match args[0].as_str() {
        "init" => {
            if args.len() != 1 {
                return Err("keyring init takes no arguments".to_string());
            }
            Ok(CliCommand::Keyring(KeyringCmd::Init))
        }
        "unlock" => {
            if args.len() != 1 {
                return Err("keyring unlock takes no arguments".to_string());
            }
            Ok(CliCommand::Keyring(KeyringCmd::Unlock))
        }
        "status" => {
            if args.len() != 1 {
                return Err("keyring status takes no arguments".to_string());
            }
            Ok(CliCommand::Keyring(KeyringCmd::Status))
        }
        "add" => {
            if args.len() != 2 {
                return Err("usage: vpr keyring add <name>".to_string());
            }
            let name = &args[1];
            if !valid_keyring_name(name) {
                return Err(format!("invalid keyring name: {name}"));
            }
            Ok(CliCommand::Keyring(KeyringCmd::Add { name: name.clone() }))
        }
        other => Err(format!("unknown keyring subcommand: {other}")),
    }
}

fn run_status(program: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("failed to launch {program}: {e}"))?;
    if !status.success() {
        return Err(format!("{program} exited with status {status}"));
    }
    Ok(())
}

fn package_in_repos(pkg: &str) -> bool {
    Command::new("pacman")
        .args(["-Si", pkg])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn aur_build_base() -> PathBuf {
    if let Some(cache) = env::var_os("XDG_CACHE_HOME") {
        PathBuf::from(cache).join("vpr").join("aur")
    } else if let Some(home) = env::var_os("HOME") {
        PathBuf::from(home).join(".cache").join("vpr").join("aur")
    } else {
        env::temp_dir().join("vpr-aur")
    }
}

fn cmd_install(packages: &[String], dry_run: bool) -> Result<(), String> {
    let priv_cmd = privilege_cmd();
    for pkg in packages {
        if !valid_pkg_name(pkg) {
            return Err(format!("invalid package name: {pkg}"));
        }

        if dry_run {
            if package_in_repos(pkg) {
                println!("[dry-run] {priv_cmd} pacman -S --needed {pkg}");
            } else {
                println!(
                    "[dry-run] {pkg} not found in official repos (would check AUR: https://aur.archlinux.org/{pkg}.git)"
                );
            }
            continue;
        }

        if package_in_repos(pkg) {
            run_status(priv_cmd, &["pacman", "-S", "--needed", pkg])?;
            continue;
        }

        println!("{pkg}: not in official repositories, falling back to AUR.");
        if !has_binary("git") || !has_binary("makepkg") {
            return Err("AUR fallback requires both `git` and `makepkg`".to_string());
        }

        let base = aur_build_base();
        fs::create_dir_all(&base).map_err(|e| {
            format!(
                "failed to create AUR cache directory {}: {e}",
                base.display()
            )
        })?;
        let dest = base.join(pkg);
        if dest.exists() {
            fs::remove_dir_all(&dest)
                .map_err(|e| format!("failed to clean old AUR checkout {}: {e}", dest.display()))?;
        }

        let url = format!("https://aur.archlinux.org/{pkg}.git");
        let dest_str = dest.to_string_lossy().to_string();
        run_status("git", &["clone", "--depth=1", "--", &url, &dest_str])?;

        println!(
            "Review {} before installing.",
            dest.join("PKGBUILD").display()
        );
        if io::stdin().is_terminal() {
            print!("Build and install {pkg} with makepkg -si? [y/N] ");
            io::stdout().flush().map_err(|e| e.to_string())?;
            let mut answer = String::new();
            io::stdin()
                .read_line(&mut answer)
                .map_err(|e| e.to_string())?;
            let yes = matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes");
            if !yes {
                println!("Cancelled {pkg}. Source remains at {}", dest.display());
                continue;
            }
        }

        let status = Command::new("makepkg")
            .args(["-si"])
            .current_dir(&dest)
            .status()
            .map_err(|e| format!("failed to run makepkg: {e}"))?;
        if !status.success() {
            return Err(format!("makepkg -si failed for {pkg} with status {status}"));
        }
    }
    Ok(())
}

fn post_update_hook_path() -> Option<PathBuf> {
    let config_root = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    let hook = config_root.join("vapour").join("hooks").join("post-update");
    if let Ok(meta) = fs::metadata(&hook) {
        if meta.is_file() && (meta.permissions().mode() & 0o111 != 0) {
            return Some(hook);
        }
    }
    None
}

fn cmd_update(dry_run: bool) -> Result<(), String> {
    let priv_cmd = privilege_cmd();
    let has_snapper = has_binary("snapper");
    let has_paccache = has_binary("paccache");
    let hook = post_update_hook_path();

    if dry_run {
        if has_snapper {
            println!("[dry-run] {priv_cmd} snapper create --description pre-vpr-update");
        } else {
            println!("[dry-run] snapper not installed; skipping snapshot");
        }
        println!("[dry-run] {priv_cmd} pacman -Syu");
        if has_paccache {
            println!("[dry-run] {priv_cmd} paccache -rk2");
        } else {
            println!("[dry-run] paccache not installed; skipping cache trim");
        }
        if let Some(path) = hook {
            println!("[dry-run] run hook {}", path.display());
        } else {
            println!("[dry-run] no post-update hook found; config/theme sync idle");
        }
        return Ok(());
    }

    if has_snapper {
        println!("Creating pre-update Btrfs snapshot...");
        if let Err(err) = run_status(
            priv_cmd,
            &["snapper", "create", "--description", "pre-vpr-update"],
        ) {
            eprintln!("warning: snapshot skipped ({err})");
        }
    } else {
        println!("snapper not present; continuing without snapshot.");
    }

    println!("Updating system packages...");
    run_status(priv_cmd, &["pacman", "-Syu"])?;

    if has_paccache {
        println!("Trimming package cache...");
        if let Err(err) = run_status(priv_cmd, &["paccache", "-rk2"]) {
            eprintln!("warning: paccache skipped ({err})");
        }
    }

    if let Some(path) = hook {
        println!("Running config/theme sync hook...");
        let path_str = path.to_string_lossy().to_string();
        run_status(&path_str, &[])?;
    } else {
        println!("Update complete.");
    }
    Ok(())
}

fn cmd_remove(packages: &[String], dry_run: bool) -> Result<(), String> {
    let priv_cmd = privilege_cmd();
    for pkg in packages {
        if !valid_pkg_name(pkg) {
            return Err(format!("invalid package name: {pkg}"));
        }
    }

    if dry_run {
        println!("[dry-run] {priv_cmd} pacman -Rns {}", packages.join(" "));
        return Ok(());
    }

    let mut args = vec!["pacman", "-Rns"];
    for pkg in packages {
        args.push(pkg.as_str());
    }
    run_status(priv_cmd, &args)
}

fn cmd_search(query: &str) -> Result<(), String> {
    let status = Command::new("pacman")
        .args(["-Ss", query])
        .status()
        .map_err(|e| format!("failed to launch pacman: {e}"))?;
    if !status.success() {
        println!("No official repository matches for '{query}'.");
    }
    println!(
        "Note: AUR lookup is not queried directly during search. Install an AUR package with `vpr -S <pkg>`."
    );
    Ok(())
}

fn cmd_info(package: &str) -> Result<(), String> {
    if !valid_pkg_name(package) {
        return Err(format!("invalid package name: {package}"));
    }
    run_status("pacman", &["-Qi", package])
}

fn format_menu_lines() -> Vec<String> {
    MENU_ITEMS
        .iter()
        .map(|item| format!("{:<12} {}", item.label, item.description))
        .collect()
}

fn dispatch_menu_item(item: &MenuItem) -> Result<(), String> {
    let (program, args) = item
        .command
        .split_first()
        .ok_or_else(|| "empty menu command".to_string())?;
    run_status(program, args)
}

fn cmd_menu() -> Result<(), String> {
    let lines = format_menu_lines();

    if has_binary("fuzzel") {
        let mut child = Command::new("fuzzel")
            .args(["--dmenu", "--prompt", "vpr > "])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("failed to launch fuzzel: {e}"))?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(lines.join("\n").as_bytes())
                .map_err(|e| format!("failed to send menu items to fuzzel: {e}"))?;
        }

        let output = child
            .wait_with_output()
            .map_err(|e| format!("failed waiting for fuzzel: {e}"))?;
        if !output.status.success() {
            return Ok(());
        }
        let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if chosen.is_empty() {
            return Ok(());
        }
        let idx = lines.iter().position(|line| line == &chosen);
        let item = idx
            .map(|i| &MENU_ITEMS[i])
            .ok_or_else(|| format!("unrecognized selection: {chosen}"))?;
        return dispatch_menu_item(item);
    }

    for (idx, line) in lines.iter().enumerate() {
        println!("{:>2}) {}", idx + 1, line);
    }

    if !io::stdin().is_terminal() {
        return Ok(());
    }

    print!("Select [1-{}] (Enter to cancel): ", MENU_ITEMS.len());
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|e| e.to_string())?;
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let choice: usize = trimmed
        .parse()
        .map_err(|_| format!("invalid selection: {trimmed}"))?;
    if choice == 0 || choice > MENU_ITEMS.len() {
        return Err(format!("selection out of range: {choice}"));
    }
    dispatch_menu_item(&MENU_ITEMS[choice - 1])
}

fn filter_hotkeys(query: Option<&str>) -> Vec<&'static Hotkey> {
    let Some(raw) = query else {
        return HOTKEYS.iter().collect();
    };
    let needle = raw.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return HOTKEYS.iter().collect();
    }
    HOTKEYS
        .iter()
        .filter(|hk| {
            hk.binding.to_ascii_lowercase().contains(&needle)
                || hk.category.to_ascii_lowercase().contains(&needle)
                || hk.action.to_ascii_lowercase().contains(&needle)
        })
        .collect()
}

fn format_hotkeys_table(items: &[&Hotkey]) -> String {
    if items.is_empty() {
        return "No matching hotkeys.\n".to_string();
    }
    let bind_w = items
        .iter()
        .map(|h| h.binding.len())
        .max()
        .unwrap_or(7)
        .max(7);
    let cat_w = items
        .iter()
        .map(|h| h.category.len())
        .max()
        .unwrap_or(8)
        .max(8);

    let mut out = String::new();
    out.push_str(&format!(
        "{:<bind_w$}  {:<cat_w$}  {}\n",
        "Binding", "Category", "Action"
    ));
    out.push_str(&format!("{:-<bind_w$}  {:-<cat_w$}  {:-<24}\n", "", "", ""));
    for hk in items {
        out.push_str(&format!(
            "{:<bind_w$}  {:<cat_w$}  {}\n",
            hk.binding, hk.category, hk.action
        ));
    }
    out
}

fn cmd_keys(query: Option<&str>) -> Result<(), String> {
    let matched = filter_hotkeys(query);
    print!("{}", format_hotkeys_table(&matched));
    Ok(())
}

fn keyring_dir() -> Result<PathBuf, String> {
    if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
        return Ok(PathBuf::from(data_home).join("vpr-keyrings"));
    }
    if let Some(home) = env::var_os("HOME") {
        return Ok(PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("vpr-keyrings"));
    }
    Err("unable to determine keyring directory (HOME and XDG_DATA_HOME unset)".to_string())
}

fn registry_path(dir: &Path) -> PathBuf {
    dir.join("registry.toml")
}

fn ensure_dir_0700(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir)
        .map_err(|e| format!("failed to create keyring directory {}: {e}", dir.display()))?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("failed to secure keyring directory {}: {e}", dir.display()))?;
    Ok(())
}

fn write_registry_0600(dir: &Path, registry: &KeyringRegistry) -> Result<(), String> {
    ensure_dir_0700(dir)?;
    let path = registry_path(dir);
    let content = toml::to_string_pretty(registry)
        .map_err(|e| format!("failed to encode keyring registry: {e}"))?;

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&path)
        .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))
        .map_err(|e| format!("failed to secure {}: {e}", path.display()))?;
    file.write_all(content.as_bytes())
        .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
    Ok(())
}

fn load_registry(dir: &Path) -> Result<KeyringRegistry, String> {
    let path = registry_path(dir);
    let raw = fs::read_to_string(&path)
        .map_err(|e| format!("keyring registry not initialized ({}): {e}", path.display()))?;
    toml::from_str(&raw).map_err(|e| format!("invalid keyring registry {}: {e}", path.display()))
}

fn init_registry(dir: &Path) -> Result<KeyringRegistry, String> {
    let path = registry_path(dir);
    if path.exists() {
        ensure_dir_0700(dir)?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("failed to secure {}: {e}", path.display()))?;
        return load_registry(dir);
    }

    let registry = KeyringRegistry {
        default_keyring: "default".to_string(),
        luks_session_slot: "systemd-creds/luks-session".to_string(),
        keyrings: vec![KeyringEntry {
            name: "default".to_string(),
            luks_linked: true,
            created_by: "vpr".to_string(),
        }],
    };
    write_registry_0600(dir, &registry)?;
    Ok(registry)
}

fn add_keyring(dir: &Path, name: &str) -> Result<KeyringRegistry, String> {
    if !valid_keyring_name(name) {
        return Err(format!("invalid keyring name: {name}"));
    }
    let mut registry = init_registry(dir)?;
    if registry.keyrings.iter().any(|k| k.name == name) {
        return Err(format!("keyring already exists: {name}"));
    }
    registry.keyrings.push(KeyringEntry {
        name: name.to_string(),
        luks_linked: true,
        created_by: "vpr".to_string(),
    });
    write_registry_0600(dir, &registry)?;
    Ok(registry)
}

fn luks_session_token_present() -> bool {
    if let Some(custom) = env::var_os("VPR_LUKS_TOKEN_PATH") {
        return Path::new(&custom).exists();
    }
    Path::new("/run/credentials").exists()
}

fn cmd_keyring(cmd: &KeyringCmd) -> Result<(), String> {
    let dir = keyring_dir()?;
    match cmd {
        KeyringCmd::Init => {
            let registry = init_registry(&dir)?;
            println!(
                "Initialized keyring store at {} (default: {}, LUKS slot: {}).",
                dir.display(),
                registry.default_keyring,
                registry.luks_session_slot
            );
            Ok(())
        }
        KeyringCmd::Unlock => {
            let registry = load_registry(&dir)?;
            if luks_session_token_present() {
                println!(
                    "LUKS boot session token present; {} keyring(s) ready via {}.",
                    registry.keyrings.len(),
                    registry.luks_session_slot
                );
            } else {
                println!(
                    "No active LUKS boot session token detected for {}.",
                    registry.luks_session_slot
                );
            }
            Ok(())
        }
        KeyringCmd::Status => {
            let path = registry_path(&dir);
            if !path.exists() {
                println!(
                    "Keyring store not initialized ({}). Run `vpr keyring init`.",
                    dir.display()
                );
                return Ok(());
            }
            let registry = load_registry(&dir)?;
            let token_state = if luks_session_token_present() {
                "present"
            } else {
                "absent"
            };
            println!("Store:   {}", dir.display());
            println!("Default: {}", registry.default_keyring);
            println!("Slot:    {} ({token_state})", registry.luks_session_slot);
            println!("Entries:");
            for entry in &registry.keyrings {
                let linked = if entry.luks_linked {
                    "luks-linked"
                } else {
                    "unlinked"
                };
                println!("  - {} ({linked})", entry.name);
            }
            Ok(())
        }
        KeyringCmd::Add { name } => {
            let registry = add_keyring(&dir, name)?;
            println!(
                "Added keyring '{name}' ({} total, linked to {}).",
                registry.keyrings.len(),
                registry.luks_session_slot
            );
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let command = match parse_args(&args) {
        Ok(cmd) => cmd,
        Err(err) => {
            eprintln!("vpr: {err}");
            return ExitCode::FAILURE;
        }
    };

    let result = match command {
        CliCommand::Install { packages, dry_run } => cmd_install(&packages, dry_run),
        CliCommand::Update { dry_run } => cmd_update(dry_run),
        CliCommand::Remove { packages, dry_run } => cmd_remove(&packages, dry_run),
        CliCommand::Search { query } => cmd_search(&query),
        CliCommand::Info { package } => cmd_info(&package),
        CliCommand::Menu => cmd_menu(),
        CliCommand::Keys { query } => cmd_keys(query.as_deref()),
        CliCommand::Keyring(cmd) => cmd_keyring(&cmd),
        CliCommand::Help => {
            print!("{USAGE}");
            Ok(())
        }
        CliCommand::Version => {
            println!("vpr {VERSION}");
            Ok(())
        }
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("vpr: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|i| (*i).to_string()).collect()
    }

    fn temp_keyring_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time went backwards")
            .as_nanos();
        env::temp_dir().join(format!("vpr-test-{label}-{}-{nanos}", std::process::id()))
    }

    #[test]
    fn validates_package_names() {
        assert!(valid_pkg_name("ripgrep"));
        assert!(valid_pkg_name("lib32-mesa"));
        assert!(valid_pkg_name("gcc+14"));
        assert!(valid_pkg_name("foo.bar_baz@1"));

        assert!(!valid_pkg_name(""));
        assert!(!valid_pkg_name("-rf"));
        assert!(!valid_pkg_name("foo bar"));
        assert!(!valid_pkg_name("pkg;id"));
        assert!(!valid_pkg_name("pkg$(whoami)"));
        assert!(!valid_pkg_name("../etc/passwd"));
        assert!(!valid_pkg_name("foo..bar"));
        assert!(!valid_pkg_name("pkg|sh"));
        assert!(!valid_pkg_name("pkg`ls`"));
    }

    #[test]
    fn privilege_cmd_supports_dual_run0_and_sudo() {
        assert_eq!(privilege_cmd_with(|bin| bin == "run0", None), "run0");
        assert_eq!(
            privilege_cmd_with(|bin| bin == "sudo", Some("sudo")),
            "sudo"
        );
        assert_eq!(
            privilege_cmd_with(|bin| bin == "run0" || bin == "sudo", Some("sudo")),
            "sudo"
        );
        assert_eq!(
            privilege_cmd_with(|bin| bin == "run0" || bin == "sudo", Some("run0")),
            "run0"
        );
        assert_eq!(privilege_cmd_with(|_| false, None), "sudo");
    }

    #[test]
    fn parses_cli_flags_and_commands() {
        assert_eq!(
            parse_args(&s(&["-S", "--dry-run", "ripgrep", "fd"])),
            Ok(CliCommand::Install {
                packages: s(&["ripgrep", "fd"]),
                dry_run: true,
            })
        );
        assert_eq!(
            parse_args(&s(&["-Syu"])),
            Ok(CliCommand::Update { dry_run: false })
        );
        assert_eq!(
            parse_args(&s(&["update", "--dry-run"])),
            Ok(CliCommand::Update { dry_run: true })
        );
        assert_eq!(
            parse_args(&s(&["-R", "nano"])),
            Ok(CliCommand::Remove {
                packages: s(&["nano"]),
                dry_run: false,
            })
        );
        assert_eq!(
            parse_args(&s(&["-Ss", "wayland", "launcher"])),
            Ok(CliCommand::Search {
                query: "wayland launcher".to_string(),
            })
        );
        assert_eq!(
            parse_args(&s(&["-Qi", "pacman"])),
            Ok(CliCommand::Info {
                package: "pacman".to_string(),
            })
        );
        assert_eq!(parse_args(&s(&["menu"])), Ok(CliCommand::Menu));
        assert_eq!(
            parse_args(&s(&["keys", "--query", "lock"])),
            Ok(CliCommand::Keys {
                query: Some("lock".to_string()),
            })
        );
        assert_eq!(
            parse_args(&s(&["keyring", "init"])),
            Ok(CliCommand::Keyring(KeyringCmd::Init))
        );
        assert_eq!(
            parse_args(&s(&["keyring", "unlock"])),
            Ok(CliCommand::Keyring(KeyringCmd::Unlock))
        );
        assert_eq!(
            parse_args(&s(&["keyring", "status"])),
            Ok(CliCommand::Keyring(KeyringCmd::Status))
        );
        assert_eq!(
            parse_args(&s(&["keyring", "add", "work"])),
            Ok(CliCommand::Keyring(KeyringCmd::Add {
                name: "work".to_string(),
            }))
        );
        assert!(parse_args(&s(&["-S", ";rm"])).is_err());
        assert!(parse_args(&s(&["-R"])).is_err());
        assert!(parse_args(&s(&["-Qi", "../bad"])).is_err());
        assert!(parse_args(&s(&["keyring", "add", "bad name"])).is_err());
    }

    #[test]
    fn keyring_registry_create_and_list_in_temp_dir() {
        let dir = temp_keyring_dir("registry");
        let reg = init_registry(&dir).expect("init_registry should succeed");
        assert_eq!(reg.default_keyring, "default");
        assert_eq!(reg.keyrings.len(), 1);
        assert!(reg.keyrings[0].luks_linked);

        let dir_mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700);
        let file_mode = fs::metadata(registry_path(&dir))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(file_mode, 0o600);

        let updated = add_keyring(&dir, "work").expect("add_keyring should succeed");
        assert_eq!(updated.keyrings.len(), 2);
        assert_eq!(updated.keyrings[1].name, "work");
        assert!(add_keyring(&dir, "work").is_err());

        let loaded = load_registry(&dir).expect("load_registry should succeed");
        assert_eq!(loaded, updated);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn filters_and_formats_hotkeys() {
        let all = filter_hotkeys(None);
        assert_eq!(all.len(), HOTKEYS.len());

        let space = filter_hotkeys(Some("SUPER+SPACE"));
        assert_eq!(space.len(), 1);
        assert_eq!(space[0].binding, "Super+Space");

        let table = format_hotkeys_table(&space);
        assert!(table.contains("Binding"));
        assert!(table.contains("Super+Space"));

        let none = filter_hotkeys(Some("does-not-exist"));
        assert!(none.is_empty());
        assert_eq!(format_hotkeys_table(&none), "No matching hotkeys.\n");
    }
}
