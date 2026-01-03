use common::message::UiMessage;
use common::types::{Matrix, ResultCell};

#[derive(Debug, Clone)]
pub enum ResultState {
	Empty,
	Loading,
	Ready(ResultData),
	Error(UiMessage),
}

#[derive(Debug, Clone)]
pub struct ResultData {
	pub column_labels: Vec<String>,
	pub row_labels: Vec<String>,
	pub data: Matrix<ResultCell>,
}

impl ResultData {
	pub fn new(column_labels: &Vec<String>, row_labels: &Vec<String>, data: &Matrix<ResultCell>) -> Self {
		Self {
			column_labels: column_labels.clone(),
			row_labels: row_labels.clone(),
			data: data.clone(),
		}
	}
}