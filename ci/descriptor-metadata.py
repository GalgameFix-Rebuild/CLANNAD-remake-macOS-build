"""Validate current fixed checkout resource metadata, never copy/read asset payloads."""
from pathlib import Path
import json
import re
import subprocess
import sys

root = Path(sys.argv[1]).resolve(strict=True)
scratch = Path(sys.argv[2]).resolve(strict=True)
source = (root / "build.rs").read_text()
start = source.index("let mut arts = Vec::new();")
end = source.index("arts.sort();", start)
folders = re.findall(r'"(assets/[^"]+)"', source[start:end])
paths = []
for folder in folders:
    path = root / folder
    if path.is_dir():
        paths.extend(str(p.relative_to(root)) for p in path.iterdir() if p.suffix == ".png")
    elif path.is_file():
        paths.append(folder)
    else:
        raise SystemExit("Expected resource directory/file missing from fixed checkout")
assert len(paths) == 1696, len(paths)
# Include the actual generator and runtime Store from the fixed source, with no
# Cargo dependencies and no resource payload access.
header = (
    '#[path=' + json.dumps(str(root / "build_support/resource_descriptor.rs")) + '] mod generator;\n'
    '#[path=' + json.dumps(str(root / "src/asset_data/store.rs")) + '] mod store;\n'
)
body = r"""
use std::path::PathBuf;
fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).unwrap()).canonicalize().unwrap();
    let store = store::Store::new(&root, 64*1024*1024).unwrap();
    let mut descriptors = Vec::new();
    let mut aliases = 0usize;
    for rel in std::env::args_os().skip(2) {
        let path = root.join(&rel);
        let descriptor = generator::external_descriptor(&root, &path).unwrap();
        if std::fs::symlink_metadata(&path).unwrap().file_type().is_symlink() {
            aliases += 1;
            let old = store::Descriptor::new(rel.to_str().unwrap(), descriptor.length).unwrap();
            assert!(store.validate_many([&old]).is_err());
        }
        descriptors.push(store::Descriptor::new(descriptor.relative, descriptor.length).unwrap());
    }
    assert_eq!(aliases, 13);
    assert_eq!(descriptors.len(), 1696);
    store.validate_many(descriptors.iter()).unwrap();
    println!("NATIVE_DESCRIPTOR_METADATA=PASS descriptors={} old_alias_rejections={}", descriptors.len(), aliases);
}
"""
harness = scratch / "descriptor-metadata.rs"
exe = scratch / "descriptor-metadata"
harness.write_text(header + body)
subprocess.run(["rustc", "--edition", "2024", "-Awarnings", str(harness), "-o", str(exe)], check=True)
subprocess.run([str(exe), str(root), *sorted(paths)], check=True)
