pub struct InputFieldState {
	input: String,
	cursor: usize,
}

impl InputFieldState {
	///// Create a new input field state
	pub fn new() -> Self {
		Self {
			input: String::new(),
			cursor: 0,
		}
	}
	/// Handle a backspace key press
	pub fn handle_backspace(&mut self) {
		if self.cursor > 0 {
			self.input.remove(self.cursor - 1);
			self.cursor -= 1;
		}
	}
	/// Handle a delete key press
	pub fn handle_delete(&mut self) {
		if self.cursor < self.input.len() {
			self.input.remove(self.cursor);
		}
	}
	/// Handle a character input
	pub fn handle_char(&mut self, c: char) {
		self.input.insert(self.cursor, c);
		self.cursor += 1;
	}
	/// Handle a cursor forward key press
	pub fn handle_cursor_fw(&mut self) {
		if self.cursor < self.input.len() {
			self.cursor += 1;
		}
	}
	/// Handle a cursor backward key press
	pub fn handle_cursor_bw(&mut self) {
		if self.cursor > 0 {
			self.cursor -= 1;
		}
	}

	/// Get the current input value
	pub fn value(&self) -> String {
		self.input.clone()
	}

	/// Format the input string for displaying in UI with cursor
	pub fn display_input(&self) -> String {
		if self.cursor < self.input.len() {
			format!("{}█{}",
					&self.input[..self.cursor],
					&self.input[self.cursor..])
		} else {
			format!("{}█", self.input)
		}
	}

	pub fn is_empty(&self) -> bool {
		self.input.is_empty()
	}
}