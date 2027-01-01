use std::process::Command;

/// Omarchy Control Center standard component inventory & safe lifecycle manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentSource {
    Pacman,
    AurForeign,
    Flatpak,
    SystemdUnit,
    VapourRice,
}

impl ComponentSource {
    pub fn badge(self) -> &'static str {
        match self {
            Self::Pacman => "pacman",
            Self::AurForeign => "AUR",
            Self::Flatpak => "flatpak",
            Self::SystemdUnit => "systemd",
            Self::VapourRice => "vapour",
        }
    }

    pub fn removable(self) -> bool {
        matches!(self, Self::Pacman | Self::AurForeign | Self::Flatpak)
    }
}

#[derive(Debug, Clone)]
pub struct ComponentEntry {
    pub name: String,
    pub version: String,
    pub source: ComponentSource,
}

#[derive(Debug, Clone)]
pub struct RemovalPreview {
    pub component: String,
    pub command: String,
    pub needs_root: bool,
    pub dependents: Vec<String>,
    pub blocked: bool,
}

/// Loads live system components from pacman, AUR (`pacman -Qm`), Flatpak, and VapourOS modules.
pub fn scan_inventory() -> Vec<ComponentEntry> {
    let mut items = Vec::new();
    // 1. Native pacman explicit packages
    if let Ok(out) = Command::new("pacman").args(["-Qen"]).output() {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines().take(300) {
                let mut parts = line.split_whitespace();
                if let (Some(name), Some(ver)) = (parts.next(), parts.next()) {
                    items.push(ComponentEntry {
                        name: name.into(),
                        version: ver.into(),
                        source: ComponentSource::Pacman,
                    });
                }
            }
        }
    }
    // 2. AUR / foreign packages
    if let Ok(out) = Command::new("pacman").args(["-Qm"]).output() {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines().take(200) {
                let mut parts = line.split_whitespace();
                if let (Some(name), Some(ver)) = (parts.next(), parts.next()) {
                    items.push(ComponentEntry {
                        name: name.into(),
                        version: ver.into(),
                        source: ComponentSource::AurForeign,
                    });
                }
            }
        }
    }
    // 3. Flatpak apps
    if let Ok(out) = Command::new("flatpak")
        .args(["list", "--app", "--columns=application,version"])
        .output()
    {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines().take(100) {
                let mut parts = line.split('\t');
                if let Some(app) = parts.next() {
                    let ver = parts.next().unwrap_or("installed");
                    items.push(ComponentEntry {
                        name: app.trim().into(),
                        version: ver.trim().into(),
                        source: ComponentSource::Flatpak,
                    });
                }
            }
        }
    }
    // 4. Built-in VapourOS rice & core modules (inspection-only, never blindly deleted)
    for (name, ver) in [
        ("vapourwc", "2.1.0 (Blood Wayland compositor)"),
        ("vapour-desk", "2.1.0 (Blood wgpu desktop shell)"),
        ("vapour-cc", "2.1.0 (Rust Omarchy/Noctalia/Ryoku2 CC)"),
        ("vapour-installer", "2.1.0 (Rust independent TUI installer)"),
        ("vapour-rice", "2.1.0 (Ship rice manifest engine)"),
        ("vapourised", "2.1.0 (Blood gaming provisioner)"),
        ("noctalia-config", "5.x (Noctalia Shell VapourOS profile)"),
    ] {
        items.push(ComponentEntry {
            name: name.into(),
            version: ver.into(),
            source: ComponentSource::VapourRice,
        });
    }
    items
}

/// Omarchy guardrail: preview exact command + reverse-dependency check; never cascades.
pub fn preview_removal(entry: &ComponentEntry) -> RemovalPreview {
    if !entry.source.removable() {
        return RemovalPreview {
            component: entry.name.clone(),
            command: "inspection-only (managed by VapourOS)".into(),
            needs_root: false,
            dependents: vec![],
            blocked: true,
        };
    }
    let mut dependents = Vec::new();
    let (command, needs_root) = match entry.source {
        ComponentSource::Pacman | ComponentSource::AurForeign => {
            if let Ok(out) = Command::new("pacman").args(["-Qi", &entry.name]).output() {
                if out.status.success() {
                    for line in String::from_utf8_lossy(&out.stdout).lines() {
                        if let Some(rest) = line.strip_prefix("Required By") {
                            if let Some((_, val)) = rest.split_once(':') {
                                for dep in val.split_whitespace() {
                                    if dep != "None" {
                                        dependents.push(dep.to_string());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            (format!("run0 pacman -R {}", entry.name), true)
        }
        ComponentSource::Flatpak => (format!("flatpak uninstall {}", entry.name), false),
        _ => unreachable!(),
    };
    let blocked = !dependents.is_empty();
    RemovalPreview {
        component: entry.name.clone(),
        command,
        needs_root,
        dependents,
        blocked,
    }
}

/// Omarchy guardrail: typing "y" or "yes" does nothing; exact component name is required.
pub fn confirm_exact_name(component: &str, typed: &str) -> bool {
    !component.is_empty() && typed.trim() == component
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_name_guard_rejects_yes() {
        assert!(!confirm_exact_name("btop", "y"));
        assert!(!confirm_exact_name("btop", "yes"));
        assert!(confirm_exact_name("btop", "btop"));
    }

    #[test]
    fn inspection_only_entries_are_blocked() {
        let entry = ComponentEntry {
            name: "vapourwc".into(),
            version: "2.1.0".into(),
            source: ComponentSource::VapourRice,
        };
        let prev = preview_removal(&entry);
        assert!(prev.blocked);
    }
}
