use std::time::Duration;

use ratatui::style::Color;

// Settings
pub const MODEL: &str = "qwen2.5-coder:1.5b-base";
pub const OLLAMA_URL: &str = "http://localhost:11434";
pub const OLLAMA_ADDR: &str = "127.0.0.1:11434";

// Instruction text
pub const MENU: [&str; 4] = [
    "Install Ollama",
    "Download Qwen Model",
    "Configure Zed",
    "Diagnostic",
];

// Style Colour
pub const TEXT_LIGHT: Color = Color::Rgb(93, 16, 10);
pub const ITEM_COLOUR: Color = Color::Rgb(125, 112, 144);
pub const TEXT_DIM: Color = Color::Rgb(145, 63, 77);
pub const SELECT_COLOUR: Color = Color::Rgb(134, 9, 9);
pub const TITLE_COLOUR: Color = Color::Rgb(61, 0, 0);
pub const BACK_GROUND_COLOUR: Color = Color::Rgb(202, 204, 195);

//Style Art
pub const ART: &str = "\
  ⢰⡏⢹⡆⠀⠀⠀⢰⡏⢹⡆
 ⢸⡇⣸⡷⠟⠛⠻⢾⣇⣸⡇
⢠⡾⠛⠉⠁⠀⠀⠀⠈⠉⠛⢷⡄
⣿⠀⢀⣄⢀⣠⣤⣄⡀⣠⡀⠀⣿
⢻⣄⠘⠋⡞⠉⢤⠉⢳⠙⠃⢠⡿
 ⣼⠃⠀⠳⠤⠬⠤⠞⠀⠀⠘⣷
  ⢿⡄⠀⠀⠀⠀⠀⠀⠀⠀⢀⡿
  ⚫_______#Ollama#_______⚫";

//Duration
pub const TICK: Duration = Duration::from_millis(100);
