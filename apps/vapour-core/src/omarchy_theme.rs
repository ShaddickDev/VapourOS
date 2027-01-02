use crate::ai::{AiConfig, AiMode};
use crate::noctalia::NoctaliaConfig;
use crate::theme::{
    hex_to_rgb, read_wallpaper_mode, theme_or_default, RiceGeometry, WallpaperMode,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// An imported Omarchy theme normalized into VapourOS's palette tokens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedTheme {
    pub slug: String,
    pub title: String,
    pub source: String,
    pub is_dark: bool,
    pub bg: String,
    pub surface: String,
    pub fg: String,
    pub accent: String,
    pub accent_alt: String,
    pub border_unfocused: String,
    pub urgent: String,
    pub wallpaper_path: Option<String>,
    pub waybar_css: Option<String>,
    pub agent_used: String,
}

/// External AI agent backend used to refine or enrich imported Omarchy themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentKind {
    Auto,
    Odysseus,
    Ollama,
    Claude,
    Codex,
    None,
}

impl AgentKind {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "odysseus" | "ajax" | "odysseus-ajax" => Self::Odysseus,
            "ollama" => Self::Ollama,
            "claude" | "claude-code" => Self::Claude,
            "codex" => Self::Codex,
            "none" | "off" | "deterministic" | "offline" => Self::None,
            _ => Self::Auto,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Odysseus => "odysseus",
            Self::Ollama => "ollama",
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::None => "none",
        }
    }
}

/// Validated origin for an Omarchy theme import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeSource {
    LocalDir(PathBuf),
    GitHttps { url: String, slug: String },
}

/// Optional hex color refinements returned by an AI desktop agent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThemeColorPatch {
    pub bg: Option<String>,
    pub surface: Option<String>,
    pub fg: Option<String>,
    pub accent: Option<String>,
    pub accent_alt: Option<String>,
    pub border_unfocused: Option<String>,
    pub urgent: Option<String>,
}

impl ThemeColorPatch {
    pub fn is_empty(&self) -> bool {
        self.bg.is_none()
            && self.surface.is_none()
            && self.fg.is_none()
            && self.accent.is_none()
            && self.accent_alt.is_none()
            && self.border_unfocused.is_none()
            && self.urgent.is_none()
    }

    /// Applies any valid hex color overrides to `theme`, updating `is_dark` if `bg` changed.
    pub fn apply_to(&self, theme: &mut ImportedTheme) -> usize {
        let mut applied = 0;
        if let Some(v) = &self.bg {
            theme.bg = v.clone();
            theme.is_dark = is_dark_hex(&theme.bg);
            applied += 1;
        }
        if let Some(v) = &self.surface {
            theme.surface = v.clone();
            applied += 1;
        }
        if let Some(v) = &self.fg {
            theme.fg = v.clone();
            applied += 1;
        }
        if let Some(v) = &self.accent {
            theme.accent = v.clone();
            applied += 1;
        }
        if let Some(v) = &self.accent_alt {
            theme.accent_alt = v.clone();
            applied += 1;
        }
        if let Some(v) = &self.border_unfocused {
            theme.border_unfocused = v.clone();
            applied += 1;
        }
        if let Some(v) = &self.urgent {
            theme.urgent = v.clone();
            applied += 1;
        }
        applied
    }
}

fn has_shell_metacharacters(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            ';' | '|'
                | '&'
                | '$'
                | '`'
                | '('
                | ')'
                | '<'
                | '>'
                | '\n'
                | '\r'
                | '\0'
                | '\''
                | '"'
                | '\\'
                | '*'
                | '?'
                | '['
                | ']'
                | '{'
                | '}'
        )
    })
}

fn is_valid_github_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg != "."
        && seg != ".."
        && !seg.contains("..")
        && !seg.starts_with('-')
        && seg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn sanitize_slug(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase();
    let trimmed = lower
        .strip_prefix("omarchy-")
        .unwrap_or(&lower)
        .strip_suffix("-theme")
        .unwrap_or(&lower);
    let candidate = if trimmed.is_empty() { &lower } else { trimmed };

    let mut out = String::new();
    let mut prev_dash = false;
    for ch in candidate.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if matches!(ch, '-' | '_' | ' ' | '.') && !out.is_empty() && !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "omarchy-theme".into()
    } else {
        out
    }
}

fn title_from_slug(slug: &str) -> String {
    let words: Vec<String> = slug
        .split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect();
    if words.is_empty() {
        "Omarchy Theme".into()
    } else {
        words.join(" ")
    }
}

/// Validates and parses an Omarchy theme source (local path, `owner/repo`, or `https://github.com/...`).
pub fn parse_theme_source(input: &str) -> Result<ThemeSource, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("theme source cannot be empty".into());
    }
    if has_shell_metacharacters(trimmed) {
        return Err("theme source contains forbidden shell metacharacters".into());
    }

    // Reject non-HTTPS git/URL schemes explicitly.
    if trimmed.starts_with("git@") {
        return Err("SSH git URLs are not supported; use an HTTPS GitHub URL or owner/repo".into());
    }
    if let Some((scheme, _)) = trimmed.split_once("://") {
        if !scheme.eq_ignore_ascii_case("https") {
            return Err(format!(
                "unsupported URL scheme `{scheme}://`; only https://github.com/ URLs are allowed"
            ));
        }
        let rest = trimmed
            .strip_prefix("https://github.com/")
            .or_else(|| trimmed.strip_prefix("HTTPS://github.com/"))
            .ok_or_else(|| {
                "only https://github.com/<owner>/<repo> URLs are supported".to_string()
            })?;

        let rest = rest.trim_end_matches('/');
        if rest.contains("..") {
            return Err("path traversal is not allowed in repository URL".into());
        }
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() != 2 {
            return Err("GitHub URL must have the form https://github.com/<owner>/<repo>".into());
        }
        let owner = parts[0];
        let repo = parts[1].strip_suffix(".git").unwrap_or(parts[1]);
        if !is_valid_github_segment(owner) || !is_valid_github_segment(repo) {
            return Err("invalid GitHub owner or repository name".into());
        }
        let slug = sanitize_slug(repo);
        return Ok(ThemeSource::GitHttps {
            url: format!("https://github.com/{owner}/{repo}.git"),
            slug,
        });
    }

    // Local filesystem paths (absolute, explicit relative `./`, or existing directory).
    let path = Path::new(trimmed);
    if trimmed.starts_with('/') || trimmed.starts_with("./") || path.is_dir() {
        return Ok(ThemeSource::LocalDir(path.to_path_buf()));
    }

    // Reject path traversal in shorthand slugs.
    if trimmed.contains("..") {
        return Err("path traversal (`..`) is not allowed in theme source".into());
    }

    // GitHub `owner/repo` shorthand.
    if let Some((owner, raw_repo)) = trimmed.split_once('/') {
        if raw_repo.contains('/') {
            return Err("shorthand must be `owner/repo` with a single `/`".into());
        }
        let repo = raw_repo.strip_suffix(".git").unwrap_or(raw_repo);
        if !is_valid_github_segment(owner) || !is_valid_github_segment(repo) {
            return Err("invalid `owner/repo` theme shorthand".into());
        }
        let slug = sanitize_slug(repo);
        return Ok(ThemeSource::GitHttps {
            url: format!("https://github.com/{owner}/{repo}.git"),
            slug,
        });
    }

    Err(format!(
        "unrecognized theme source `{trimmed}` (expected local directory, `owner/repo`, or `https://github.com/owner/repo`)"
    ))
}

