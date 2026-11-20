use std::{env, fs, path::PathBuf};
fn main() {
    let base = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let mut source = String::from("static VOICE_ASSETS: &[(&str, &[u8])] = &[\n");
    println!("cargo:rerun-if-changed=assets/audio");
    let mut audio: Vec<_> = fs::read_dir(base.join("assets/audio"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    audio.sort();
    for file in &audio {
        let name = file.file_name().unwrap().to_str().unwrap();
        let Some(entry) = name
            .strip_prefix("voice-")
            .and_then(|n| n.strip_suffix(".ogg"))
        else {
            continue;
        };
        println!("cargo:rerun-if-changed={}", file.display());
        if file.exists() {
            source.push_str(&format!("(\"{entry}\", include_bytes!({:?})),\n", file));
        }
    }
    source.push_str("];\npub fn voice_bytes(id: &str) -> Option<&'static [u8]> { VOICE_ASSETS.binary_search_by(|(key, _)| key.cmp(&id)).ok().map(|index| VOICE_ASSETS[index].1) }\n");
    source.push_str("pub fn effect_bytes(id: &str)->Option<&'static [u8]>{match id {\n");
    for file in &audio {
        let name = file.file_name().unwrap().to_str().unwrap();
        if let Some(id) = name
            .strip_prefix("effect-")
            .and_then(|n| n.strip_suffix(".wav"))
        {
            source.push_str(&format!("{id:?}=>Some(include_bytes!({file:?})),\n"));
        }
    }
    source.push_str("_=>None}}\n");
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
        "assets/cinematics/credits",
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
    arts.sort();
    println!("cargo:rerun-if-changed=assets/art/chapter-layout.tsv");
    let layouts = fs::read_to_string(base.join("assets/art/chapter-layout.tsv")).unwrap();
    let mut source = String::from(
        "pub struct Art { pub resource: &'static str, pub texture: usize, pub path: &'static str, pub bytes: &'static [u8], pub size: [f32;2], pub sprite_rect: [f32;4] }\npub static CHAPTER_ART: &[Art] = &[\n",
    );
    for (i, file) in arts.iter().enumerate() {
        println!("cargo:rerun-if-changed={}", file.display());
        let bytes = fs::read(file).unwrap();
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
        source.push_str(&format!("Art {{resource:{resource:?},texture:{},path:{path:?},bytes:include_bytes!({file:?}),size:[{width}.,{height}.],sprite_rect:{rect:?}}},\n", i+17));
    }
    source.push_str("];\npub fn art(resource:&str)->Option<&'static Art>{CHAPTER_ART.iter().find(|a|a.resource.eq_ignore_ascii_case(resource))}\n");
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
        source.push_str(&format!(
            "({},include_bytes!({file:?})),\n",
            17 + arts.len() + i
        ));
    }
    source.push_str("];\n");
    source.push_str("pub static MUSIC_ASSETS: &[(&str,&[u8])] = &[\n");
    for (resource, filename) in [
        ("BGM26A", "fantasy.ogg"),
        ("BGM01", "town.ogg"),
        ("BGM02A", "nagisa.ogg"),
    ] {
        let file = base.join("assets/audio").join(filename);
        source.push_str(&format!("({resource:?},include_bytes!({file:?})),\n"));
    }
    for file in &audio {
        let name = file.file_name().unwrap().to_str().unwrap();
        if (name.starts_with("BGM") || name == "OP00.ogg") && name.ends_with(".ogg") {
            let resource = name.strip_suffix(".ogg").unwrap();
            source.push_str(&format!("({resource:?},include_bytes!({file:?})),\n"));
        }
    }
    source.push_str("];\npub fn music_bytes(resource:&str)->Option<&'static [u8]>{MUSIC_ASSETS.iter().find(|(id,_)|*id==resource).map(|(_,bytes)|*bytes)}\n");
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("chapter_assets.rs"),
        source,
    )
    .unwrap();
}
