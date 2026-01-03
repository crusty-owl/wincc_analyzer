
use std::sync::Arc;

use arrow::array::{ ArrayRef, Float64Array, Float64Builder, Int64Array, Int64Builder };
use arrow::datatypes::{ DataType, Field, Schema };
use arrow::record_batch::RecordBatch;
use tracing::info;
use uuid::Uuid;
use common::events::{ AppEvent };
use common::queries::prelude::*;
use common::types::{ DataPoint, TrendEntry };

use crate::date_index::DateIndex;

use crate::traits::Queryable;

/// DatabaseEngine: the core storage component for trend data.
///
/// It uses Apache Arrow for efficient columnar storage and provides
/// methods for registering trends, inserting data points, and querying.
pub struct DatabaseEngine {
	/// Columnar data storage for each trend
	columns: Vec<TrendColumn>,

	/// Metadata for UI and lookup purposes
	entries: Vec<TrendEntry>,
}

impl Queryable for DatabaseEngine {
	/// Retrieves a trend index by its name.
	fn get_trend(&self, id: Uuid, sender: Uuid, name: &Arc<str>) -> AppEvent {
		for entry in &self.entries {
			if &entry.name == name {
				return QueryResult::Trend(entry.index as u32).into_result(id, sender)
			}
		}
		QueryResult::Error.into_result(id, sender)
	}

}

impl DatabaseEngine {
	/// Creates a new, empty DatabaseEngine.
	pub fn new() -> Self {
		Self {
			columns: Vec::new(),
			entries: Vec::new(),
		}
	}

	/// Registers multiple trends at once.
	pub fn register_trends(&mut self, names: Vec<String>) {
		for name in names {
			self.register_trend(name);
		}
	}

	/// Registers a new trend with the given name.
	fn register_trend(&mut self, name: String) {
		let idx = self.columns.len();
		let name = Arc::from(name);

		self.columns.push(TrendColumn::new());
		self.entries.push(TrendEntry::new(name, idx));
	}

	/// Inserts a batch of data points into the engine.
	pub fn insert_batch(&mut self, data: Vec<DataPoint>) {
		for d in data {
			self.insert(d);
		}
	}

	/// Inserts a single data point into its corresponding column.
	fn insert(&mut self, data: DataPoint) {
		if let Some(column) = self.columns.get_mut(data.trend_idx) {
			column.insert(data.timestamp, data.value);
		}
	}

	/// Finalizes all columns, converting builders to immutable Arrow arrays.
	pub fn finalize(&mut self) {
		info!("Finalizing columns");
		for column in &mut self.columns {
			column.finalize();
		}
	}

	pub fn get_headers(&self) -> Vec<TrendEntry> {
		self.entries.clone()
	}

}


/// TrendColumn: manages columnar storage for a single trend using Arrow arrays.
pub struct TrendColumn {
	/// Builder for timestamps during ingestion. Taken out during finalize().
	timestamp_builder: Option<Int64Builder>,

	/// Builder for values during ingestion. Taken out during finalize().
	value_builder: Option<Float64Builder>,

	/// Finalized Arrow array for timestamps.
	timestamps: Option<Arc<Int64Array>>,
	/// Finalized Arrow array for values.
	values: Option<Arc<Float64Array>>,

	/// Date index for fast date-range lookups within this column.
	date_index: DateIndex,

	/// Current number of data points in this column.
	len: usize,
}

impl TrendColumn {
	/// Creates a new TrendColumn with active builders.
	pub fn new() -> Self {
		Self {
			timestamp_builder: Some(Int64Builder::new()),
			value_builder: Some(Float64Builder::new()),
			timestamps: None,
			values: None,
			date_index: DateIndex::new(),
			len: 0,
		}
	}

	/// Insert data point values into the builders.
	pub fn insert(&mut self, timestamp: i64, value: f64) {
		match (&mut self.timestamp_builder, &mut self.value_builder) {
			(Some(ts_builder), Some(val_builder)) => {
				self.date_index.on_insert(timestamp, self.len);
				ts_builder.append_value(timestamp);
				val_builder.append_value(value);
				self.len += 1;
			}
			_ => {}
		}
	}

	/// Finalize the column - converts builders to immutable Arrow arrays and freezes them.
	pub fn finalize(&mut self) {

		self.date_index.finalize(self.len);

		if let Some(mut ts_builder) = self.timestamp_builder.take() {
			self.timestamps = Some(Arc::new(ts_builder.finish()));
		}
		if let Some(mut val_builder) = self.value_builder.take() {
			self.values = Some(Arc::new(val_builder.finish()));
		}
	}
}

