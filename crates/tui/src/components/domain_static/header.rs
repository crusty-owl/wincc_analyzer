use crate::components::component_builder::*;
use ratatui::widgets::Paragraph;

const HEADER_TEXT: &str = "(｡◕‿‿◕｡) WinCC Trend Analyzer (｡◕‿‿◕｡)";

pub struct HeaderProps;

impl Props for HeaderProps {}

impl<'a> From<&ctx<'a>> for HeaderProps {
	fn from(_ctx: &ctx) -> Self {
		Self
	}
}
pub struct Header;

impl Component for Header {
	type Props<'a> = HeaderProps;
	type Msg = ();
	fn new() -> Self {
			Self
		}
}

impl ComponentRender for Header {
	fn render<'a>(&mut self, f: &mut Frame, r: Rect, _props: &Self::Props<'a>) {
		let paragraph = Paragraph::new(HEADER_TEXT)
			.block(Block::default()
				.borders(Borders::ALL)
				.border_style(block_style(false)))
			.style(header_style())
			.alignment(Alignment::Center);

		f.render_widget(paragraph, r)
	}
}
