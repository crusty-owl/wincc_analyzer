#[derive(Debug, Clone)]
pub enum PaneFocus {
	Result,
	Input,
}

impl PaneFocus {
	pub fn is_result(&self) -> bool {
		matches!(self, PaneFocus::Result)
	}

	pub fn is_input(&self) -> bool {
		matches!(self, PaneFocus::Input)
	}
}