/// Normalizes `#rrggbb`, `0xrrggbb`, `#rgb`, `rrggbb`, or `#rrggbbaa` into lowercase `#rrggbb`.
pub fn normalize_hex(raw: &str) -> Option<String> {
    let s = raw
        .trim()
        .trim_matches(|c| c == '"' || c == '\'' || c == ';');
    let hex = s
        .strip_prefix('#')
        .or_else(|| s.strip_prefix("0x"))
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);

    if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(format!("#{}", hex.to_ascii_lowercase()));
    }
    if hex.len() == 8 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(format!("#{}", hex[..6].to_ascii_lowercase()));
    }
    if hex.len() == 3 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        let b = hex.as_bytes();
        let expanded = format!(
            "#{}{}{}{}{}{}",
            b[0] as char, b[0] as char, b[1] as char, b[1] as char, b[2] as char, b[2] as char,
        );
        return Some(expanded.to_ascii_lowercase());
    }
    None
}

fn is_dark_hex(hex: &str) -> bool {
    let (r, g, b) = hex_to_rgb(hex);
    let lum = 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
    lum < 128.0
}

fn rgb_to_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn shift_hex(hex: &str, delta: i16) -> String {
    let (r, g, b) = hex_to_rgb(hex);
    let adj = |c: u8| -> u8 { (i16::from(c) + delta).clamp(0, 255) as u8 };
    rgb_to_hex(adj(r), adj(g), adj(b))
}

fn blend_hex(a: &str, b: &str, weight_b: f32) -> String {
    let (ar, ag, ab) = hex_to_rgb(a);
    let (br, bg, bb) = hex_to_rgb(b);
    let mix = |x: u8, y: u8| -> u8 {
        ((f32::from(x) * (1.0 - weight_b) + f32::from(y) * weight_b).round()).clamp(0.0, 255.0)
            as u8
    };
    rgb_to_hex(mix(ar, br), mix(ag, bg), mix(ab, bb))
}

#[derive(Default)]
struct RawPalette {
    bg: Option<String>,
    surface: Option<String>,
    fg: Option<String>,
    accent: Option<String>,
    accent_alt: Option<String>,
    border_unfocused: Option<String>,
    urgent: Option<String>,
    ansi: [Option<String>; 16],
    found_any: bool,
}

impl RawPalette {
    fn set_if_none(slot: &mut Option<String>, val: Option<String>, found_any: &mut bool) {
        if let Some(hex) = val {
            *found_any = true;
            if slot.is_none() {
                *slot = Some(hex);
            }
        }
    }

    fn parse_colors_toml(&mut self, raw: &str) {
        if let Ok(val) = raw.parse::<toml::Value>() {
            if let Some(tbl) = val.as_table() {
                let get = |k: &str| tbl.get(k).and_then(|v| v.as_str()).and_then(normalize_hex);
                Self::set_if_none(&mut self.bg, get("background"), &mut self.found_any);
                Self::set_if_none(&mut self.fg, get("foreground"), &mut self.found_any);
                Self::set_if_none(&mut self.accent, get("accent"), &mut self.found_any);
                Self::set_if_none(
                    &mut self.surface,
                    get("surface").or_else(|| get("selection_background")),
                    &mut self.found_any,
                );
                for idx in 0..16 {
                    let key = format!("color{idx}");
                    if let Some(hex) = get(&key) {
                        self.found_any = true;
                        if self.ansi[idx].is_none() {
                            self.ansi[idx] = Some(hex);
                        }
                    }
                }
            }
        }
    }

    fn parse_alacritty_toml(&mut self, raw: &str) {
        if let Ok(val) = raw.parse::<toml::Value>() {
            let colors = val.get("colors").and_then(|v| v.as_table());
            if let Some(colors) = colors {
                if let Some(primary) = colors.get("primary").and_then(|v| v.as_table()) {
                    let get = |k: &str| {
                        primary
                            .get(k)
                            .and_then(|v| v.as_str())
                            .and_then(normalize_hex)
                    };
                    Self::set_if_none(&mut self.bg, get("background"), &mut self.found_any);
                    Self::set_if_none(&mut self.fg, get("foreground"), &mut self.found_any);
                }
                if let Some(normal) = colors.get("normal").and_then(|v| v.as_table()) {
                    let names = [
                        ("black", 0),
                        ("red", 1),
                        ("green", 2),
                        ("yellow", 3),
                        ("blue", 4),
                        ("magenta", 5),
                        ("cyan", 6),
                        ("white", 7),
                    ];
                    for (name, idx) in names {
                        if let Some(hex) = normal
                            .get(name)
                            .and_then(|v| v.as_str())
                            .and_then(normalize_hex)
                        {
                            self.found_any = true;
                            if self.ansi[idx].is_none() {
                                self.ansi[idx] = Some(hex);
                            }
                        }
                    }
                }
                if let Some(bright) = colors.get("bright").and_then(|v| v.as_table()) {
                    let names = [
                        ("black", 8),
                        ("red", 9),
                        ("green", 10),
                        ("yellow", 11),
                        ("blue", 12),
                        ("magenta", 13),
                        ("cyan", 14),
                        ("white", 15),
                    ];
                    for (name, idx) in names {
                        if let Some(hex) = bright
                            .get(name)
                            .and_then(|v| v.as_str())
                            .and_then(normalize_hex)
                        {
                            self.found_any = true;
                            if self.ansi[idx].is_none() {
                                self.ansi[idx] = Some(hex);
                            }
                        }
                    }
                }
            }
        }
    }

