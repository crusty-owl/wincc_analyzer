use ratatui::prelude::{ Line, Span };
use ratatui::widgets::Paragraph;
use common::message::UiMessage;

use crate::components::component_builder::*;
use crate::router::PaneFocus;
use crate::model::UiRequest;

pub struct ArgumentInputProps<'a> {
	pub request: &'a UiRequest,
	pub msg: &'a Option<UiMessage>,
	pub focus: &'a PaneFocus,
}

impl<'a> Props for ArgumentInputProps<'a> {}

impl<'a> From<&ctx<'a>> for ArgumentInputProps<'a> {
	fn from(ctx: &ctx<'a>) -> Self {
		Self {
			request: &ctx.request,
			msg: &ctx.state.ui_message,
			focus: &ctx.state.pane_focus,
		}
	}
}

pub struct ArgumentInput {
	state: InputFieldState,
}

impl ArgumentInput {
	fn handle_enter<'a>(&mut self, props: &<Self as Component>::Props<'a>) -> Option<ComponentEvent> {
		if !self.state.is_empty() {
			match props.request.get_request_with_query() {
				Some((id, sender, query)) => {
					let raw = self.state.value();
					Some(ComponentEvent::ArgumentSelected { id, sender, query, raw })
				}
				None => Some(ComponentEvent::ArgumentError("Missing argument".to_string()))
			}
		} else {
			Some(ComponentEvent::ArgumentError("Argument missing".to_string()))
		}
	}
}


impl Component for ArgumentInput {
	type Props<'a> = ArgumentInputProps<'a>;
	type Msg = ComponentEvent;
	fn new() -> Self {
		Self { state: InputFieldState::new() }
	}
}

impl ComponentInput for ArgumentInput {
	fn handle_key_event<'a>(&mut self, key: KeyEvent, props: &Self::Props<'a>) -> Option<Self::Msg> {
		match key.code {
			KeyCode::Left => { self.state.handle_cursor_bw(); None }
			KeyCode::Right => { self.state.handle_cursor_fw(); None }
			KeyCode::Delete => { self.state.handle_delete(); None }
			KeyCode::Backspace => { self.state.handle_backspace(); None }
			KeyCode::Char(c) => { self.state.handle_char(c); None }
			KeyCode::Tab => Some(ComponentEvent::SwitchFocus),
			KeyCode::Enter => self.handle_enter(props),
			_ => None
		}
	}
}

impl ComponentRender for ArgumentInput {
	fn render<'a>(&mut self, f: &mut Frame, r: Rect, props: &Self::Props<'a>) {
		let title = match &props.request.modifier {
			Some(modifier) => modifier.as_header(),
			None => "Add a god damn argument",
		};

		let block = styled_block(props.focus.is_input())
			.title(title);

		// Construct formated input string
		let input = self.state.display_input();

		// Construct the lines to be displayed
		let mut lines: Vec<Line<'_>> = vec![
			Line::from(""),
			Line::from( vec![
				Span::styled("  > ", Style::default().fg(TEXT_FG_HIGHLIGHT)),
				Span::styled(input, Style::default().fg(TEXT_FG).bg(BLOCK_BG_FOCUS))
			]),
			Line::from(""),
		];

		// Check for an error message
		if let Some(msg) = props.msg {
			lines.push(Line::from(vec![Span::styled(msg.as_str(), text_error())]));
		}

		let widget = Paragraph::new(lines)
			.block(block)
			.alignment(Alignment::Left);

		f.render_widget(widget, r);
	}
}