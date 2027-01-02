use crate::arch::MachineDossier;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AiMode {
    Local,
    Subscription,
    Hybrid,
    Off,
}

impl AiMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Subscription => "subscription",
            Self::Hybrid => "hybrid",
            Self::Off => "off",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Local => "Local (private, offline)",
            Self::Subscription => "Subscription / API",
            Self::Hybrid => "Hybrid (local + cloud)",
            Self::Off => "Off",
        }
    }

    pub fn from_slug(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "local" => Self::Local,
            "subscription" | "sub" | "cloud" | "api" => Self::Subscription,
            "hybrid" => Self::Hybrid,
            _ => Self::Off,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Local => Self::Subscription,
            Self::Subscription => Self::Hybrid,
            Self::Hybrid => Self::Off,
            Self::Off => Self::Local,
        }
    }
}

pub const LOCAL_RUNTIMES: &[(&str, &str)] = &[
    ("ollama", "http://127.0.0.1:11434"),
    ("llama.cpp", "http://127.0.0.1:8080"),
    ("lmstudio", "http://127.0.0.1:1234"),
];

pub const SUB_PROVIDERS: &[(&str, &str, &str)] = &[
    ("grok", "XAI_API_KEY", "grok-3-mini"),
    ("openai", "OPENAI_API_KEY", "gpt-4.1-mini"),
    ("anthropic", "ANTHROPIC_API_KEY", "claude-sonnet-4-5"),
    ("gemini", "GEMINI_API_KEY", "gemini-2.5-flash"),
    ("openrouter", "OPENROUTER_API_KEY", "openrouter/auto"),
];

/// Non-secret AI configuration (`~/.config/vapour/ai.toml`).
/// API keys are never written to disk in the repo; only env-var names are referenced.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiConfig {
    pub mode: AiMode,
    pub local_runtime: String,
    pub local_endpoint: String,
    pub local_model: String,
    pub sub_provider: String,
    pub sub_model: String,
    pub sub_api_key_env: String,
    pub auto_start_local: bool,
    pub voice_mic_enabled: bool,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            mode: AiMode::Hybrid,
            local_runtime: "ollama".into(),
            local_endpoint: "http://127.0.0.1:11434".into(),
            local_model: "qwen2.5-coder:7b".into(),
            sub_provider: "grok".into(),
            sub_model: "grok-3-mini".into(),
            sub_api_key_env: "XAI_API_KEY".into(),
            auto_start_local: false,
            voice_mic_enabled: false,
        }
    }
}

/// Hardware-aware recommended local model based on available system RAM.
pub fn recommend_local_model(total_mem_mib: u64) -> &'static str {
    if total_mem_mib >= 28_000 {
        "qwen2.5-coder:14b"
    } else if total_mem_mib >= 14_000 {
        "qwen2.5-coder:7b"
    } else if total_mem_mib >= 7_000 {
        "qwen2.5-coder:3b"
    } else {
        "llama3.2:1b"
    }
}

