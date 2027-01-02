mod ui;

use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::Terminal;
use std::fs;
use std::io::{self, stdout};
use std::path::{Path, PathBuf};
use std::time::Duration;
use vapour_core::ai::{AiConfig, AiMode};
use vapour_core::arch::{probe_machine, MachineDossier};
use vapour_core::theme::{read_active_theme, user_config_dir, ThemePalette};

#[derive(Parser, Debug)]
#[command(
    name = "vapour-welcome",
    version,
    about = "First-setup welcome screen and quick tour for VapourOS"
)]
struct Cli {
    /// Open even if welcome has already been completed
    #[arg(long)]
    force: bool,

    /// Start directly on step 1 of the tour
    #[arg(long)]
    tour: bool,

    /// Clear the completion marker and exit
    #[arg(long)]
    reset: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Welcome,
    Permissions,
    AiSetup,
    Ready,
}

impl Step {
    pub const TOTAL: usize = 4;

    pub fn index(self) -> usize {
        match self {
            Self::Welcome => 0,
            Self::Permissions => 1,
            Self::AiSetup => 2,
            Self::Ready => 3,
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            Self::Welcome => Some(Self::Permissions),
            Self::Permissions => Some(Self::AiSetup),
            Self::AiSetup => Some(Self::Ready),
            Self::Ready => None,
        }
    }

    pub fn prev(self) -> Option<Self> {
        match self {
            Self::Welcome => None,
            Self::Permissions => Some(Self::Welcome),
            Self::AiSetup => Some(Self::Permissions),
            Self::Ready => Some(Self::AiSetup),
        }
    }
}

pub fn welcome_done_path(cfg_dir: &Path) -> PathBuf {
    cfg_dir.join("vapour/welcome_done")
}

pub fn is_welcome_done(cfg_dir: &Path) -> bool {
    welcome_done_path(cfg_dir).exists()
}

pub fn mark_welcome_done(cfg_dir: &Path) -> io::Result<PathBuf> {
    let path = welcome_done_path(cfg_dir);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, "done\n")?;
    Ok(path)
}

pub fn reset_welcome_done(cfg_dir: &Path) -> io::Result<()> {
    let path = welcome_done_path(cfg_dir);
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

pub struct WelcomeApp {
    pub step: Step,
    pub theme: ThemePalette,
    pub ai: AiConfig,
    pub dossier: MachineDossier,
    pub config_dir: PathBuf,
    pub status: Option<String>,
    pub should_quit: bool,
}

impl WelcomeApp {
    pub fn new(config_dir: PathBuf, start_tour: bool) -> Self {
        let theme = *read_active_theme(&config_dir);
        let ai = AiConfig::load_or_default(&config_dir);
        let dossier = probe_machine();
        Self {
            step: if start_tour {
                Step::Permissions
            } else {
                Step::Welcome
            },
            theme,
            ai,
            dossier,
            config_dir,
            status: None,
            should_quit: false,
        }
    }

    pub fn ai_mode_short(mode: AiMode) -> &'static str {
        match mode {
            AiMode::Off => "Off",
            AiMode::Local => "Local",
            AiMode::Subscription => "Cloud",
            AiMode::Hybrid => "Hybrid",
        }
    }

    fn save_ai(&mut self, note: impl Into<String>) {
        match self.ai.save(&self.config_dir) {
            Ok(_) => self.status = Some(note.into()),
            Err(e) => self.status = Some(format!("Could not save: {e}")),
        }
    }

    pub fn finish(&mut self) {
        let _ = mark_welcome_done(&self.config_dir);
        self.should_quit = true;
    }

    pub fn handle_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.finish();
            }
            KeyCode::Enter => match self.step.next() {
                Some(next) => {
                    self.step = next;
                    self.status = None;
                }
                None => self.finish(),
            },
            KeyCode::Right | KeyCode::Char('l') => {
                if let Some(next) = self.step.next() {
                    self.step = next;
                    self.status = None;
                }
            }
            KeyCode::Left | KeyCode::Backspace | KeyCode::Char('h') => {
                if let Some(prev) = self.step.prev() {
                    self.step = prev;
                    self.status = None;
                }
            }
            KeyCode::Char('m') if self.step == Step::AiSetup => {
                self.ai.mode = self.ai.mode.cycle();
                let label = Self::ai_mode_short(self.ai.mode);
                self.save_ai(format!("Mode set to {label} — saved."));
            }
            KeyCode::Char('o') if self.step == Step::AiSetup => {
                self.ai.odysseus_enabled = !self.ai.odysseus_enabled;
                let state = if self.ai.odysseus_enabled {
                    "enabled"
                } else {
                    "off"
                };
                self.save_ai(format!("Odysseus {state} — saved."));
            }
            KeyCode::Char('j') if self.step == Step::AiSetup => {
                self.ai.ajax_enabled = !self.ai.ajax_enabled;
                let note = if self.ai.ajax_enabled {
                    "Ajax enabled — Dionysus theme unlocked."
                } else {
                    "Ajax turned off — saved."
                };
                self.save_ai(note);
            }
            KeyCode::Char('a') if self.step == Step::AiSetup => {
                self.ai = AiConfig::auto_setup(&self.dossier, None);
                let gb = (self.dossier.total_mem_mib / 1024).max(1);
                let label = Self::ai_mode_short(self.ai.mode);
                let model = self.ai.local_model.clone();
                self.save_ai(format!(
                    "Auto-configured for {gb} GB RAM ({label}, {model})."
                ));
            }
            _ => {}
        }
    }
}

