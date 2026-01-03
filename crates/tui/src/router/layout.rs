use ratatui::layout::{Layout, Constraint, Direction, Rect};

#[derive(Debug, Clone, Copy)]
pub struct AppLayout{
	pub header: Rect,
	pub body: Rect,
}

pub fn app_layout(r: Rect) -> AppLayout {
	let chunks = Layout::default()
		.direction(Direction::Vertical)
		.constraints([
			Constraint::Length(3),
			Constraint::Min(0)
		])
		.split(r);

	AppLayout {
		header: chunks[0],
		body: chunks[1]
	}
}

pub struct AnalysisLayout {
	pub result: Rect,
	pub input: Rect,
}

pub fn analysis_layout(r: Rect) -> AnalysisLayout {
	let chunks = Layout::default()
		.direction(Direction::Horizontal)
		.constraints([
			Constraint::Percentage(70),
			Constraint::Percentage(30)
		])
		.split(r);

	AnalysisLayout {
		result: chunks[0],
		input: chunks[1]
	}
}