impl AiConfig {
    pub fn load_or_default(config_dir: &Path) -> Self {
        let p = config_dir.join("vapour/ai.toml");
        if let Ok(raw) = fs::read_to_string(p) {
            if let Ok(cfg) = toml::from_str::<Self>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self, config_dir: &Path) -> Result<PathBuf, String> {
        let p = config_dir.join("vapour/ai.toml");
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        let body = toml::to_string_pretty(self).map_err(|e| format!("toml encode failed: {e}"))?;
        fs::write(
            &p,
            format!("# VapourOS AI Assistant Config (no API keys stored here)\n{body}"),
        )
        .map_err(|e| format!("failed to write {}: {e}", p.display()))?;
        Ok(p)
    }

    /// Auto-detects hardware headroom & environment keys to pick sane Local and Subscription defaults.
    pub fn auto_setup(dossier: &MachineDossier, mode: Option<AiMode>) -> Self {
        let detected_provider = SUB_PROVIDERS
            .iter()
            .find(|(_, env_key, _)| {
                std::env::var(env_key)
                    .map(|v| !v.trim().is_empty())
                    .unwrap_or(false)
            })
            .copied()
            .unwrap_or(SUB_PROVIDERS[0]);

        let chosen_mode = mode.unwrap_or_else(|| {
            let has_key = std::env::var(detected_provider.1)
                .map(|v| !v.trim().is_empty())
                .unwrap_or(false);
            if has_key && dossier.total_mem_mib >= 8_000 {
                AiMode::Hybrid
            } else if has_key {
                AiMode::Subscription
            } else {
                AiMode::Local
            }
        });

        Self {
            mode: chosen_mode,
            local_runtime: "ollama".into(),
            local_endpoint: "http://127.0.0.1:11434".into(),
            local_model: recommend_local_model(dossier.total_mem_mib).into(),
            sub_provider: detected_provider.0.into(),
            sub_model: detected_provider.2.into(),
            sub_api_key_env: detected_provider.1.into(),
            auto_start_local: matches!(chosen_mode, AiMode::Local | AiMode::Hybrid),
            voice_mic_enabled: false,
        }
    }

    pub fn cycle_local_runtime(&mut self) {
        let pos = LOCAL_RUNTIMES
            .iter()
            .position(|(r, _)| *r == self.local_runtime)
            .unwrap_or(0);
        let (rt, ep) = LOCAL_RUNTIMES[(pos + 1) % LOCAL_RUNTIMES.len()];
        self.local_runtime = rt.into();
        self.local_endpoint = ep.into();
    }

    pub fn cycle_sub_provider(&mut self) {
        let pos = SUB_PROVIDERS
            .iter()
            .position(|(p, _, _)| *p == self.sub_provider)
            .unwrap_or(0);
        let (prov, env_key, model) = SUB_PROVIDERS[(pos + 1) % SUB_PROVIDERS.len()];
        self.sub_provider = prov.into();
        self.sub_api_key_env = env_key.into();
        self.sub_model = model.into();
    }

    pub fn sub_key_present(&self) -> bool {
        std::env::var(&self.sub_api_key_env)
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false)
    }

    pub fn setup_commands(&self) -> Vec<String> {
        let mut cmds = Vec::new();
        if matches!(self.mode, AiMode::Local | AiMode::Hybrid) {
            if self.local_runtime == "ollama" {
                cmds.push(
                    "sudo pacman -S --needed ollama && sudo systemctl enable --now ollama".into(),
                );
                cmds.push(format!("ollama pull {}", self.local_model));
            } else if self.local_runtime == "llama.cpp" {
                cmds.push("sudo pacman -S --needed llama-cpp".into());
            } else {
                cmds.push("lmstudio server start --port 1234".into());
            }
        }
        if matches!(self.mode, AiMode::Subscription | AiMode::Hybrid) && !self.sub_key_present() {
            cmds.push(format!(
                "export {}=\"<your-key>\"   # add to ~/.config/vapour/env (mode 600)",
                self.sub_api_key_env
            ));
        }
        cmds
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arch::probe_machine;

    #[test]
    fn recommend_scales_with_ram() {
        assert_eq!(recommend_local_model(4_000), "llama3.2:1b");
        assert_eq!(recommend_local_model(8_000), "qwen2.5-coder:3b");
        assert_eq!(recommend_local_model(16_000), "qwen2.5-coder:7b");
        assert_eq!(recommend_local_model(32_000), "qwen2.5-coder:14b");
    }

    #[test]
    fn ai_config_roundtrip_and_auto_setup() {
        let dir = std::env::temp_dir().join(format!("vapour-ai-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let d = probe_machine();
        let mut cfg = AiConfig::auto_setup(&d, Some(AiMode::Hybrid));
        cfg.cycle_sub_provider();
        assert_eq!(cfg.sub_provider, "openai");
        assert!(!cfg.voice_mic_enabled);
        cfg.save(&dir).unwrap();
        let loaded = AiConfig::load_or_default(&dir);
        assert_eq!(loaded, cfg);
        let _ = fs::remove_dir_all(&dir);
    }
}
