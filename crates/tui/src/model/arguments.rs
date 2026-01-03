use std::sync::Arc;
use common::queries::QueryResult;



#[derive(Debug, Clone)]
pub struct ArgumentCollection {
	pub extension: Arc<str>,
	pub arguments: Vec<QueryResult>,
}