use ratatui::crossterm::event::KeyCode;

use crate::jobs::Job;
use crate::{
    action::{
        diagnostics, download_job, install_job, model_installed, ollama_installed,
        zed::configure_zed,
    },
    constant::{MENU, MODEL},
    platform::needs_password,
};

enum Mode {
    Menu,
    Password(String),
}

pub struct App {
    pub selected: usize,
    pub output: Vec<String>,
    mode: Mode,
    job: Option<Job>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            selected: 0,
            output: vec!["Ready.".into()],
            mode: Mode::Menu,
            job: None,
        }
    }
}

impl App {
    /// Returns true when the app should quit.
    pub fn handle_key(&mut self, key: KeyCode) -> bool {
        // While typing the password, every key goes to the prompt.
        match self.mode {
            Mode::Password(_) => {
                self.handle_password_key(key);
                return false;
            }
            Mode::Menu => {}
        }

        match key {
            KeyCode::Char('q') | KeyCode::Esc => return true,
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => self.selected = (self.selected + 1).min(MENU.len() - 1),
            KeyCode::Enter => return self.activate_selected(),
            _ => {}
        }
        false
    }

    fn activate_selected(&mut self) -> bool {
        let is_exit = self.selected == MENU.len() - 1;

        match (&self.job, is_exit) {
            (Some(_), false) => return false,
            _ => {}
        }

        match self.selected {
            0 => self.install(),
            1 => self.download(),
            2 => self.output = configure_zed(),
            3 => self.output = diagnostics(),
            _ => return true,
        }
        false
    }

    // ---------- Install ----------

    fn install(&mut self) {
        match ollama_installed() {
            true => self.output = vec!["✓ Ollama is already installed.".into()],
            false => match needs_password() {
                true => {
                    self.mode = Mode::Password(String::new());
                    self.show_password_prompt();
                }
                false => self.begin(install_job(None)),
            },
        }
    }

    fn handle_password_key(&mut self, key: KeyCode) {
        let password = match &mut self.mode {
            Mode::Password(password) => password,
            Mode::Menu => return,
        };

        match key {
            KeyCode::Char(c) => password.push(c),
            KeyCode::Backspace => {
                password.pop();
            }
            KeyCode::Esc => {
                self.mode = Mode::Menu;
                self.output = vec!["Install cancelled.".into()];
                return;
            }
            KeyCode::Enter => {
                let typed = std::mem::take(password);
                self.mode = Mode::Menu;
                self.begin(install_job(Some(typed)));
                return;
            }
            _ => {}
        }
        self.show_password_prompt();
    }

    fn show_password_prompt(&mut self) {
        let count = match &self.mode {
            Mode::Password(password) => password.chars().count(),
            Mode::Menu => return,
        };
        self.output = vec![
            "Installing Ollama on Linux needs administrator rights.".into(),
            format!("sudo password: {}", "•".repeat(count)),
            "Enter to continue, Esc to cancel".into(),
        ];
    }

    // ---------- Download ----------

    fn download(&mut self) {
        match model_installed() {
            true => self.output = vec![format!("✓ {MODEL} is already downloaded")],
            false => self.begin(download_job()),
        }
    }

    // ---------- Background job ----------

    fn begin(&mut self, job: anyhow::Result<Job>) {
        match job {
            Ok(job) => {
                self.output = job.lines();
                self.job = Some(job);
            }
            Err(e) => self.output = vec![format!("✗ {e:#}")],
        }
    }

    pub fn poll_job(&mut self) {
        let job = match &mut self.job {
            Some(job) => job,
            None => return,
        };

        let finished = job.poll();
        self.output = job.lines();

        match finished {
            true => self.job = None,
            false => {}
        }
    }
}