fn run_tui(app: &mut WelcomeApp) -> io::Result<()> {
    enable_raw_mode()?;
    let mut out = stdout();
    out.execute(EnterAlternateScreen)?;
    let backend = ratatui::backend::CrosstermBackend::new(out);
    let mut terminal = Terminal::new(backend)?;

    let res = (|| -> io::Result<()> {
        loop {
            terminal.draw(|f| ui::render(f, app))?;
            if app.should_quit {
                break;
            }
            if event::poll(Duration::from_millis(120))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        app.handle_key(key.code);
                    }
                }
            }
        }
        Ok(())
    })();

    disable_raw_mode()?;
    terminal.backend_mut().execute(LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    res
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();
    let cfg_dir = user_config_dir();

    if cli.reset {
        reset_welcome_done(&cfg_dir)?;
        return Ok(());
    }

    if !cli.force && is_welcome_done(&cfg_dir) {
        return Ok(());
    }

    let mut app = WelcomeApp::new(cfg_dir, cli.tour);
    run_tui(&mut app)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_cfg_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vapour-welcome-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn marker_read_write_and_reset() {
        let dir = temp_cfg_dir("marker");
        assert!(!is_welcome_done(&dir));
        assert_eq!(welcome_done_path(&dir), dir.join("vapour/welcome_done"));

        let written = mark_welcome_done(&dir).unwrap();
        assert!(written.exists());
        assert!(is_welcome_done(&dir));

        reset_welcome_done(&dir).unwrap();
        assert!(!is_welcome_done(&dir));
        // Resetting when already absent is a clean no-op.
        reset_welcome_done(&dir).unwrap();

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn step_navigation_and_skip_on_esc() {
        let dir = temp_cfg_dir("nav");
        let mut app = WelcomeApp::new(dir.clone(), false);
        assert_eq!(app.step, Step::Welcome);
        assert!(!app.should_quit);

        app.handle_key(KeyCode::Enter);
        assert_eq!(app.step, Step::Permissions);
        app.handle_key(KeyCode::Enter);
        assert_eq!(app.step, Step::AiSetup);
        app.handle_key(KeyCode::Left);
        assert_eq!(app.step, Step::Permissions);
        app.handle_key(KeyCode::Enter);
        app.handle_key(KeyCode::Enter);
        assert_eq!(app.step, Step::Ready);
        assert!(!is_welcome_done(&dir));

        app.handle_key(KeyCode::Enter);
        assert!(app.should_quit);
        assert!(is_welcome_done(&dir));

        // Reset and verify Esc skips immediately and marks done.
        reset_welcome_done(&dir).unwrap();
        let mut tour_app = WelcomeApp::new(dir.clone(), true);
        assert_eq!(tour_app.step, Step::Permissions);
        tour_app.handle_key(KeyCode::Esc);
        assert!(tour_app.should_quit);
        assert!(is_welcome_done(&dir));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ai_toggles_persist_to_disk() {
        let dir = temp_cfg_dir("ai");
        let mut app = WelcomeApp::new(dir.clone(), true);
        app.handle_key(KeyCode::Enter);
        assert_eq!(app.step, Step::AiSetup);

        let initial_mode = app.ai.mode;
        app.handle_key(KeyCode::Char('m'));
        assert_eq!(app.ai.mode, initial_mode.cycle());
        app.handle_key(KeyCode::Char('o'));
        assert!(app.ai.odysseus_enabled);
        app.handle_key(KeyCode::Char('j'));
        assert!(app.ai.ajax_enabled);

        let reloaded = AiConfig::load_or_default(&dir);
        assert_eq!(reloaded.mode, initial_mode.cycle());
        assert!(reloaded.odysseus_enabled);
        assert!(reloaded.ajax_enabled);

        app.handle_key(KeyCode::Char('a'));
        let after_auto = AiConfig::load_or_default(&dir);
        assert_eq!(after_auto, app.ai);
        assert!(app.status.as_deref().unwrap_or("").contains("RAM"));

        let _ = fs::remove_dir_all(&dir);
    }
}