    fn parse_kitty_conf(&mut self, raw: &str) {
        for raw_line in raw.lines() {
            let trimmed = raw_line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let mut parts = trimmed.split_whitespace();
            let Some(key) = parts.next() else {
                continue;
            };
            let Some(val) = parts.next() else {
                continue;
            };
            let Some(hex) = normalize_hex(val) else {
                continue;
            };
            match key {
                "background" => Self::set_if_none(&mut self.bg, Some(hex), &mut self.found_any),
                "foreground" => Self::set_if_none(&mut self.fg, Some(hex), &mut self.found_any),
                "active_border_color" => {
                    Self::set_if_none(&mut self.accent, Some(hex), &mut self.found_any)
                }
                "inactive_border_color" => {
                    Self::set_if_none(&mut self.border_unfocused, Some(hex), &mut self.found_any)
                }
                "selection_background" => {
                    Self::set_if_none(&mut self.surface, Some(hex), &mut self.found_any)
                }
                _ => {
                    if let Some(num) = key.strip_prefix("color") {
                        if let Ok(idx) = num.parse::<usize>() {
                            if idx < 16 {
                                self.found_any = true;
                                if self.ansi[idx].is_none() {
                                    self.ansi[idx] = Some(hex);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn parse_hyprland_conf(&mut self, raw: &str) {
        for raw_line in raw.lines() {
            let trimmed = raw_line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((lhs, rhs)) = trimmed.split_once('=') else {
                continue;
            };
            let key = lhs.trim();
            let colors = extract_hypr_rgb_colors(rhs);
            if colors.is_empty() {
                continue;
            }
            if key.ends_with("col.active_border") {
                Self::set_if_none(
                    &mut self.accent,
                    colors.first().cloned(),
                    &mut self.found_any,
                );
                if colors.len() >= 2 {
                    Self::set_if_none(
                        &mut self.accent_alt,
                        colors.get(1).cloned(),
                        &mut self.found_any,
                    );
                }
            } else if key.ends_with("col.inactive_border") {
                Self::set_if_none(
                    &mut self.border_unfocused,
                    colors.first().cloned(),
                    &mut self.found_any,
                );
            }
        }
    }

    fn parse_waybar_css(&mut self, raw: &str) {
        for line in raw.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("@define-color") {
                let mut parts = rest.split_whitespace();
                let Some(name) = parts.next() else {
                    continue;
                };
                let Some(val) = parts.next() else {
                    continue;
                };
                let Some(hex) = normalize_hex(val) else {
                    continue;
                };
                match name.to_ascii_lowercase().as_str() {
                    "background" | "bg" | "base" => {
                        Self::set_if_none(&mut self.bg, Some(hex), &mut self.found_any)
                    }
                    "surface" | "mantle" | "crust" => {
                        Self::set_if_none(&mut self.surface, Some(hex), &mut self.found_any)
                    }
                    "foreground" | "fg" | "text" => {
                        Self::set_if_none(&mut self.fg, Some(hex), &mut self.found_any)
                    }
                    "accent" | "primary" | "highlight" | "blue" => {
                        Self::set_if_none(&mut self.accent, Some(hex), &mut self.found_any)
                    }
                    "secondary" | "accent_alt" | "cyan" | "teal" => {
                        Self::set_if_none(&mut self.accent_alt, Some(hex), &mut self.found_any)
                    }
                    "border" | "inactive" | "muted" => Self::set_if_none(
                        &mut self.border_unfocused,
                        Some(hex),
                        &mut self.found_any,
                    ),
                    "urgent" | "red" | "error" | "critical" => {
                        Self::set_if_none(&mut self.urgent, Some(hex), &mut self.found_any)
                    }
                    _ => {}
                }
            }
        }
    }
}

fn extract_hypr_rgb_colors(rhs: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = rhs;
    while let Some(pos) = rest.find("rgb") {
        rest = &rest[pos + 3..];
        let is_rgba = rest.starts_with('a');
        if is_rgba {
            rest = &rest[1..];
        }
        if let Some(after_open) = rest.strip_prefix('(') {
            if let Some(close) = after_open.find(')') {
                let inner = after_open[..close].trim();
                if let Some(hex) = normalize_hex(inner) {
                    out.push(hex);
                }
                rest = &after_open[close + 1..];
            } else {
                break;
            }
        }
    }
    out
}

fn find_first_wallpaper(dir: &Path) -> Option<PathBuf> {
    let bg_dir = dir.join("backgrounds");
    let entries = fs::read_dir(&bg_dir).ok()?;
    let mut candidates: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "jpg" | "jpeg" | "png" | "webp"
                        )
                    })
                    .unwrap_or(false)
        })
        .collect();
    candidates.sort();
    candidates.into_iter().next()
}

/// Parses an Omarchy theme directory (`colors.toml`, `alacritty.toml`, `kitty.conf`, `hyprland.conf`, `waybar.css`, `backgrounds/`).
pub fn parse_omarchy_dir(dir: &Path, fallback_slug: &str) -> Result<ImportedTheme, String> {
    if !dir.is_dir() {
        return Err(format!("theme directory does not exist: {}", dir.display()));
    }

    let mut raw = RawPalette::default();

    if let Ok(text) = fs::read_to_string(dir.join("colors.toml")) {
        raw.parse_colors_toml(&text);
    }
    if let Ok(text) = fs::read_to_string(dir.join("alacritty.toml")) {
        raw.parse_alacritty_toml(&text);
    }
    if let Ok(text) = fs::read_to_string(dir.join("kitty.conf")) {
        raw.parse_kitty_conf(&text);
    }
    if let Ok(text) = fs::read_to_string(dir.join("hyprland.conf")) {
        raw.parse_hyprland_conf(&text);
    }

    let waybar_css = fs::read_to_string(dir.join("waybar.css")).ok();
    if let Some(css) = &waybar_css {
        raw.parse_waybar_css(css);
    }

    if !raw.found_any && waybar_css.is_none() {
        return Err(format!(
            "no supported Omarchy theme files found in {} (expected colors.toml, alacritty.toml, kitty.conf, hyprland.conf, or waybar.css)",
            dir.display()
        ));
    }

    let bg = raw.bg.unwrap_or_else(|| "#11131a".into());
    let is_dark = is_dark_hex(&bg);
    let fg = raw.fg.unwrap_or_else(|| {
        if is_dark {
            "#e9ecf4".into()
        } else {
            "#182520".into()
        }
    });

    let surface = raw
        .surface
        .filter(|s| !s.eq_ignore_ascii_case(&bg))
        .or_else(|| raw.ansi[0].clone().filter(|s| !s.eq_ignore_ascii_case(&bg)))
        .unwrap_or_else(|| {
            if is_dark {
                shift_hex(&bg, 12)
            } else {
                shift_hex(&bg, -12)
            }
        });

    let accent = raw
        .accent
        .or_else(|| raw.ansi[4].clone())
        .or_else(|| raw.ansi[6].clone())
        .or_else(|| raw.ansi[2].clone())
        .unwrap_or_else(|| {
            if is_dark {
                "#8aa6f8".into()
            } else {
                "#2d7360".into()
            }
        });

    let accent_alt = raw
        .accent_alt
        .filter(|c| !c.eq_ignore_ascii_case(&accent))
        .or_else(|| {
            [6usize, 5, 2, 4, 3]
                .into_iter()
                .filter_map(|i| raw.ansi[i].clone())
                .find(|c| !c.eq_ignore_ascii_case(&accent))
        })
        .unwrap_or_else(|| blend_hex(&accent, &fg, 0.25));

    let border_unfocused = raw
        .border_unfocused
        .filter(|c| !c.eq_ignore_ascii_case(&bg))
        .or_else(|| raw.ansi[8].clone().filter(|c| !c.eq_ignore_ascii_case(&bg)))
        .unwrap_or_else(|| blend_hex(&bg, &fg, 0.22));

    let urgent = raw
        .urgent
        .or_else(|| raw.ansi[1].clone())
        .or_else(|| raw.ansi[9].clone())
        .unwrap_or_else(|| "#e87a82".into());

    let slug = sanitize_slug(fallback_slug);
    let title = title_from_slug(&slug);
    let wallpaper_path = find_first_wallpaper(dir).map(|p| p.display().to_string());

    Ok(ImportedTheme {
        slug,
        title,
        source: dir.display().to_string(),
        is_dark,
        bg,
        surface,
        fg,
        accent,
        accent_alt,
        border_unfocused,
        urgent,
        wallpaper_path,
        waybar_css,
        agent_used: "deterministic".into(),
    })
}

/// Builds a concise structured prompt asking an external AI agent to refine the Omarchy theme palette.
pub fn build_agent_prompt(theme: &ImportedTheme, dir_listing: &[String]) -> String {
    let files = if dir_listing.is_empty() {
        "(none)".to_string()
    } else {
        dir_listing.join(", ")
    };
    format!(
        "You are converting an Omarchy Linux theme (`{title}`, slug `{slug}`) into VapourOS desktop palette tokens.\n\
         Files in theme directory: {files}\n\
         Current deterministic palette:\n\
         {{\"bg\":\"{bg}\",\"surface\":\"{surface}\",\"fg\":\"{fg}\",\"accent\":\"{accent}\",\"accent_alt\":\"{accent_alt}\",\"border_unfocused\":\"{border}\",\"urgent\":\"{urgent}\"}}\n\
         Return ONLY a single JSON object with #rrggbb hex values for any keys you want to refine \
         (`bg`, `surface`, `fg`, `accent`, `accent_alt`, `border_unfocused`, `urgent`) to maximize contrast and visual harmony.",
        title = theme.title,
        slug = theme.slug,
        bg = theme.bg,
        surface = theme.surface,
        fg = theme.fg,
        accent = theme.accent,
        accent_alt = theme.accent_alt,
        border = theme.border_unfocused,
        urgent = theme.urgent,
    )
}

fn unescape_json_fragment(s: &str) -> String {
    s.replace("\\\"", "\"")
        .replace("\\n", "\n")
        .replace("\\t", "\t")
        .replace("\\\\", "\\")
}

fn extract_json_string_field(json_text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let mut search_from = 0;
    while let Some(pos) = json_text[search_from..].find(&needle) {
        let after_key = &json_text[search_from + pos + needle.len()..];
        let trimmed = after_key.trim_start();
        if let Some(after_colon) = trimmed.strip_prefix(':') {
            let val_part = after_colon.trim_start();
            if let Some(after_quote) = val_part.strip_prefix('"') {
                if let Some(end_quote) = after_quote.find('"') {
                    let raw_val = &after_quote[..end_quote];
                    if let Some(hex) = normalize_hex(raw_val) {
                        return Some(hex);
                    }
                }
            }
        }
        search_from += pos + needle.len();
    }
    None
}

/// Parses a JSON object (including markdown-fenced or escaped API-wrapped JSON) into a `ThemeColorPatch`.
pub fn parse_agent_json_patch(raw: &str) -> Option<ThemeColorPatch> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Try direct text first, then unescaped text (handles OpenAI/Ollama JSON envelope replies).
    for candidate in [trimmed.to_string(), unescape_json_fragment(trimmed)] {
        let body = if let Some(start) = candidate.find('{') {
            if let Some(end) = candidate.rfind('}') {
                if end > start {
                    &candidate[start..=end]
                } else {
                    continue;
                }
            } else {
                continue;
            }
        } else {
            continue;
        };

        let patch = ThemeColorPatch {
            bg: extract_json_string_field(body, "bg")
                .or_else(|| extract_json_string_field(body, "background")),
            surface: extract_json_string_field(body, "surface"),
            fg: extract_json_string_field(body, "fg")
                .or_else(|| extract_json_string_field(body, "foreground")),
            accent: extract_json_string_field(body, "accent"),
            accent_alt: extract_json_string_field(body, "accent_alt"),
            border_unfocused: extract_json_string_field(body, "border_unfocused"),
            urgent: extract_json_string_field(body, "urgent"),
        };

        if !patch.is_empty() {
            return Some(patch);
        }
    }

    None
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

fn call_openai_compatible(endpoint: &str, model: &str, prompt: &str) -> Option<String> {
    let url = format!("{}/v1/chat/completions", endpoint.trim_end_matches('/'));
    let payload = format!(
        "{{\"model\":\"{}\",\"temperature\":0.1,\"messages\":[{{\"role\":\"user\",\"content\":\"{}\"}}]}}",
        json_escape(model),
        json_escape(prompt),
    );
    let output = Command::new("curl")
        .args([
            "-fsS",
            "--connect-timeout",
            "2",
            "--max-time",
            "6",
            "-H",
            "Content-Type: application/json",
            "-d",
            &payload,
            &url,
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

fn call_ollama(endpoint: &str, model: &str, prompt: &str) -> Option<String> {
    let url = format!("{}/api/generate", endpoint.trim_end_matches('/'));
    let payload = format!(
        "{{\"model\":\"{}\",\"prompt\":\"{}\",\"stream\":false}}",
        json_escape(model),
        json_escape(prompt),
    );
    let output = Command::new("curl")
        .args([
            "-fsS",
            "--connect-timeout",
            "2",
            "--max-time",
            "6",
            "-H",
            "Content-Type: application/json",
            "-d",
            &payload,
            &url,
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

fn call_cli_agent(bin: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(bin).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

fn collect_dir_listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

/// Attempts to enrich `theme` using the selected external AI agent, failing open cleanly to `"deterministic"`.
pub fn try_enrich_with_agent(
    theme: &mut ImportedTheme,
    dir: &Path,
    agent: AgentKind,
    ai_cfg: &AiConfig,
) -> String {
    if agent == AgentKind::None {
        theme.agent_used = "deterministic".into();
        return theme.agent_used.clone();
    }

    let listing = collect_dir_listing(dir);
    let prompt = build_agent_prompt(theme, &listing);

    let try_odysseus = |t: &mut ImportedTheme| -> Option<&'static str> {
        let model = if ai_cfg.ajax_enabled {
            &ai_cfg.ajax_model
        } else {
            &ai_cfg.local_model
        };
        let raw = call_openai_compatible(&ai_cfg.odysseus_endpoint, model, &prompt)?;
        let patch = parse_agent_json_patch(&raw)?;
        if patch.apply_to(t) > 0 {
            Some("odysseus-ajax")
        } else {
            None
        }
    };

    let try_ollama = |t: &mut ImportedTheme| -> Option<&'static str> {
        let raw = call_ollama(&ai_cfg.local_endpoint, &ai_cfg.local_model, &prompt)?;
        let patch = parse_agent_json_patch(&raw)?;
        if patch.apply_to(t) > 0 {
            Some("ollama")
        } else {
            None
        }
    };

    let used: Option<&'static str> = match agent {
        AgentKind::None => None,
        AgentKind::Odysseus => try_odysseus(theme),
        AgentKind::Ollama => try_ollama(theme),
        AgentKind::Claude => call_cli_agent("claude", &["-p", &prompt])
            .and_then(|raw| parse_agent_json_patch(&raw))
            .filter(|patch| patch.apply_to(theme) > 0)
            .map(|_| "claude"),
        AgentKind::Codex => call_cli_agent("codex", &["exec", &prompt])
            .and_then(|raw| parse_agent_json_patch(&raw))
            .filter(|patch| patch.apply_to(theme) > 0)
            .map(|_| "codex"),
        AgentKind::Auto => {
            if ai_cfg.odysseus_enabled {
                try_odysseus(theme).or_else(|| {
                    if ai_cfg.mode != AiMode::Off {
                        try_ollama(theme)
                    } else {
                        None
                    }
                })
            } else if ai_cfg.mode != AiMode::Off && ai_cfg.local_runtime == "ollama" {
                try_ollama(theme)
            } else {
                None
            }
        }
    };

    theme.agent_used = used.unwrap_or("deterministic").into();
    theme.agent_used.clone()
}

fn bare(hex: &str) -> &str {
    hex.trim_start_matches('#')
}

/// Applies an `ImportedTheme` cleanly across all VapourOS desktop targets (`foot`, `gtk-3.0`, `gtk-4.0`,
/// `kdeglobals`, `fuzzel`, `mako`, `starship`, `hypr`, `niri`, `noctalia`, `vapour/theme`, `wallpaper.toml`,
/// and `waybar/style.css` when bundled).
pub fn apply_imported_theme(cfg_dir: &Path, theme: &ImportedTheme) -> Result<Vec<PathBuf>, String> {
    let mode: WallpaperMode = read_wallpaper_mode(cfg_dir);
    let geom = RiceGeometry::load_or_default(cfg_dir);
    geom.save(cfg_dir)?;

    let accent_fg = if is_dark_hex(&theme.accent) {
        "#f6faf8"
    } else {
        "#0b0d14"
    };
    let plate = theme
        .wallpaper_path
        .as_deref()
        .unwrap_or("/usr/share/vapour/plates/stardust.jpg");

    let foot_ini = format!(
        "# VapourOS Rice — foot ({title} · Omarchy)\n\
         [main]\n\
         font={font}:size={size},Symbols Nerd Font Mono:size={size},Noto Color Emoji:size={size},DejaVu Sans Mono:size={size}\n\
         pad=12x10 center\n\
         dpi-aware=yes\n\
         term=xterm-256color\n\n\
         [cursor]\n\
         style=beam\n\
         blink=no\n\n\
         [colors]\n\
         alpha={alpha}\n\
         background={bg}\n\
         foreground={fg}\n\
         selection-background={accent}\n\
         selection-foreground={accent_fg}\n\
         regular0={surface}\n\
         regular1={urgent}\n\
         regular2={accent}\n\
         regular3={accent_alt}\n\
         regular4={accent}\n\
         regular5={accent_alt}\n\
         regular6={accent_alt}\n\
         regular7={fg}\n\
         bright0={border}\n\
         bright1={urgent}\n\
         bright2={accent}\n\
         bright3={accent_alt}\n\
         bright4={accent}\n\
         bright5={accent_alt}\n\
         bright6={accent_alt}\n\
         bright7={fg}\n",
        title = theme.title,
        font = geom.font_family,
        size = geom.font_size,
        alpha = if theme.is_dark { "0.94" } else { "0.97" },
        bg = bare(&theme.bg),
        fg = bare(&theme.fg),
        accent = bare(&theme.accent),
        accent_fg = bare(accent_fg),
        accent_alt = bare(&theme.accent_alt),
        surface = bare(&theme.surface),
        border = bare(&theme.border_unfocused),
        urgent = bare(&theme.urgent),
    );

    let gtk_css = format!(
        "/* VapourOS GTK theme: {slug} (Omarchy, radius={r}px, border={b}px) */\n\
         @define-color window_bg_color {bg};\n\
         @define-color window_fg_color {fg};\n\
         @define-color view_bg_color {surface};\n\
         @define-color view_fg_color {fg};\n\
         @define-color headerbar_bg_color {surface};\n\
         @define-color headerbar_fg_color {fg};\n\
         @define-color card_bg_color {surface};\n\
         @define-color card_fg_color {fg};\n\
         @define-color accent_bg_color {accent};\n\
         @define-color accent_fg_color {accent_fg};\n\
         @define-color error_color {urgent};\n\
         window, .card, button, entry, popover > contents {{ border-radius: {r}px; }}\n",
        slug = theme.slug,
        r = geom.corner_radius,
        b = geom.border_width,
        bg = theme.bg,
        fg = theme.fg,
        surface = theme.surface,
        accent = theme.accent,
        urgent = theme.urgent,
    );

    let kdeglobals = format!(
        "# VapourOS Qt / KDE palette: {slug} (Omarchy)\n\
         [General]\n\
         ColorScheme=VapourOS-{title}\n\
         Name=VapourOS {title}\n\
         [Colors:Window]\n\
         BackgroundNormal={bg}\n\
         ForegroundNormal={fg}\n\
         [Colors:View]\n\
         BackgroundNormal={surface}\n\
         ForegroundNormal={fg}\n\
         [Colors:Button]\n\
         BackgroundNormal={surface}\n\
         ForegroundNormal={fg}\n\
         [Colors:Selection]\n\
         BackgroundNormal={accent}\n\
         ForegroundNormal={accent_fg}\n\
         [Colors:Tooltip]\n\
         BackgroundNormal={surface}\n\
         ForegroundNormal={fg}\n",
        slug = theme.slug,
        title = theme.title,
        bg = theme.bg,
        fg = theme.fg,
        surface = theme.surface,
        accent = theme.accent,
    );

    let fuzzel_ini = format!(
        "# VapourOS Rice — fuzzel ({title})\n\
         [main]\n\
         font={font}:size={size}\n\
         prompt=\"vapour ❯ \"\n\
         width=44\n\
         lines=10\n\
         terminal=foot\n\n\
         [colors]\n\
         background={surface}f2\n\
         text={fg}ff\n\
         prompt={accent}ff\n\
         input={fg}ff\n\
         match={accent}ff\n\
         selection={accent}ff\n\
         selection-text={accent_fg}ff\n\
         border={accent}dd\n\n\
         [border]\n\
         width={bw}\n\
         radius={r}\n",
        title = theme.title,
        font = geom.font_family,
        size = geom.font_size + 1,
        surface = bare(&theme.surface),
        fg = bare(&theme.fg),
        accent = bare(&theme.accent),
        accent_fg = bare(accent_fg),
        bw = geom.border_width,
        r = geom.corner_radius,
    );

    let mako_cfg = format!(
        "# VapourOS Rice — mako ({title})\n\
         font={font} {size}\n\
         background-color={surface}ee\n\
         text-color={fg}\n\
         border-color={accent}\n\
         border-size={bw}\n\
         border-radius={r}\n\
         padding=12\n\
         margin={margin}\n\
         default-timeout=4500\n\n\
         [urgency=high]\n\
         border-color={urgent}\n\
         default-timeout=0\n",
        title = theme.title,
        font = geom.font_family,
        size = geom.font_size.saturating_sub(1).max(9),
        surface = theme.surface,
        fg = theme.fg,
        accent = theme.accent,
        bw = geom.border_width,
        r = geom.corner_radius,
        margin = geom.gaps_out.max(8),
        urgent = theme.urgent,
    );

    let starship_toml = format!(
        "# VapourOS Rice — Starship ({title})\n\
         add_newline = false\n\
         format = \"$directory$git_branch$git_status$character\"\n\n\
         [directory]\n\
         style = \"bold {accent}\"\n\
         truncation_length = 3\n\n\
         [git_branch]\n\
         style = \"bold {accent_alt}\"\n\n\
         [character]\n\
         success_symbol = \"[❯](bold {accent})\"\n\
         error_symbol = \"[❯](bold {urgent})\"\n",
        title = theme.title,
        accent = theme.accent,
        accent_alt = theme.accent_alt,
        urgent = theme.urgent,
    );

    let hypr_conf = format!(
        "# VapourOS Rice — Hyprland ({title})\n\
         general {{\n\
             gaps_in = {gi}\n\
             gaps_out = {go}\n\
             border_size = {bw}\n\
             col.active_border = rgb({focused}) rgb({alt}) 45deg\n\
             col.inactive_border = rgb({unfocused})\n\
             layout = dwindle\n\
         }}\n\
         decoration {{\n\
             rounding = {r}\n\
         }}\n",
        title = theme.title,
        gi = geom.gaps_in,
        go = geom.gaps_out,
        bw = geom.border_width,
        r = geom.corner_radius,
        focused = bare(&theme.accent),
        alt = bare(&theme.accent_alt),
        unfocused = bare(&theme.border_unfocused),
    );

    let niri_kdl = format!(
        "// VapourOS Rice — Niri ({title})\n\
         layout {{\n\
             gaps {go}\n\
             focus-ring {{\n\
                 width {bw}\n\
                 active-color \"{focused}\"\n\
                 inactive-color \"{unfocused}\"\n\
             }}\n\
         }}\n\
         window-rule {{\n\
             geometry-corner-radius {r}\n\
             clip-to-geometry true\n\
         }}\n",
        title = theme.title,
        go = geom.gaps_out,
        bw = geom.border_width,
        r = geom.corner_radius,
        focused = theme.accent,
        unfocused = theme.border_unfocused,
    );

    let wallpaper_toml = format!(
        "# VapourOS Wallpaper Profile — {title} (Omarchy)\n\
         theme = \"{slug}\"\n\
         mode = \"{mode}\"\n\
         still_plate = \"{plate}\"\n\
         live_preset = \"nebula-drift\"\n\
         live_hz = 24\n\
         scrim_percent = 38\n\
         pause_on_fullscreen = true\n",
        title = theme.title,
        slug = theme.slug,
        mode = mode.as_str(),
    );

    let mut files: Vec<(PathBuf, String)> = vec![
        (cfg_dir.join("vapour/theme"), format!("{}\n", theme.slug)),
        (cfg_dir.join("vapour/wallpaper.toml"), wallpaper_toml),
        (cfg_dir.join("foot/foot.ini"), foot_ini),
        (cfg_dir.join("gtk-3.0/gtk.css"), gtk_css.clone()),
        (cfg_dir.join("gtk-4.0/gtk.css"), gtk_css),
        (cfg_dir.join("kdeglobals"), kdeglobals),
        (cfg_dir.join("fuzzel/fuzzel.ini"), fuzzel_ini),
        (cfg_dir.join("mako/config"), mako_cfg),
        (cfg_dir.join("starship.toml"), starship_toml),
        (cfg_dir.join("hypr/vapouros.conf"), hypr_conf),
        (cfg_dir.join("niri/vapouros.kdl"), niri_kdl),
    ];

    if let Some(css) = &theme.waybar_css {
        files.push((cfg_dir.join("waybar/style.css"), css.clone()));
    }

    let mut written = Vec::with_capacity(files.len() + 1);
    for (path, content) in files {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        fs::write(&path, content)
            .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
        written.push(path);
    }

    let mut noctalia = NoctaliaConfig::load_or_default(cfg_dir, theme_or_default("stardust"));
    noctalia.general.theme = theme.slug.clone();
    noctalia.general.wallpaper_path = plate.into();
    noctalia.colors.background = theme.bg.clone();
    noctalia.colors.surface = theme.surface.clone();
    noctalia.colors.foreground = theme.fg.clone();
    noctalia.colors.accent = theme.accent.clone();
    noctalia.colors.accent_foreground = accent_fg.into();
    noctalia.colors.border = theme.border_unfocused.clone();
    noctalia.colors.urgent = theme.urgent.clone();
    noctalia.sync_geometry(&geom);
    written.push(noctalia.save(cfg_dir)?);

    Ok(written)
}

/// Clones or reads an Omarchy theme, optionally enriches it via an AI agent, saves it to
/// `<cfg_dir>/vapour/themes/<slug>.toml`, copies any wallpaper to `<cfg_dir>/vapour/plates/`,
/// and applies it across VapourOS desktop targets when `apply_now` is true.
pub fn install_omarchy_theme(
    source: &str,
    cfg_dir: &Path,
    agent: AgentKind,
    apply_now: bool,
) -> Result<ImportedTheme, String> {
    let parsed_source = parse_theme_source(source)?;
    let ai_cfg = AiConfig::load_or_default(cfg_dir);

    let (work_dir, fallback_slug, temp_dir_to_clean) = match parsed_source {
        ThemeSource::LocalDir(path) => {
            if !path.is_dir() {
                return Err(format!(
                    "local theme directory not found: {}",
                    path.display()
                ));
            }
            let slug = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(sanitize_slug)
                .unwrap_or_else(|| "omarchy-theme".into());
            (path, slug, None)
        }
        ThemeSource::GitHttps { url, slug } => {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let tmp = std::env::temp_dir().join(format!(
                "vapour-omarchy-{}-{}-{stamp}",
                slug,
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&tmp);
            let out = Command::new("git")
                .args(["clone", "--depth", "1", "--", &url])
                .arg(&tmp)
                .output()
                .map_err(|e| format!("failed to run git clone: {e}"))?;
            if !out.status.success() {
                let _ = fs::remove_dir_all(&tmp);
                let stderr = String::from_utf8_lossy(&out.stderr);
                return Err(format!("git clone failed for {url}: {}", stderr.trim()));
            }
            (tmp.clone(), slug, Some(tmp))
        }
    };

    let result = (|| -> Result<ImportedTheme, String> {
        let mut theme = parse_omarchy_dir(&work_dir, &fallback_slug)?;
        theme.source = source.trim().to_string();
        try_enrich_with_agent(&mut theme, &work_dir, agent, &ai_cfg);

        // Copy bundled wallpaper into `<cfg_dir>/vapour/plates/<slug>.<ext>` before temp cleanup.
        if let Some(src_wp) = theme.wallpaper_path.clone() {
            let src_path = Path::new(&src_wp);
            if src_path.is_file() {
                let ext = src_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_lowercase())
                    .unwrap_or_else(|| "png".into());
                let plates_dir = cfg_dir.join("vapour/plates");
                fs::create_dir_all(&plates_dir)
                    .map_err(|e| format!("failed to create {}: {e}", plates_dir.display()))?;
                let dest = plates_dir.join(format!("{}.{ext}", theme.slug));
                fs::copy(src_path, &dest)
                    .map_err(|e| format!("failed to copy wallpaper to {}: {e}", dest.display()))?;
                theme.wallpaper_path = Some(dest.display().to_string());
            }
        }

        // Persist theme manifest to `<cfg_dir>/vapour/themes/<slug>.toml`.
        let themes_dir = cfg_dir.join("vapour/themes");
        fs::create_dir_all(&themes_dir)
            .map_err(|e| format!("failed to create {}: {e}", themes_dir.display()))?;
        let manifest_path = themes_dir.join(format!("{}.toml", theme.slug));
        let body =
            toml::to_string_pretty(&theme).map_err(|e| format!("toml encode failed: {e}"))?;
        fs::write(
            &manifest_path,
            format!("# VapourOS Imported Omarchy Theme\n{body}"),
        )
        .map_err(|e| format!("failed to write {}: {e}", manifest_path.display()))?;

        if apply_now {
            apply_imported_theme(cfg_dir, &theme)?;
        }

        Ok(theme)
    })();

    if let Some(tmp) = temp_dir_to_clean {
        let _ = fs::remove_dir_all(&tmp);
    }

    result
}

/// Lists all installed Omarchy themes from `<cfg_dir>/vapour/themes/*.toml`.
pub fn list_installed_omarchy_themes(cfg_dir: &Path) -> Vec<ImportedTheme> {
    let themes_dir = cfg_dir.join("vapour/themes");
    let Ok(entries) = fs::read_dir(themes_dir) else {
        return Vec::new();
    };
    let mut themes: Vec<ImportedTheme> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("toml"))
        .filter_map(|p| fs::read_to_string(p).ok())
        .filter_map(|raw| toml::from_str::<ImportedTheme>(&raw).ok())
        .collect();
    themes.sort_by(|a, b| a.slug.cmp(&b.slug));
    themes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_tmp_dir(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "vapour-omarchy-test-{label}-{}-{stamp}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parse_theme_source_handles_valid_and_rejects_unsafe() {
        assert_eq!(
            parse_theme_source("basecamp/omarchy-tokyo-night-theme").unwrap(),
            ThemeSource::GitHttps {
                url: "https://github.com/basecamp/omarchy-tokyo-night-theme.git".into(),
                slug: "tokyo-night".into(),
            }
        );

        assert_eq!(
            parse_theme_source("https://github.com/user/catppuccin-mocha.git").unwrap(),
            ThemeSource::GitHttps {
                url: "https://github.com/user/catppuccin-mocha.git".into(),
                slug: "catppuccin-mocha".into(),
            }
        );

        assert_eq!(
            parse_theme_source("/tmp/my-omarchy-theme").unwrap(),
            ThemeSource::LocalDir(PathBuf::from("/tmp/my-omarchy-theme"))
        );

        // Reject non-HTTPS, SSH, shell metacharacters, and path traversal
        assert!(parse_theme_source("http://github.com/a/b").is_err());
        assert!(parse_theme_source("ssh://git@github.com/a/b.git").is_err());
        assert!(parse_theme_source("git@github.com:a/b.git").is_err());
        assert!(parse_theme_source("git://github.com/a/b.git").is_err());
        assert!(parse_theme_source("owner/repo;rm -rf /").is_err());
        assert!(parse_theme_source("owner/$(whoami)").is_err());
        assert!(parse_theme_source("owner/..").is_err());
        assert!(parse_theme_source("https://github.com/owner/../evil").is_err());
        assert!(parse_theme_source("-owner/repo").is_err());
        assert!(parse_theme_source("").is_err());
    }

    #[test]
    fn parse_omarchy_dir_merges_multi_format_files_and_wallpaper() {
        let dir = unique_tmp_dir("parse");

        fs::write(
            dir.join("colors.toml"),
            r##"
background = "#1a1b26"
foreground = "#c0caf5"
color0 = "#15161e"
color1 = "#f7768e"
color4 = "#7aa2f7"
color6 = "#7dcfff"
color8 = "#414868"
"##,
        )
        .unwrap();

        fs::write(
            dir.join("alacritty.toml"),
            r##"
[colors.primary]
background = "#1a1b26"
foreground = "#c0caf5"

[colors.normal]
red = "#f7768e"
blue = "#7aa2f7"
"##,
        )
        .unwrap();

        fs::write(
            dir.join("hyprland.conf"),
            "general {\n    col.active_border = rgb(bb9af7) rgb(7dcfff) 45deg\n    col.inactive_border = rgb(414868)\n}\n",
        )
        .unwrap();

        fs::write(
            dir.join("waybar.css"),
            "@define-color background #1a1b26;\n@define-color foreground #c0caf5;\nwindow#waybar { background: @background; }\n",
        )
        .unwrap();

        let bgs = dir.join("backgrounds");
        fs::create_dir_all(&bgs).unwrap();
        fs::write(bgs.join("01-city.png"), b"fake-png-bytes").unwrap();

        let theme = parse_omarchy_dir(&dir, "omarchy-tokyo-night-theme").unwrap();
        assert_eq!(theme.slug, "tokyo-night");
        assert_eq!(theme.title, "Tokyo Night");
        assert!(theme.is_dark);
        assert_eq!(theme.bg, "#1a1b26");
        assert_eq!(theme.surface, "#15161e");
        assert_eq!(theme.fg, "#c0caf5");
        assert_eq!(theme.accent, "#bb9af7");
        assert_eq!(theme.accent_alt, "#7dcfff");
        assert_eq!(theme.border_unfocused, "#414868");
        assert_eq!(theme.urgent, "#f7768e");
        assert!(theme
            .wallpaper_path
            .as_deref()
            .unwrap()
            .ends_with("01-city.png"));
        assert!(theme
            .waybar_css
            .as_deref()
            .unwrap()
            .contains("window#waybar"));
        assert_eq!(theme.agent_used, "deterministic");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_omarchy_dir_supports_kitty_and_light_theme_derivation() {
        let dir = unique_tmp_dir("kitty-light");
        fs::write(
            dir.join("kitty.conf"),
            "# Light theme\nbackground #f5f7f6\nforeground #1c2421\ncolor1 #c93b4b\ncolor4 #2f6f9f\n",
        )
        .unwrap();

        let theme = parse_omarchy_dir(&dir, "paper-day").unwrap();
        assert!(!theme.is_dark);
        assert_eq!(theme.bg, "#f5f7f6");
        assert_ne!(theme.surface, theme.bg);
        assert_ne!(theme.border_unfocused, theme.bg);
        assert_eq!(theme.accent, "#2f6f9f");
        assert_eq!(theme.urgent, "#c93b4b");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_agent_json_patch_handles_fences_and_escaped_envelopes() {
        let fenced = r##"Here is the refined palette:
```json
{
  "accent": "#ff9e64",
  "surface": "#24283b",
  "urgent": "not-a-color"
}
```
"##;
        let patch = parse_agent_json_patch(fenced).unwrap();
        assert_eq!(patch.accent.as_deref(), Some("#ff9e64"));
        assert_eq!(patch.surface.as_deref(), Some("#24283b"));
        assert_eq!(patch.urgent, None);

        let wrapped = r##"{"choices":[{"message":{"content":"{\"bg\":\"#0e1117\",\"accent_alt\":\"#73daca\"}"}}]}"##;
        let patch2 = parse_agent_json_patch(wrapped).unwrap();
        assert_eq!(patch2.bg.as_deref(), Some("#0e1117"));
        assert_eq!(patch2.accent_alt.as_deref(), Some("#73daca"));

        assert!(parse_agent_json_patch("no json here").is_none());
    }

    #[test]
    fn install_omarchy_theme_end_to_end_in_temp_dir() {
        let src_dir = unique_tmp_dir("e2e-src");
        let cfg_dir = unique_tmp_dir("e2e-cfg");

        fs::write(
            src_dir.join("colors.toml"),
            "background = \"#10141b\"\nforeground = \"#dce6f2\"\naccent = \"#5ccfe6\"\ncolor1 = \"#f28779\"\ncolor6 = \"#95e6cb\"\n",
        )
        .unwrap();
        fs::write(
            src_dir.join("waybar.css"),
            "@define-color accent #5ccfe6;\n* { color: #dce6f2; }\n",
        )
        .unwrap();
        let bg_dir = src_dir.join("backgrounds");
        fs::create_dir_all(&bg_dir).unwrap();
        fs::write(bg_dir.join("fjord.jpg"), b"jpeg-stub").unwrap();

        let installed = install_omarchy_theme(
            &src_dir.display().to_string(),
            &cfg_dir,
            AgentKind::None,
            true,
        )
        .unwrap();

        assert_eq!(installed.agent_used, "deterministic");
        assert!(cfg_dir
            .join(format!("vapour/themes/{}.toml", installed.slug))
            .is_file());
        assert!(cfg_dir
            .join(format!("vapour/plates/{}.jpg", installed.slug))
            .is_file());
        assert!(cfg_dir.join("waybar/style.css").is_file());
        assert!(cfg_dir.join("foot/foot.ini").is_file());
        assert!(cfg_dir.join("gtk-3.0/gtk.css").is_file());
        assert!(cfg_dir.join("gtk-4.0/gtk.css").is_file());
        assert!(cfg_dir.join("fuzzel/fuzzel.ini").is_file());
        assert!(cfg_dir.join("mako/config").is_file());
        assert!(cfg_dir.join("starship.toml").is_file());
        assert!(cfg_dir.join("hypr/vapouros.conf").is_file());
        assert!(cfg_dir.join("niri/vapouros.kdl").is_file());
        assert!(cfg_dir.join("noctalia/settings.toml").is_file());
        assert!(cfg_dir.join("vapour/wallpaper.toml").is_file());

        let active_slug = fs::read_to_string(cfg_dir.join("vapour/theme")).unwrap();
        assert_eq!(active_slug.trim(), installed.slug);

        let listed = list_installed_omarchy_themes(&cfg_dir);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].slug, installed.slug);
        assert_eq!(listed[0].accent, "#5ccfe6");

        let prompt = build_agent_prompt(&installed, &["colors.toml".into(), "waybar.css".into()]);
        assert!(prompt.contains(&installed.slug));
        assert!(prompt.contains("#5ccfe6"));

        let _ = fs::remove_dir_all(&src_dir);
        let _ = fs::remove_dir_all(&cfg_dir);
    }
}
