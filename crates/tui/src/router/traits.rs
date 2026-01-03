use crossterm::event::KeyEvent;
use ratatui::prelude::{Frame, Rect};

use crate::model::ctx;

pub trait View {
	type Msg;
	fn new() -> Self;
	fn handle_key_event(&mut self, key: KeyEvent, ctx: &ctx) -> Option<Self::Msg>;
	fn render(&mut self, f: &mut Frame, r: Rect, ctx: &ctx);
}