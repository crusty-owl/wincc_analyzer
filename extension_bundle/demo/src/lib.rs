use extension_api::*;

pub struct Demo;

impl Extension for Demo {
	fn new() -> Self {
		Self
	}

	fn run(&mut self) -> Result<ExtensionResult, RunError> {
		let mut ret = ExtensionResult::new();

		ret.add_row_label(0, "Row 1");
		ret.add_column_label(0, "Col 1");

		let result = get_float_ui(FloatModifier::Setpoint);

		match result {
			Ok(v) => { ret.add_data(0, 0, Cell::Number(v));},
			Err(_) => {}
		}

		let result = get_trend_ui();

		match result {
			Ok(v) => { ret.add_data(1, 0, Cell::Trend(v));},
			Err(_) => {}
		}


		Ok(ret)
	}
}

register_extension!(Demo);