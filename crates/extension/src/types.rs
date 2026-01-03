use std::sync::Arc;

pub struct BundledExtension {
	pub name: &'static str,
	pub wasm: &'static [u8],
}