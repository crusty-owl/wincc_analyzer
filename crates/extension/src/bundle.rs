use crate::error::ExtensionError;
use crate::registry::ExtensionRegistry;
use crate::types::BundledExtension;

pub const DEMO_EXTENSION: BundledExtension = BundledExtension {
	name: "demo",
	wasm: include_bytes!("../bundled/demo.wasm"),
};


pub async fn load_bundled_extensions(registry: &mut ExtensionRegistry) -> Result<(), ExtensionError> {
	registry.register_extension(DEMO_EXTENSION.name, DEMO_EXTENSION.wasm).await
}