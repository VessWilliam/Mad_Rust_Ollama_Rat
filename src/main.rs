mod action;
mod app;
mod constant;
mod jobs;
mod platform;
mod run;
mod ui;

use anyhow::Result;

fn main() -> Result<()> {
    ratatui::run(run::run)
}
