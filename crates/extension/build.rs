use std::process::Command;
use std::env;
use std::path::{Path, PathBuf};
use std::fs;

fn main() {
	// STEP 1: Locate the current crate directory
	//
	// Cargo sets the environment variable `CARGO_MANIFEST_DIR`
	// when running build scripts.
	//
	// This value is an absolute path to the directory that contains
	// this crate's Cargo.toml.
	//
	// Example: /Users/you/project/crates/extension
	let manifest_dir = PathBuf::from(
		env::var("CARGO_MANIFEST_DIR")
			.expect("CARGO_MANIFEST_DIR is always set by Cargo")
	);

	// STEP 2: Navigate to the workspace root
	//
	// Your directory layout:
	// project/
	// ├─ crates/
	// │	├─ extension <-- this build.rs lives here
	// │	└─ ...
	// ├─ extension_bundle
	//
	// From `crates/extension`, going up twice lands us at the workspace root.
	let workspace_root = manifest_dir
		.parent() // crates/
		.and_then(|p| p.parent()) // project root
		.expect("Failed to resolve workspace root");

	// STEP 3: Locate the extension_bundle workspace
	//
	// 	This is the folder where your WASM extensions live
	// 	and where we will run `cargo build`.
	let extension_bundle_dir = workspace_root.join("extension_bundle");

	// STEP 4: Locate the WASM build output directory
	//
	// This path is determined by:
	// - `.cargo/config.toml` inside extension_bundle
	// - target = wasm32-wasip2
	// - target-dir = target/bundled_wasm
	//
	// Cargo expands this into:
	// target/bundled_wasm/wasm32-wasip2/release/
	let wasm_output_dir = extension_bundle_dir
		.join("target/bundled_wasm/wasm32-wasip2/release");

	// STEP 5: Create a stable output directory inside THIS crate
	//
	// This directory will contain copied `.wasm` files that:
	// - are owned by this crate
	// - can safely be referenced by include_bytes!
	// - are stable across Cargo builds
	let bundled_dir = manifest_dir.join("bundled");
	fs::create_dir_all(&bundled_dir)
		.expect("Failed to create bundled wasm output directory");

	// STEP 6: Build the bundled extensions
	//
	// We invoke Cargo manually, but scoped to the extension_bundle directory.
	//
	// Important:
	// - This uses the extension_bundle's Cargo.toml
	// - This respects extension_bundle/.cargo/config.toml
	// - This builds WASM, not native code
	let status = Command::new("cargo")
		.current_dir(&extension_bundle_dir)
		.args(["build", "--release"])
		.status()
		.expect("Failed to invoke cargo build for bundled extensions");

	if !status.success() {
		panic!("Bundled extensions failed to compile");
	}

	// STEP 7: Copy compiled `.wasm` files into our crate
	//
	// Cargo owns its target directory and may change its layout.
	// We therefore copy the artifacts we care about into a directory
	// controlled by THIS crate.
	//
	// Only `.wasm` files are copied.
	for entry in fs::read_dir(&wasm_output_dir)
		.expect("Failed to read wasm build output directory")
	{
		let entry = entry.expect("Invalid directory entry");
		let path = entry.path();

		if path.extension().and_then(|ext| ext.to_str()) == Some("wasm") {
			let destination = bundled_dir.join(
				path.file_name().expect("WASM file has no filename")
			);

			fs::copy(&path, &destination)
				.expect("Failed to copy wasm file");
		}
	}

	 // STEP 8: Tell Cargo when to re-run this build script
	 //
	 // This line informs Cargo:
	 // "If anything inside extension_bundle changes, re-run build.rs"
	 //
	 // Without this, Cargo might skip rebuilding extensions even if
	 // their source code changed.
	println!(
		"cargo:rerun-if-changed={}",
		extension_bundle_dir.display()
	);
}