use crate::types::TrendEntry;

#[derive(Debug, Clone)]
pub enum DatabaseEvent {
	TrendHeadersStored(Vec<TrendEntry>)
}