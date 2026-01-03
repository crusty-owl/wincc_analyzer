use ratatui::style::palette::tailwind::{AMBER, BLUE, CYAN, INDIGO, RED, TEAL, VIOLET, YELLOW, ZINC};
use ratatui::prelude::{ Color, Modifier, Style };
use ratatui::widgets::{Block, Borders};

pub const BLOCK_FG: Color = VIOLET.c700;
pub const BLOCK_FG_FOCUS: Color = BLUE.c800;
pub const BLOCK_BG: Color = ZINC.c900;
pub const BLOCK_BG_FOCUS: Color = ZINC.c700;
pub const INPUT_FG: Color = AMBER.c400;
pub const TEXT_FG: Color = ZINC.c200;
pub const TEXT_FG_ERROR: Color = RED.c500;
pub const TEXT_FG_HIGHLIGHT: Color = YELLOW.c500;
pub const TEXT_FG_GRAYED: Color = ZINC.c400;

pub fn styled_block<'a>(focus: bool) -> Block<'a> {
	Block::default()
		. borders(Borders::ALL)
		.border_style(block_style(focus))
		.style(Style::default().bg(BLOCK_BG))

}

pub fn block_style(focus: bool) -> Style {
	if !focus {
		Style::default().fg(BLOCK_FG)
	} else {
		Style::default().fg(BLOCK_FG_FOCUS)
	}
}

pub fn header_style() -> Style {
	Style::default().fg(BLOCK_FG)
}

pub fn text_highlighted() -> Style {
	Style::default().fg(TEXT_FG_HIGHLIGHT).add_modifier(Modifier::BOLD)
}

pub fn text_error() -> Style {
	Style::default().fg(TEXT_FG_ERROR).add_modifier(Modifier::BOLD)
}