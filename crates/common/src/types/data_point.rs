


/// DataPoint: a single data point in the time series data.
///
/// created by the parser and used for moving data in batches to storage
#[derive(Debug, Clone, PartialEq)]
pub struct DataPoint {
	pub trend_idx: usize,
	pub value: f64,
	pub timestamp: i64,
}

impl DataPoint {
	pub fn new() -> Self {
		Self {
			trend_idx: 0,
			value: 0.0,
			timestamp: 0,
		}
	}

	pub fn with_trend_idx(mut self, trend_idx: usize) -> Self {
		self.trend_idx = trend_idx;
		self
	}

	pub fn with_value(mut self, value: f64) -> Self {
		self.value = value;
		self
	}

	pub fn with_timestamp(mut self, timestamp: i64) -> Self {
		self.timestamp = timestamp;
		self
	}
}