

use std::collections::BTreeMap;

/// Microseconds per day constant
const MICROS_PER_DAY: i64 = 86_400_000_000;


/// Converts timestamp (micros since epoch) to date (days since epoch)
#[inline]
pub fn timestamp_to_date(timestamp: i64) -> i32 {
	(timestamp / MICROS_PER_DAY) as i32
}

/// Index for fast date-range lookups within a trend's data.
///
/// Since timestamps are monotonically increasing, we track date boundaries
/// as they're encountered during ingestion.
#[derive(Debug, Default)]
pub struct DateIndex {
	/// Ordered map: date (days since epoch) → (start_idx, end_idx)
	/// end_idx is exclusive: [start_idx, end_idx)
	ranges: BTreeMap<i32, (usize, usize)>,

	/// Current date being tracked during ingestion
	current_date: Option<i32>,
	/// Start index of the current date
	current_start: usize,
}

impl DateIndex {
	pub fn new() -> Self {
		Self::default()
	}

	/// Called for each inserted data point during ingestion.
	/// Assumes timestamps arrive in monotonically increasing order.
	pub fn on_insert(&mut self, timestamp: i64, index: usize) {
		let date = timestamp_to_date(timestamp);

		match self.current_date {
			None => {
				self.current_date = Some(date);
				self.current_start = index;
			}
			Some(current) if current != date => {
				self.ranges.insert(current, (self.current_start, index - 1));
				self.current_date = Some(date);
				self.current_start = index;
			}
			Some(_) => {} // do nothing
		}
	}

	/// Finalize the index after all data has been inserted.
	/// Must be called to close out the last date range.
	pub fn finalize(&mut self, total_len: usize) {
		if let Some(date) = self.current_date {
			self.ranges.insert(date, (self.current_start, total_len));
		}
	}

	/// Get the index range for a specific date.
	/// Returns `(start_idx, end_idx)` where end is exclusive.
	pub fn get_range(&self, date: i32) -> Option<(usize, usize)> {
		self.ranges.get(&date).copied()
	}

	/// Returns an iterator over all indexed dates.
	pub fn dates(&self) -> impl Iterator<Item = i32> + '_ {
		self.ranges.keys().copied()
	}

	/// Get the earliest indexed date.
	pub fn min_date(&self) -> Option<i32> {
		self.ranges.keys().next().copied()
	}

	/// Get the latest indexed date.
	pub fn max_date(&self) -> Option<i32> {
		self.ranges.keys().next_back().copied()
	}

	/// Number of distinct dates indexed.
	pub fn date_count(&self) -> usize {
		self.ranges.len()
	}

	/// Check if the index is empty.
	pub fn is_empty(&self) -> bool {
		self.ranges.is_empty() && self.current_date.is_none()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// Helper: create timestamp for a specific date and time
	fn make_timestamp(days: i32, hours: u32, minutes: u32) -> i64 {
		let day_micros = days as i64 * MICROS_PER_DAY;
		let time_micros = (hours as i64 * 3600 + minutes as i64 * 60) * 1_000_000;
		day_micros + time_micros
	}

	#[test]
	fn test_timestamp_to_date() {
		// Day 0 (1970-01-01)
		assert_eq!(timestamp_to_date(0), 0);
		assert_eq!(timestamp_to_date(MICROS_PER_DAY - 1), 0);

		// Day 1
		assert_eq!(timestamp_to_date(MICROS_PER_DAY), 1);

		// A specific date: 2025-09-24 is day 20355
		let day_20355 = 20355i64 * MICROS_PER_DAY;
		assert_eq!(timestamp_to_date(day_20355), 20355);
	}

	#[test]
	fn test_single_date_index() {
		let mut index = DateIndex::new();

		let ts1 = make_timestamp(100, 8, 0);
		let ts2 = make_timestamp(100, 12, 0);
		let ts3 = make_timestamp(100, 18, 0);

		index.on_insert(ts1, 0);
		index.on_insert(ts2, 1);
		index.on_insert(ts3, 2);
		index.finalize(3);

		assert_eq!(index.get_range(100), Some((0, 3)));
		assert_eq!(index.date_count(), 1);
	}

	#[test]
	fn test_multiple_dates() {
		let mut index = DateIndex::new();

		// Day 100: indices 0, 1
		index.on_insert(make_timestamp(100, 8, 0), 0);
		index.on_insert(make_timestamp(100, 12, 0), 1);

		// Day 101: indices 2, 3, 4
		index.on_insert(make_timestamp(101, 9, 0), 2);
		index.on_insert(make_timestamp(101, 14, 0), 3);
		index.on_insert(make_timestamp(101, 20, 0), 4);

		// Day 102: index 5
		index.on_insert(make_timestamp(102, 10, 0), 5);

		index.finalize(6);

		assert_eq!(index.get_range(100), Some((0, 2)));
		assert_eq!(index.get_range(101), Some((2, 5)));
		assert_eq!(index.get_range(102), Some((5, 6)));
		assert_eq!(index.get_range(99), None);

		assert_eq!(index.min_date(), Some(100));
		assert_eq!(index.max_date(), Some(102));
		assert_eq!(index.date_count(), 3);
	}
}
