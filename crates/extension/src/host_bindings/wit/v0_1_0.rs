
use std::sync::Arc;
use tracing::info;
use wasmtime::component::Linker;

use common::queries::prelude::*;


use super::ExtensionState;



wasmtime::component::bindgen!({
	path: "../extension_api/wit/v0.1.0",
	world: "extension",
	imports: { default: async },
	exports: { default: async },

});


pub use self::wincc_analyzer::extension::*;



impl queries::Host for ExtensionState {
	async fn get_trend_db(&mut self, name: String) -> Result<u32, queries::QueryError> {
		// Create a request
		let request = DatabaseQuery::GetTrend{name: Arc::from(name)};

		info!("Sending trend query to database");
		let request_id = self.send_request(request)?;

		// Wait for the response
		match self.response.recv().await {
			Some(QueryResult::Trend(trend)) => Ok(trend),
			_ => Err(queries::QueryError::DataNotFound)
		}
	}
	
	async fn get_trend_ui(&mut self) -> Result<u32, queries::QueryError> {
		let request = UiQuery::GetTrend;

		info!("Sending date query to UI");
		let _ = self.send_request(request)?;

		match self.response.recv().await {
			Some(QueryResult::Trend(res)) => Ok(res),
			_ => Err(queries::QueryError::DataNotFound)
		}
	}

	async fn get_date_ui(&mut self) -> Result<i32, queries::QueryError> {
		let request = UiQuery::GetDate;


		let _ = self.send_request(request)?;

		match self.response.recv().await {
			Some(QueryResult::Date(res)) => Ok(res),
			_ => Err(queries::QueryError::DataNotFound)
		}
	}

	async fn get_float_ui(&mut self, modifier: queries::FloatModifier) -> Result<f64, queries::QueryError> {
		let request = UiQuery::GetFloat(modifier.into_modifier());

		let _ = self.send_request(request)?;

		match self.response.recv().await {
			Some(QueryResult::Float(res)) => Ok(res),
			_ => Err(queries::QueryError::DataNotFound)
		}
	}

	async fn get_time_ui(&mut self, modifier: queries::TimeModifier) -> Result<i64, queries::QueryError> {
		let request = UiQuery::GetTime(modifier.into_modifier());

		let _ = self.send_request(request)?;

		match self.response.recv().await {
			Some(QueryResult::Time(res)) => Ok(res),
			_ => Err(queries::QueryError::DataNotFound)
		}
	}

}

impl types::Host for ExtensionState {

}


