use crossterm::event::KeyEvent;
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::components::prelude::*;
use crate::router::traits::View;
use crate::model::ctx;

pub struct LoadingView {
	loading: Loading
}

impl View for LoadingView {
	type Msg = ComponentEvent;

	fn new() -> Self {
		Self {
			loading: Loading::new()
		}
	}

	fn handle_key_event(&mut self, key: KeyEvent, ctx: &ctx) -> Option<Self::Msg> {
		self.loading.handle_key_event(key, &LoadingProps::from(ctx))
	}

	fn render(&mut self, f: &mut Frame, r: Rect, ctx: &ctx) {
		self.loading.render(f, r, &LoadingProps::from(ctx))
	}
}