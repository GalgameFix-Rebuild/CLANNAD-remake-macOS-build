use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

#[path = "build_support/resource_descriptor.rs"]
mod resource_descriptor;

/// Keep native Linux asset bytes out of Rust/LLVM's constant evaluator.
/// They remain read-only data in the executable, with the same slice API.
struct EmbeddedBytes {
    native: bool,
    assembly: String,
    files: Vec<PathBuf>,
    expressions: HashMap<PathBuf, String>,
}
impl EmbeddedBytes {
    fn new() -> Self {
        Self {
            native: env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux")
                && env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64")
                && env::var("HOST") == env::var("TARGET"),
            assembly: String::new(),
            files: Vec::new(),
            expressions: HashMap::new(),
        }
    }
    fn slice(&mut self, path: &Path) -> String {
        if path.parent().is_some_and(|p| p.ends_with("assets/audio")) {
            assert_eq!(
                path.file_name().unwrap(),
                "menu-hover.wav",
                "original-game audio must remain external"
            );
        }
        if !self.native {
            return format!("include_bytes!({path:?})");
        }
        let path = path.canonicalize().expect("asset path");
        if let Some(expression) = self.expressions.get(&path) {
            return expression.clone();
        }
        let symbol = format!("CLANNAD_BYTES_{}", self.files.len());
        let size = fs::metadata(&path).expect("asset metadata").len();
        // Keep the multi-gigabyte payload outside x86_64's small-data range.
        self.assembly.push_str(&format!(
            ".section .lrodata.{symbol},\"al\",@progbits\n.global {symbol}\n.hidden {symbol}\n.type {symbol},@object\n{symbol}:\n.incbin {path:?},0,{size}\n.size {symbol},.-{symbol}\n"
        ));
        let expression = format!(
            "{{ unsafe extern \"C\" {{ static {symbol}: [u8; {size}]; }} unsafe {{ &{symbol} }} }}"
        );
        self.files.push(path.clone());
        self.expressions.insert(path, expression.clone());
        expression
    }
    fn finish(mut self) {
        if !self.native {
            return;
        }
        self.assembly
            .push_str(".section .note.GNU-stack,\"\",@progbits\n");
        let out = PathBuf::from(env::var("OUT_DIR").unwrap());
        let source = out.join("clannad_bytes.s");
        let object = out.join("clannad_bytes.o");
        let archive = out.join("libclannad_bytes.a");
        let temporary = out.join("libclannad_bytes.a.tmp");
        let changed = fs::read_to_string(&source).ok().as_deref() != Some(&self.assembly);
        let timestamp = fs::metadata(&archive).and_then(|m| m.modified()).ok();
        let stale = changed
            || timestamp.is_none()
            || self.files.iter().any(|p| {
                fs::metadata(p)
                    .and_then(|m| m.modified())
                    .map_or(true, |mtime| Some(mtime) > timestamp)
            });
        if changed {
            fs::write(&source, &self.assembly).unwrap();
        }
        if stale {
            let status = Command::new("cc")
                .args(["-c", "-x", "assembler"])
                .arg(&source)
                .arg("-o")
                .arg(&object)
                .status()
                .expect("native Linux assembler (cc)");
            assert!(status.success(), "failed to embed native asset bytes");
            if temporary.exists() {
                fs::remove_file(&temporary).unwrap();
            }
            let status = Command::new("ar")
                .arg("crs")
                .arg(&temporary)
                .arg(&object)
                .status()
                .expect("native Linux archiver (ar)");
            assert!(status.success(), "failed to archive native asset bytes");
            fs::rename(&temporary, &archive).expect("publish complete embedded-byte archive");
        }
        if object.exists() {
            fs::remove_file(&object).expect("remove intermediate embedded-byte object");
        }
        println!("cargo:rustc-link-search=native={}", out.display());
        println!("cargo:rustc-link-lib=static=clannad_bytes");
    }
}
fn main() {
    let base = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    for input in ["assets/ui/timeline", "assets/story/timeline.json", "assets/story/opening.json",
                  "assets/direction/opening.json", "tools/build_timeline_layout.mjs"] {
        println!("cargo:rerun-if-changed={input}");
    }
    let layout = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("timeline-layout.json");
    let status = Command::new("node").arg("tools/build_timeline_layout.mjs").arg(layout)
        .current_dir(&base).status().expect("Node.js 18+ is required to build the timeline layout");
    assert!(status.success(), "timeline layout generation failed");
    let mut embedded = EmbeddedBytes::new();
    // Public builds embed resource identifiers only, never original-game audio bytes.
    println!("cargo:rerun-if-changed=assets/audio/provenance.json");
    let entries: Vec<serde_json::Value> = serde_json::from_str(
        &fs::read_to_string(base.join("assets/audio/provenance.json")).unwrap(),
    )
    .unwrap();
    let mut voices = std::collections::BTreeSet::new();
    let mut effects = std::collections::BTreeSet::new();
    for entry in &entries {
        let Some(name) = entry["output"]
            .as_str()
            .and_then(|p| p.strip_prefix("assets/audio/"))
        else {
            continue;
        };
        if let Some(id) = name
            .strip_prefix("voice-")
            .and_then(|p| p.strip_suffix(".ogg"))
        {
            voices.insert(id);
        }
        if let Some(id) = name
            .strip_prefix("effect-")
            .and_then(|p| p.strip_suffix(".wav"))
        {
            effects.insert(id);
        }
    }
    assert!(
        !voices.is_empty() && !effects.is_empty(),
        "missing audio binding metadata"
    );
    let mut source = String::from("pub static VOICE_IDS: &[&str] = &[\n");
    for id in voices {
        source.push_str(&format!("{id:?},\n"));
    }
    source.push_str("];\npub static EFFECT_IDS: &[&str] = &[\n");
    for id in effects {
        source.push_str(&format!("{id:?},\n"));
    }
    source.push_str(
        "];\npub fn voice_bound(id: &str) -> bool { VOICE_IDS.binary_search(&id).is_ok() }\n",
    );
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("voice_assets.rs"),
        source,
    )
    .unwrap();
    let mut arts = Vec::new();
    for folder in [
        "assets/art/chapter-one",
        "assets/art/chapter-two",
        "assets/art/calendar-v1",
        "assets/art/april16-18",
        "assets/art/april19-21",
        "assets/art/april22",
        "assets/art/april23-25",
        "assets/art/april26",
        "assets/art/april27",
        "assets/art/april28",
        "assets/art/april29",
        "assets/art/april30",
        "assets/art/may01-02",
        "assets/art/may03",
        "assets/art/may04-06",
        "assets/art/may07",
        "assets/art/may08",
        "assets/art/may10",
        "assets/art/may11",
        "assets/art/may12",
        "assets/art/may13",
        "assets/art/may14",
        "assets/art/may15",
        "assets/art/may16",
        "assets/art/may17",
        "assets/art/may18",
        "assets/art/school-routes",
        "assets/art/after01",
        "assets/art/after02",
        "assets/art/after03",
        "assets/art/after04",
        "assets/art/after05",
        "assets/art/after06",
        "assets/art/after11",
        "assets/art/after13",
        "assets/art/after14",
        "assets/art/after15",
        "assets/art/after17",
        "assets/art/after19",
        "assets/art/after20",
        "assets/art/after21",
        "assets/art/after22",
        "assets/art/after24",
        "assets/art/after30",
        "assets/art/after33",
        "assets/art/after34",
        "assets/art/after35",
        "assets/art/after36",
        "assets/art/after37",
        "assets/art/after38",
        "assets/art/after39",
        "assets/art/after40",
        "assets/art/after41",
        "assets/art/after42",
        "assets/art/after43",
        "assets/art/after44",
        "assets/art/after45",
        "assets/art/after46",
        "assets/art/after47",
        "assets/art/after48",
        "assets/art/after51",
        "assets/art/after52",
        "assets/art/after53",
        "assets/art/after54",
        "assets/art/after56",
        "assets/art/after57",
        "assets/art/after58",
        "assets/art/after59",
        "assets/art/after60",
        "assets/art/after61",
        "assets/art/after62",
        "assets/art/after63",
        "assets/art/after68",
        "assets/art/after69",
        "assets/art/after70",
        "assets/art/after71",
        "assets/art/after72",
        "assets/art/after73",
        "assets/art/after74",
        "assets/art/after75",
        "assets/art/after76",
        "assets/art/after77",
        "assets/art/after78",
        "assets/art/after79",
        "assets/art/after81",
        "assets/art/after82",
        "assets/art/after84",
        "assets/art/after85",
        "assets/art/after86",
        "assets/art/after88",
        "assets/art/after89",
        "assets/art/after90",
        "assets/cinematics/true-credits",
        "assets/art/after67",
        "assets/art/after66",
        "assets/art/after65",
        "assets/cinematics/credits",
        "assets/cinematics/kotomi-letter",
        "assets/art/scene-lighting",
    ] {
        println!("cargo:rerun-if-changed={folder}");
        arts.extend(
            fs::read_dir(base.join(folder))
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|p| p.extension().is_some_and(|s| s == "png")),
        );
    }
    arts.push(base.join("assets/art/title-v1/STT_BG10.png"));
    arts.sort();
    println!("cargo:rerun-if-changed=assets/art/chapter-layout.tsv");
    let layouts = fs::read_to_string(base.join("assets/art/chapter-layout.tsv")).unwrap();
    let mut source = String::from(
        "pub struct Art { pub resource: &'static str, pub texture: usize, pub path: &'static str, pub bytes: crate::asset_data::AssetData, pub size: [f32;2], pub sprite_rect: [f32;4] }\npub static CHAPTER_ART: &[Art] = &[\n",
    );
    // On macOS, only the descriptor enters the executable. An authorized
    // local resource root supplies the payload later; no asset pack is made.
    let external_art = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos");
    let canonical_base = external_art.then(|| base.canonicalize().expect("source checkout root"));
    println!("cargo:rerun-if-changed=build_support/resource_descriptor.rs");
    for (i, file) in arts.iter().enumerate() {
        println!("cargo:rerun-if-changed={}", file.display());
        // The source checkout contains internal symlink aliases. Emit the
        // canonical regular target, not the alias, to match the strict runtime
        // resource store; never resolve a target outside the source root.
        let external = canonical_base.as_ref().map(|root| {
            let descriptor = resource_descriptor::external_descriptor(root, file)
                .unwrap_or_else(|error| panic!("external resource descriptor {}: {error}", file.display()));
            println!("cargo:rerun-if-changed={}", descriptor.canonical.display());
            descriptor
        });
        let read_path = external.as_ref().map_or(file.as_path(), |d| d.canonical.as_path());
        let mut bytes = [0u8; 24];
        use std::io::Read;
        fs::File::open(read_path).unwrap().read_exact(&mut bytes).unwrap();
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
        let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
        let resource = file.file_stem().unwrap().to_str().unwrap();
        let path = file.strip_prefix(&base).unwrap().to_str().unwrap();
        let rect = if resource.starts_with("CG") {
            let line = layouts
                .lines()
                .find(|line| line.split('\t').next() == Some(resource))
                .expect("sprite layout missing");
            let n: Vec<f32> = line
                .split('\t')
                .skip(1)
                .map(|n| n.parse().unwrap())
                .collect();
            let scale = (n.get(5).copied().unwrap_or(720.) - n[4]) / (n[3] - n[1]);
            [
                640. - (n[0] + n[2]) * 0.5 * scale,
                n[4] - n[1] * scale,
                width as f32 * scale,
                height as f32 * scale,
            ]
        } else {
            [0., 0., 1280., 720.]
        };
        let data = if let Some(descriptor) = &external {
            let relative = &descriptor.relative;
            let length = descriptor.length;
            format!("crate::asset_data::AssetData::External {{ relative: {relative:?}, length: {length} }}")
        } else {
            format!("crate::asset_data::AssetData::Embedded({})", embedded.slice(file))
        };
        source.push_str(&format!("Art {{resource:{resource:?},texture:{},path:{path:?},bytes:{data},size:[{width}.,{height}.],sprite_rect:{rect:?}}},\n", i+17));
    }
    source.push_str(
        r#"];
pub fn art(resource:&str)->Option<&'static Art>{
    let resource=if ["FGCD02_ZH","FGCD03_ZH","FGCD04_ZH","FGCD05_ZH","FGCD06_ZH"]
        .iter().any(|alias|alias.eq_ignore_ascii_case(resource)){"FGCD01_ZH"}else{resource};
    let resource=if resource.eq_ignore_ascii_case("BG107N"){"BG007N1"}else if resource.eq_ignore_ascii_case("BG110"){"BG010"}else if resource.eq_ignore_ascii_case("BG044BN1H"){"BG044BN1"}else{resource};
    CHAPTER_ART.iter().find(|a|a.resource.eq_ignore_ascii_case(resource))
}
"#,
    );
    let frame_folder = base.join("assets/cinematics/op00");
    println!("cargo:rerun-if-changed={}", frame_folder.display());
    let mut movie_frames: Vec<_> = fs::read_dir(frame_folder)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s == "jpg"))
        .collect();
    movie_frames.sort();
    source.push_str("pub static OP00_FRAMES: &[(usize,&[u8])] = &[\n");
    for (i, file) in movie_frames.iter().enumerate() {
        let bytes = embedded.slice(file);
        source.push_str(&format!("({},{bytes}),\n", 17 + arts.len() + i));
    }
    source.push_str("];\n");
    let memory_folder = base.join("assets/cinematics/memories");
    println!("cargo:rerun-if-changed={}", memory_folder.display());
    let frame_index = fs::read_to_string(memory_folder.join("frames.txt")).unwrap();
    let memory_frames: Vec<_> = frame_index.lines().collect();
    assert_eq!(memory_frames.len(), 7200);
    let mut memory_indices = HashMap::new();
    let mut canonical = Vec::new();
    for name in &memory_frames {
        if !memory_indices.contains_key(name) {
            memory_indices.insert(*name, canonical.len());
            canonical.push(*name);
        }
    }
    source.push_str("pub static SZZC_CANONICAL_FRAMES: &[(usize,&[u8])] = &[\n");
    for (i, name) in canonical.iter().enumerate() {
        let bytes = embedded.slice(&memory_folder.join(name));
        source.push_str(&format!("({},{bytes}),\n", 17 + arts.len() + movie_frames.len() + i));
    }
    source.push_str("];\npub static SZZC_FRAMES: &[(usize,&[u8])] = &[\n");
    for name in &memory_frames {
        source.push_str(&format!("SZZC_CANONICAL_FRAMES[{}],\n", memory_indices[name]));
    }
    source.push_str("];\npub static SZZC_FRAME_FILES: &[&str] = &[\n");
    for name in &memory_frames { source.push_str(&format!("{name:?},\n")); }
    source.push_str("];\n");
    println!("cargo:rerun-if-changed=assets/cinematics/tv-ending");
    println!("cargo:rerun-if-changed=tools/import_tv_ending.py");
    let tv_folder = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("tv-ending");
    let python = if cfg!(windows) { "python" } else { "python3" };
    let status = Command::new(python).arg("tools/import_tv_ending.py").arg(&tv_folder)
        .current_dir(&base).status().expect("Python is required to prepare the ending movie");
    assert!(status.success(), "could not prepare the two ending clips with FFmpeg");
    let mut banks: Vec<_> = fs::read_dir(&tv_folder).unwrap().map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "mjpg")).collect();
    banks.sort();
    assert!(!banks.is_empty(), "missing TV ending frames");
    source.push_str("pub static TV_ENDING_BANKS: &[&[u8]] = &[\n");
    for bank in banks {
        source.push_str(&embedded.slice(&bank));
        source.push_str(",\n");
    }
    source.push_str("];\n");
    let sizes = embedded.slice(&tv_folder.join("sizes.le32"));
    source.push_str(&format!("pub static TV_ENDING_SIZES: &[u8] = {sizes};\n"));
    let soundtrack = embedded.slice(&tv_folder.join("soundtrack.ogg"));
    source.push_str(&format!(
        "pub static TV_ENDING_AUDIO: &[u8] = {soundtrack};\n"
    ));
    let catalog: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(base.join("assets/audio/music-loops.json")).unwrap(),
    )
    .unwrap();
    println!("cargo:rerun-if-changed=assets/audio/music-loops.json");
    let ids: std::collections::BTreeSet<_> = catalog["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["resource"].as_str().unwrap())
        .collect();
    source.push_str("pub static MUSIC_IDS: &[&str] = &[\n");
    for id in ids {
        source.push_str(&format!("{id:?},\n"));
    }
    source.push_str("];\npub fn has_music(resource: &str) -> bool { resource == \"TV_ENDING\" || MUSIC_IDS.contains(&resource) }\npub fn music_bytes(resource: &str) -> Option<&'static [u8]> { (resource == \"TV_ENDING\").then_some(TV_ENDING_AUDIO) }\n");
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("chapter_assets.rs"),
        source,
    )
    .unwrap();
    embedded.finish();
}
