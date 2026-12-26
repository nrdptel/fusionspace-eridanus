//! Writes the JavaScript and the types beside the app's WebAssembly engine:
//! `cargo run -p fusionspace-app-bindgen -- MODULE.wasm FOLDER`. It is `wasm-bindgen --target web`
//! from its own library, at the version this workspace's lock file gives the engine, so the two
//! always fit and nothing is installed.

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let (Some(module), Some(folder), None) = (args.next(), args.next(), args.next()) else {
        return Err("usage: fusionspace-app-bindgen MODULE.wasm FOLDER".into());
    };
    wasm_bindgen_cli_support::Bindgen::new()
        .input_path(module)
        .web(true)?
        .typescript(true)
        .remove_name_section(true)
        .remove_producers_section(true)
        .generate(folder)?;
    Ok(())
}
