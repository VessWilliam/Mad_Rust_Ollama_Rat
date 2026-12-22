use ratatui::crossterm::event::KeyCode;

use crate::jobs::Job;
use crate::{
    action::{
        diagnostics, download_job, install_job, model_installed, ollama_installed,
        zed::configure_zed,
    },
    constant::{MENU, MODEL},
};

pub struct App {
    pub selected: usize,
    pub output: Vec<String>,
    job: Option<Job>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            selected: 0,
            output: vec!["Ready.".into()],
            job: None,
        }
    }
}

impl App {
    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    pub fn handle_key(&mut self, key: KeyCode) -> bool {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => true,
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                false
            }
            KeyCode::Down => {
                self.selected = (self.selected + 1).min(MENU.len() - 1);
                false
            }
            KeyCode::Enter => self.activate_selected(),
            _ => false,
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

    // ---------- Dispatch ----------

    fn activate_selected(&mut self) -> bool {
        let is_exit = self.selected == MENU.len() - 1;
        match (self.is_busy(), is_exit) {
            (true, false) => return false,
            _ => {}
        }

        match self.selected {
            0 => self.start_install(),
            1 => self.start_download(),
            2 => self.output = configure_zed(),
            3 => self.output = diagnostics(),
            _ => return true,
        }
        false
    }

    // ---------- Actions ----------

    fn start_install(&mut self) {
        match ollama_installed() {
            true => self.output = vec!["✓ Ollama is already installed.".into()],
            false => self.begin_job(install_job(None)),
        }
    }

    fn start_download(&mut self) {
        match model_installed() {
            true => self.output = vec![format!("✓ {MODEL} is already downloaded")],
            false => self.begin_job(download_job()),
        }
    }

    // ---------- Job runner ----------

    fn begin_job(&mut self, job: anyhow::Result<Job>) {
        match job {
            Ok(job) => {
                self.output = job.lines();
                self.job = Some(job);
            }
            Err(e) => self.output = vec![format!("✗ {e:#}")],
        }
    }
}
