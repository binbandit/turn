//! Your app starts here. Edit this file directly.

#[allow(dead_code, unused_imports)]
mod tui;

mod app;

use crate::{app::ScreenManager, tui::run};
use anyhow::Result;

fn main() -> Result<()> {
    run(ScreenManager::new())
}