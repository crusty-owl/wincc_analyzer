use std::ops::Index;

use thiserror::Error;

/// Errors that can occur during matrix construction.
#[derive(Debug, Error)]
pub enum MatrixError {
	/// Returned when input rows do not all have the same length.
	#[error("matrix rows have inconsistent lengths")]
	NonRectangular,
}

/// A dense, row-major 2D matrix.
///
/// Internally, data is stored contiguously in a single `Vec<T>`
/// in **row-major order**:
///
/// ```text
/// row 0: [0, 1, 2]
/// row 1: [3, 4, 5]
/// row 2: [6, 7, 8]
/// ```
///
/// This representation is cache-friendly, Wasm-friendly,
/// and avoids the borrow complexity of `Vec<Vec<T>>`.
#[derive(Debug, Clone)]
pub struct Matrix<T> {
	/// Number of rows in the matrix
	rows: usize,
	/// Number of columns in the matrix
	cols: usize,
	/// Contiguous storage of matrix elements (row-major order)
	data: Vec<T>,
}

impl<T> Matrix<T> {
	/// Returns the number of rows in the matrix.
	pub fn rows(&self) -> usize {
		self.rows
	}

	/// Returns the number of columns in the matrix.
	pub fn cols(&self) -> usize {
		self.cols
	}

	/// Returns a reference to an element if the indices are in bounds.
	///
	/// # Examples
	/// ```
	/// let value = matrix.get(1, 2);
	/// ```
	pub fn get(&self, row: usize, col: usize) -> Option<&T> {
		if row < self.rows && col < self.cols {
			Some(&self.data[row * self.cols + col])
		} else {
			None
		}
	}

	/// Returns an iterator over a single row.
	///
	/// This allows ergonomic row-wise iteration without
	/// exposing internal indexing logic.
	pub fn row(&self, row: usize) -> impl Iterator<Item = &T> {
		let start = row * self.cols;
		let end = start + self.cols;
		self.data[start..end].iter()
	}

	/// Returns an iterator over all rows.
	///
	/// Each yielded item is itself an iterator over the elements of that row.
	///
	/// This is particularly useful for UI rendering (e.g. ratatui tables).
	pub fn rows_iter(&self) -> impl Iterator<Item = impl Iterator<Item = &T>> {
		(0..self.rows).map(move |r| self.row(r))
	}

	/// Constructs a `Matrix` from a vector of rows.
	///
	/// The input must be *rectangular*, meaning all rows
	/// must have the same number of columns.
	///
	/// Internally, the data is flattened into a single `Vec<T>`
	/// in row-major order.
	///
	/// # Errors
	/// Returns [`MatrixError::NonRectangular`] if any row has a different length.
	pub fn from_rows(rows: Vec<Vec<T>>) -> Result<Self, MatrixError> {
		// Number of rows in the matrix (outer vector length)
		let row_count = rows.len();

		// Determine the number of columns by inspecting the first row.
		// If `rows` is empty, default to 0 columns.
		let col_count = rows.first().map_or(0, |r| r.len());

		// Validate that all rows have the same length.
		// This ensures the matrix is rectangular and indexable.
		if rows.iter().any(|r| r.len() != col_count) {
			return Err(MatrixError::NonRectangular);
		}

		// Consume the 2D Vec<Vec<T>> and flatten it into a single Vec<T>
		// in row-major order:
		//   row 0 elements, then row 1 elements, etc.
		let data = rows.into_iter().flatten().collect();

		// Construct the matrix with explicit dimensions
		Ok(Self {
			rows: row_count,
			cols: col_count,
			data,
		})
	}
}

impl<T: Clone> Matrix<T> {
	/// Creates a new matrix with the given dimensions,
	/// initializing all elements with `default`.
	///
	/// # Example
	/// ```
	/// let matrix = Matrix::new(3, 4, 0);
	/// ```
	pub fn new(rows: usize, columns: usize, default: T) -> Self {
		Self {
			rows,
			cols: columns,
			data: vec![default; rows * columns],
		}
	}
}

impl<T> Index<(usize, usize)> for Matrix<T> {
	type Output = T;

	/// Allows indexing using `(row, column)` syntax.
	///
	/// # Panics
	/// Panics if indices are out of bounds.
	fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
		&self.data[row * self.cols + col]
	}
}


