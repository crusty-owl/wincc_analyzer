use crate::components::component_builder::*;

use ratatui::prelude::{Line, Span};
use ratatui::widgets::Paragraph;
use common::message::UiMessage;
pub struct FileInputProps<'a> {
	msg: Option<&'a UiMessage>,
}

impl<'a> Props for FileInputProps<'a> {}

impl<'a> From<&ctx<'a>> for FileInputProps<'a> {
	fn from(ctx: &ctx<'a>) -> Self {
		Self {
			msg: ctx.state.ui_message.as_ref(),
		}
	}
}

pub struct FileInput {
	state: InputFieldState,
}

impl FileInput {
	fn handle_enter(&mut self) -> Option<ComponentEvent> {
		match self.state.is_empty() {
			false => Some(ComponentEvent::SelectedFilePath(self.state.value())),
			true => None,
		}
	}
}
impl Component for FileInput {
	type Props<'a> = FileInputProps<'a>;
	type Msg = ComponentEvent;

	fn new() -> Self {
		Self {
			state: InputFieldState::new(),
		}
	}
}

impl ComponentInput for FileInput {
	fn handle_key_event<'a>(&mut self, key: KeyEvent, _props: &Self::Props<'a>) -> Option<Self::Msg> {
		match key.code {
			KeyCode::Left => { self.state.handle_cursor_bw(); None }
			KeyCode::Right => { self.state.handle_cursor_fw(); None }
			KeyCode::Delete => { self.state.handle_delete(); None }
			KeyCode::Backspace => { self.state.handle_backspace(); None }
			KeyCode::Char(c) => { self.state.handle_char(c); None }
			KeyCode::Enter => self.handle_enter(),
			_ => None
		}
	}
}

impl ComponentRender for FileInput {

	fn render<'a>(&mut self, f: &mut Frame, r: Rect, props: &Self::Props<'a>) {

		// Construct formated input string
		let input = self.state.display_input();

		// Construct the lines to be displayed
		let mut lines: Vec<Line<'_>> = vec![
			Line::from(""),
			Line::from(vec![
				Span::styled("Enter the path to your WinCC export file:", Style::default().fg(TEXT_FG))
			]),
			Line::from(""),
			Line::from( vec![
				Span::styled("  > ", Style::default().fg(TEXT_FG_HIGHLIGHT)),
				Span::styled(input, Style::default().fg(TEXT_FG).bg(BLOCK_BG_FOCUS))
			]),
			Line::from(""),
			Line::from(vec![
				Span::styled(" Press ", Style::default().fg(TEXT_FG_GRAYED)),
				Span::styled("Enter", text_highlighted()),
				Span::styled(" to load file", Style::default().fg(TEXT_FG_GRAYED)),
			]),
			Line::from(""),
		];

		// Check for an error message
		if let Some(msg) = props.msg {
			lines.push(Line::from(vec![Span::styled(msg.as_str(), text_error())]));
		}

		// Build out a paragraph widget
		let widget = Paragraph::new(lines)
			.block(styled_block(false))
			.alignment(Alignment::Left);

		// Render the widget
		f.render_widget(widget, r);
	}
}

