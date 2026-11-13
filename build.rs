use std::{env, fs, path::PathBuf};
fn main() {
    let base = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let mut source =
        String::from("pub fn voice_bytes(id: &str) -> Option<&'static [u8]> { match id {\n");
    for entry in (0..=240).step_by(20) {
        let name = format!("voice-{entry:03}.ogg");
        let file = base.join("assets/audio").join(&name);
        println!("cargo:rerun-if-changed={}", file.display());
        if file.exists() {
            source.push_str(&format!(
                "\"{entry:03}\" => Some(include_bytes!({:?})),\n",
                file
            ));
        }
    }
    source.push_str("_ => None } }\n");
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("voice_assets.rs"),
        source,
    )
    .unwrap();
}
