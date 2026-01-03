
use crate::{extension, Cell};

wit_bindgen::generate!({
       skip: ["init-extension"],  // <- Key: skip auto-generation
       path: "./wit/v0.1.0/",
       world: "extension",
   });

export!(Component);  // <- Export the Component struct

struct Component;

impl Guest for Component {
	fn run() -> Result<ExtensionResult, RunError>{
		extension().run()  // <- Delegate to stored instance
	}
}

impl ExtensionResult {
	pub fn new() -> Self {
		Self {
			column_labels: Vec::new(),
			row_labels: Vec::new(),
			data: vec![Vec::new()],
		}
	}

	pub fn add_row_label(&mut self, index: usize, label: &str){
		// Calculate required size
		let required_size = index + 1;

		// Resize to accommodate the index, filling with empty strings
		if self.row_labels.len() < required_size {
			self.row_labels.resize(required_size, String::new());
		}

		// Set the label at the specified index
		self.row_labels[index] = label.to_string();
	}

	pub fn add_column_label(&mut self, index: usize, label: &str){
		// Calculate required size
		let required_size = index + 1;

		// Resize to accommodate the index, filling with empty strings
		if self.column_labels.len() < required_size {
			self.column_labels.resize(required_size, String::new());
		}

		// Set the label at the specified index
		self.column_labels[index] = label.to_string();
	}

	pub fn add_data(&mut self, row: usize, col: usize, data: Cell) {
		// calculate required rows and columns
		let required_rows = row + 1;
		let required_cols = col + 1;

		// get the current size of matrix
		let current_rows = self.data.len();
		let current_cols = self.data.get(0).map_or(0, |row| row.len());

		// Calculate new size of matrix
		let final_rows = required_rows.max(current_rows);
		let final_cols = required_cols.max(current_cols);

		// Expand columns if needed
		for existing_rows in self.data.iter_mut() {
			existing_rows.resize(final_cols, Cell::None);
		}

		// Expand rows it needed
		if current_rows < final_rows {
			for _ in current_rows..final_rows {
				self.data.push(vec![Cell::None; final_cols]);
			}
		}

		// Set the value at the given position
		self.data[row][col] = data;
	}
}