use crossterm::event::KeyEvent;
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::components::prelude::*;
use crate::router::traits::View;
use crate::model::ctx;


pub struct FileSelectView {
	file_input: FileInput,
}

impl View for FileSelectView {
	type Msg = ComponentEvent;
	fn new() -> Self {
		Self {
			file_input: FileInput::new(),
		}
	}
	fn handle_key_event(&mut self, key: KeyEvent, ctx: &ctx) -> Option<Self::Msg> {
		self.file_input.handle_key_event(key, &FileInputProps::from(ctx))
	}

	fn render(&mut self, f: &mut Frame, r: Rect, ctx: &ctx) {
		self.file_input.render(f, r, &FileInputProps::from(ctx))
	}
}