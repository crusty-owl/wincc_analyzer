

#[derive(Debug, Clone)]
pub enum ResultCell {
	None,
	Text(String),
	Trend(u32),
	Number(f64),
	Date(i32),
	Duration(i32),
	Timestamp(i64),
}
