

#[derive(Debug, Clone, PartialEq)]
pub enum QueryModifier {
	Setpoint,
	Threshold,
	Tolerance,
	PositiveTolerance,
	NegativeTolerance,
	StartTime,
	StopTime,
}

impl QueryModifier {
	pub fn as_str(&self) -> &str {
		match self {
			QueryModifier::Setpoint => "Setpoint",
			QueryModifier::Threshold => "Threshold",
			QueryModifier::Tolerance => "Tolerance",
			QueryModifier::PositiveTolerance => "Positive tolerance",
			QueryModifier::NegativeTolerance => "Negative tolerance",
			QueryModifier::StartTime => "Start time",
			QueryModifier::StopTime => "Stop time",
		}
	}
	
	pub fn as_header(&self) -> &str {
		match self {
			QueryModifier::Setpoint => " Input Setpoint ",
			QueryModifier::Threshold => " Input Threshold ",
			QueryModifier::Tolerance => " Input Tolerance ",
			QueryModifier::PositiveTolerance => " Input Positive tolerance ",
			QueryModifier::NegativeTolerance => " Input Negative tolerance ",
			QueryModifier::StartTime => " Input Start Time ",
			QueryModifier::StopTime => " Input Stop Time ",
		}
	}
}