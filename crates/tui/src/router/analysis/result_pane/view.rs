use crossterm::event::KeyEvent;
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::router::traits::View;
use crate::model::ctx;
use crate::components::prelude::*;
pub struct ResultPaneView {
	result: Result,

}

impl View for ResultPaneView {
	type Msg = ComponentEvent;

	fn new() -> Self {
		Self {
			result: Result::new(),
		}
	}

	fn handle_key_event(&mut self, key: KeyEvent, ctx: &ctx) -> Option<Self::Msg> {
		self.result.handle_key_event(key, &ResultProps::from(ctx))
	}

	fn render(&mut self, f: &mut Frame, r: Rect, ctx: &ctx) {
		self.result.render(f, r, &ResultProps::from(ctx));
	}
}