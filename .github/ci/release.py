"""Coordinate versioned, signed platform packages without modifying published releases."""
import argparse
import base64
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib
from urllib.error import HTTPError
from urllib.parse import quote
from urllib.request import Request, urlopen

VOLUME_MIB = 2000
PUBLISHER = "Murongxin"
CERTIFICATE_SHA256 = "05e14ea8c2cf252bf78ff75c6233909116418cf8d743ea4dcd7af89fc46950cd"
SOURCES_MARKER = "<!-- clannad-release-sources:"
PLATFORMS = {
    "linux-x86_64": ("main", "ubuntu-24.04"),
    "windows-x64": ("windows_platform", "ubuntu-24.04"),
    "android-arm64": ("android_platform", "ubuntu-24.04"),
    "macos-arm64": ("macos_platform", "macos-15"),
}


def run(*args, **kwargs):
    return subprocess.run([str(a) for a in args], check=True, **kwargs)


def tag_version(tag):
    match = re.fullmatch(r"(?:v|build-test-v)(\d+\.\d+\.\d+)(-\d+)?", tag)
    if not match or bool(match[2]) != tag.startswith("build-test-"):
        raise ValueError("Release tag must be vMAJOR.MINOR.PATCH")
    return match[1]


def repository():
    name = os.environ["GITHUB_REPOSITORY"]
    if not re.fullmatch(r"[\w.-]+/[\w.-]+", name):
        raise ValueError("Invalid repository")
    return name


def api(path, missing=False, data=None):
    request = Request("https://api.github.com/repos/" + repository() + "/" + path,
                      data=json.dumps(data).encode() if data is not None else None,
                      headers={"Authorization": "Bearer " + os.environ["GH_TOKEN"],
                               "Accept": "application/vnd.github+json",
                               "Content-Type": "application/json",
                               "User-Agent": "clannad-release"})
    try:
        with urlopen(request, timeout=60) as response:
            return json.load(response)
    except HTTPError as error:
        if missing and error.code == 404:
            return None
        raise RuntimeError(f"GitHub API {path}: HTTP {error.code}") from None


def gh(*args):
    return run("gh", "release", *args, "--repo", repository())


def source_metadata(commit):
    data = api("contents/Cargo.toml?ref=" + quote(commit, safe=""))
    return tomllib.loads(base64.b64decode(data["content"]).decode())["package"]


def make_sources(tag, macos=False, test_build=False):
    version = tag_version(tag)
    # Resolve every branch once; all build jobs subsequently check out these SHAs.
    tag_commit = api("commits/" + ("main" if test_build else quote(tag, safe="")))["sha"]
    sources = []
    for platform, (branch, runner) in PLATFORMS.items():
        if platform == "macos-arm64" and not macos:
            continue
        commit = tag_commit if branch == "main" else api("commits/" + branch)["sha"]
        package = source_metadata(commit)
        if package["version"] != version or package["authors"][0] != PUBLISHER:
            raise ValueError(f"{branch}: expected version {version} and publisher {PUBLISHER}; "
                             "synchronize platform versions before releasing")
        sources.append(dict(platform=platform, branch=branch, runner=runner, sha=commit))
    return sources


def signing_folder():
    return Path(os.environ["RUNNER_TEMP"]) / "clannad-release-signing"


def prepare_signing():
    encoded = os.environ.get("CLANNAD_RELEASE_P12_BASE64", "")
    password = os.environ.get("CLANNAD_RELEASE_PASSWORD", "")
    if not encoded or not password:
        raise ValueError("Configure repository Actions secrets CLANNAD_RELEASE_P12_BASE64 "
                         "and CLANNAD_RELEASE_PASSWORD using the existing Murongxin key")
    if "\n" in password or "\r" in password:
        raise ValueError("Signing password must contain exactly one line")
    folder = signing_folder()
    folder.mkdir(mode=0o700, parents=True, exist_ok=True)
    folder.chmod(0o700)
    for name, data in [("publisher.p12", base64.b64decode(encoded, validate=True)),
                       ("password.txt", (password + "\n").encode())]:
        path = folder / name
        with path.open("wb") as stream:
            path.chmod(0o600)
            stream.write(data)
    # Keep the existing release certificate; never silently generate a new Android identity.
    certificate = run("openssl", "pkcs12", "-in", folder / "publisher.p12", "-passin",
                      "file:" + str(folder / "password.txt"), "-clcerts", "-nokeys",
                      stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout
    der = run("openssl", "x509", "-outform", "DER", input=certificate,
              stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout
    if sha256(der).hexdigest() != CERTIFICATE_SHA256:
        raise ValueError("Signing certificate differs from the published Murongxin identity")
    config = folder / "signing.json"
    config.write_text(json.dumps(dict(keystore="publisher.p12", password_file="password.txt",
                                     alias="murongxin")), encoding="utf-8")
    config.chmod(0o600)
    return config


def read_sources():
    sources = json.loads(os.environ["RELEASE_SOURCES"])
    if not isinstance(sources, list) or not sources:
        raise ValueError("Missing pinned release sources")
    if len({row["platform"] for row in sources}) != len(sources):
        raise ValueError("Duplicate release platform")
    for row in sources:
        if row["platform"] not in PLATFORMS or not re.fullmatch(r"[a-f0-9]{40}", row["sha"]):
            raise ValueError("Invalid pinned release source")
    return sources


def release_body(tag, sources):
    lines = [f"CLANNAD Remake {tag} · {PUBLISHER}", "", "### 下载与安装", "",
             "下载自己平台的全部 `.7z.001`、`.002` 等分卷，放在同一目录，",
             "用 7-Zip 打开 `.7z.001`，再解压其中的原始游戏包或安装 APK。",
             f"每卷最多 {VOLUME_MIB}MiB；可选高清素材需另行下载。", "",
             "`SHA256SUMS.txt` 校验分卷，`ORIGINAL-SHA256SUMS.txt` 校验还原后的原始包。", "",
             "先准备好《CLANNAD》原版游戏。", "",
             "- **Linux / Windows**　在标题画面点击「选择文件夹」，指定原版游戏的位置。也可粘贴路径后点「检查目录」。",
             "- **Android**　把电脑上的整个原版游戏目录复制到手机，再点「选择文件夹」选中它，并允许访问。", "",
             "核验通过后自动进入游戏。默认直接读取原版目录。想在游玩时后台复制所需资源，可在选择目录前勾选「游戏资源加速」。", "",
             "Linux 包内已附带读取片头音轨所需的工具。Windows 和 Android 沿用 Murongxin 自签名证书。", "",
             "### 切换游戏美术", "",
             "Linux、Windows 和 Android 默认使用「重绘」。在「设置 → 显示与画面 → 游戏美术」中选择「原版」，即可从当前台词继续，存档通用。",
             "原版背景、立绘和事件 CG 按 4:3 完整居中显示，两侧留黑。请保留原版目录中的 `g00` 文件夹。", "",
             "### 构建源码", "", "| 平台 | 分支 | 提交 |", "| --- | --- | --- |"]
    if tag.startswith("build-test-"):
        lines[0] += " · 测试草稿，不用于正式发布"
    if any(row["platform"] == "macos-arm64" for row in sources):
        section = lines.index("### 切换游戏美术")
        lines[section:section] = ["macOS 为实验性 Apple Silicon 版，未使用 Apple Developer 签名或公证。", ""]
    for row in sources:
        lines.append(f"| {row['platform']} | `{row['branch']}` | "
                     f"[{row['sha'][:12]}](https://github.com/{repository()}/commit/{row['sha']}) |")
    lines += ["", SOURCES_MARKER + json.dumps(sources, separators=(",", ":")) + " -->", ""]
    return "\n".join(lines)


def require_draft(tag, sources):
    release_id = os.environ.get("RELEASE_ID")
    if release_id:
        if not release_id.isdigit():
            raise ValueError("Invalid release ID")
        release = api("releases/" + release_id)
    else:
        release = api("releases/tags/" + quote(tag, safe=""), missing=True)
    # The tag endpoint returns published releases. Find unpublished drafts by listing them.
    page = 1
    while release is None:
        entries = api(f"releases?per_page=100&page={page}")
        release = next((entry for entry in entries if entry["tag_name"] == tag), None)
        if release is not None or len(entries) < 100:
            break
        page += 1
    if release:
        validate_draft(tag, sources, release)
    return release


def validate_draft(tag, sources, release):
    if release.get("tag_name", tag) != tag:
        raise ValueError("Release ID points to a different version tag")
    if release:
        if not release["draft"]:
            raise ValueError(f"{tag} is already published; existing release files will not be replaced")
        expected = SOURCES_MARKER + json.dumps(sources, separators=(",", ":")) + " -->"
        if expected not in (release.get("body") or ""):
            raise ValueError("Existing draft uses different sources; inspect or remove it before retrying")


def plan():
    tag = os.environ["RELEASE_TAG"]
    test_build = os.environ.get("TEST_BUILD") == "true"
    sources = make_sources(tag, os.environ.get("INCLUDE_MACOS") == "true", test_build=test_build)
    if test_build:
        if not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
            raise ValueError("Specify the base version, such as v2.0.0, for a test build")
        tag = f"build-test-{tag}-{os.environ['GITHUB_RUN_ID']}"
        tag_version(tag)
    if os.environ.get("VALIDATE_ONLY") != "true":
        require_draft(tag, sources)
    try:
        prepare_signing()
    finally:
        shutil.rmtree(signing_folder(), ignore_errors=True)
    values = dict(tag=tag, matrix=json.dumps({"include": sources}), sources=json.dumps(sources))
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as stream:
        for key, value in values.items():
            print(f"{key}={value}", file=stream)
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as stream:
        stream.write(release_body(tag, sources))
    print("Version, pinned source commits and publisher signing identity verified")


def draft():
    tag, sources = os.environ["RELEASE_TAG"], read_sources()
    release = require_draft(tag, sources)
    if release:
        print("Reusing matching unpublished release draft")
    else:
        reference = api("git/ref/tags/" + quote(tag, safe=""), missing=True)
        if tag.startswith("build-test-"):
            commit = next(row["sha"] for row in sources if row["platform"] == "linux-x86_64")
            if reference and reference["object"]["sha"] != commit:
                raise ValueError("Existing test tag points to different source")
            if not reference:
                run("gh", "api", f"repos/{repository()}/git/refs", "--method", "POST", "-f",
                    "ref=refs/tags/" + tag, "-f", "sha=" + commit, stdout=subprocess.DEVNULL)
        elif not reference:
            raise ValueError("The version tag must already exist")
        release = api("releases", data={"tag_name": tag, "draft": True,
                                       "name": "CLANNAD Remake " + tag, "body": release_body(tag, sources)})
    validate_draft(tag, sources, release)
    # Carry the POST response's ID across jobs; avoid draft indexing and tag lookup delays.
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as stream:
        print("id=" + str(release["id"]), file=stream)
    print("Release draft ID:", release["id"])


def check_draft():
    tag, sources = os.environ["RELEASE_TAG"], read_sources()
    if not require_draft(tag, sources):
        raise ValueError("Cannot access the release draft")
    platform = os.environ["RELEASE_PLATFORM"]
    if platform not in PLATFORMS:
        raise ValueError("Invalid release platform")
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        probe = root / f"ci-access-{platform}.txt"
        probe.write_text("CLANNAD draft upload/download check\n", encoding="utf-8")
        gh("upload", tag, probe, "--clobber")
        try:
            downloaded = root / "downloaded"
            gh("download", tag, "--pattern", probe.name, "--dir", downloaded)
            if digest(downloaded / probe.name) != digest(probe):
                raise ValueError("Draft upload/download checksum mismatch")
        finally:
            gh("delete-asset", tag, probe.name, "--yes")
    print("Draft read, upload and download permissions verified")


def digest(path):
    value = sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(4 * 1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def split_archive(archive, output, tag, platform, volume_mib=VOLUME_MIB):
    if output.exists() and any(output.iterdir()):
        raise ValueError("Package output directory must be empty")
    output.mkdir(parents=True, exist_ok=True)
    sevenzip = shutil.which("7zz") or shutil.which("7z")
    if not sevenzip:
        raise ValueError("7-Zip is required")
    stem = f"clannad-remake-{tag}-{platform}"
    run(sevenzip, "a", "-t7z", "-mx=0", f"-v{volume_mib}m", output / (stem + ".7z"),
        archive.name, cwd=archive.parent)
    parts = sorted(output.glob(stem + ".7z.*"))
    if not parts:
        raise ValueError("7-Zip did not produce release volumes")
    run(sevenzip, "t", parts[0])
    (output / f"SHA256SUMS-{platform}.txt").write_text(
        "".join(f"{digest(p)}  {p.name}\n" for p in parts), encoding="utf-8")
    (output / f"ORIGINAL-SHA256SUMS-{platform}.txt").write_text(
        f"{digest(archive)}  {archive.name}\n", encoding="utf-8")


def build(source, output):
    tag, platform = os.environ["RELEASE_TAG"], os.environ["RELEASE_PLATFORM"]
    row = next(row for row in read_sources() if row["platform"] == platform)
    commit = run("git", "rev-parse", "HEAD", cwd=source, stdout=subprocess.PIPE,
                 text=True).stdout.strip()
    package = tomllib.loads((source / "Cargo.toml").read_text())["package"]
    if commit != row["sha"] or package["version"] != tag_version(tag):
        raise ValueError("Checked-out source does not match the release plan")
    # Refuse older platform sources that still distribute embedded originals.
    checker = Path(__file__).resolve().parents[2] / "tools/verify_audio_policy.py"
    run("python3", checker, "--source", source)
    config = prepare_signing()
    run("python3", "tools/export_timeline.py", "--check", cwd=source)
    if platform == "windows-x64":
        run("python3", "-m", "unittest", "discover", "-s", "tools", "-p",
            "test_sign_windows_release.py", cwd=source)
        run("python3", "tools/package.py", "--target", "x86_64-pc-windows-gnu",
            "--signing-config", config, cwd=source)
    elif platform == "android-arm64":
        run("python3", "packaging/android/tests/check.py", cwd=source)
        run("python3", "packaging/android/build.py", "--release-key", "--signing-config",
            config, cwd=source)
    else:
        if platform == "linux-x86_64":
            run("bash", "tools/build.sh", "build", "--release", "--locked", cwd=source)
            binary = source / "target/release/clannad-remake"
            run(binary, "--version", cwd=source)
            run("python3", checker, "--binary", binary, "--expect-missing-source")
        else:
            run("cargo", "build", "--release", "--locked", cwd=source)
            binary = source / "target/release/clannad-remake"
            run("codesign", "--force", "--sign", "-", binary)
            run("codesign", "--verify", "--strict", binary)
        run("python3", "tools/package.py", "--profile", "release", "--signing-config",
            config, cwd=source)
    archive = source / "dist" / expected_original(tag, platform)
    if not archive.is_file():
        raise ValueError("Missing expected release package: " + archive.name)
    split_archive(archive, output, tag, platform)


def upload(output):
    tag, sources = os.environ["RELEASE_TAG"], read_sources()
    release = require_draft(tag, sources)
    if not release:
        raise ValueError("Release draft disappeared")
    platform = os.environ["RELEASE_PLATFORM"]
    prefix = f"clannad-remake-{tag}-{platform}.7z."
    files = sorted(output.iterdir())
    if not files:
        raise ValueError("No release package files to upload")
    for path in files:
        if not (re.fullmatch(re.escape(prefix) + r"\d{3}", path.name) or path.name in
                (f"SHA256SUMS-{platform}.txt", f"ORIGINAL-SHA256SUMS-{platform}.txt")):
            raise ValueError("Unexpected release output: " + path.name)
        if path.stat().st_size >= 2 * 1024**3:
            raise ValueError("Release asset exceeds GitHub's per-file limit")
    gh("upload", tag, *files, "--clobber")


def parse_checksums(text):
    values = {}
    for line in text.splitlines():
        match = re.fullmatch(r"([a-f0-9]{64})  ([\w.-]+)", line)
        if not match or match[2] in values:
            raise ValueError("Invalid or duplicate checksum entry")
        values[match[2]] = match[1]
    if not values:
        raise ValueError("Empty checksum list")
    return values


def expected_original(tag, platform):
    suffix = {"linux-x86_64": "linux-x86_64.tar.gz", "windows-x64": "windows-x64.zip",
              "android-arm64": "android-arm64.apk", "macos-arm64": "darwin-arm64.zip"}[platform]
    return f"clannad-remake-v{tag_version(tag)}-{suffix}"


def finish():
    tag, sources = os.environ["RELEASE_TAG"], read_sources()
    release = require_draft(tag, sources)
    if not release:
        raise ValueError("Missing release draft")
    assets = api(f"releases/{release['id']}/assets?per_page=100")
    by_name = {asset["name"]: asset for asset in assets}
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        gh("download", tag, "--pattern", "SHA256SUMS*.txt", "--pattern",
           "ORIGINAL-SHA256SUMS*.txt", "--dir", root)
        parts, originals, temporary = {}, {}, []
        combined = {}
        for prefix in ["SHA256SUMS", "ORIGINAL-SHA256SUMS"]:
            file = root / f"{prefix}.txt"
            combined[prefix] = parse_checksums(file.read_text()) if file.exists() else {}
        for row in sources:
            platform = row["platform"]
            for prefix, target in [("SHA256SUMS", parts), ("ORIGINAL-SHA256SUMS", originals)]:
                file = root / f"{prefix}-{platform}.txt"
                # Finalization may be retried after some temporary hash lists were removed.
                entries = parse_checksums(file.read_text()) if file.exists() else {
                    name: value for name, value in combined[prefix].items() if
                    (name.startswith(f"clannad-remake-{tag}-{platform}.7z.") if prefix == "SHA256SUMS"
                     else name == expected_original(tag, platform))}
                if not entries:
                    raise ValueError("Missing package checksums for " + platform)
                if prefix == "ORIGINAL-SHA256SUMS" and set(entries) != {expected_original(tag, platform)}:
                    raise ValueError("Unexpected original package for " + platform)
                if prefix == "SHA256SUMS" and any(not re.fullmatch(
                        re.escape(f"clannad-remake-{tag}-{platform}.7z.") + r"\d{3}", name)
                        for name in entries):
                    raise ValueError("Unexpected package volume for " + platform)
                if set(entries) & set(target):
                    raise ValueError("Duplicate package across platforms")
                target.update(entries)
                if file.name in by_name:
                    temporary.append(file.name)
            platform_parts = sorted(name for name in parts if
                                    name.startswith(f"clannad-remake-{tag}-{platform}.7z."))
            if not platform_parts or [int(name.rsplit(".", 1)[1]) for name in platform_parts] != list(range(1, len(platform_parts) + 1)):
                raise ValueError("Missing or non-contiguous package volumes for " + platform)
        for name, value in parts.items():
            asset = by_name.get(name)
            if not asset or asset["size"] >= 2 * 1024**3:
                raise ValueError("Missing or oversized uploaded part: " + name)
            if asset.get("digest") and asset["digest"] != "sha256:" + value:
                raise ValueError("Uploaded part checksum mismatch: " + name)
        for name, entries in [("SHA256SUMS.txt", parts), ("ORIGINAL-SHA256SUMS.txt", originals)]:
            path = root / name
            path.write_text("".join(f"{value}  {file}\n" for file, value in sorted(entries.items())), encoding="utf-8")
            gh("upload", tag, path, "--clobber")
        for name in temporary:
            gh("delete-asset", tag, name, "--yes")
    if os.environ.get("PUBLISH_RELEASE") == "true" and not tag.startswith("build-test-"):
        gh("edit", tag, "--draft=false")
        print("Published all verified platform packages")
    else:
        print("All packages are ready in the unpublished draft")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["plan", "draft", "check-draft", "build", "upload", "finish", "clean-signing"])
    parser.add_argument("--source", type=Path, default=Path("."))
    parser.add_argument("--output", type=Path, default=Path("packages"))
    args = parser.parse_args()
    if args.command == "build":
        build(args.source.resolve(), args.output.resolve())
    elif args.command == "upload":
        upload(args.output.resolve())
    elif args.command == "clean-signing":
        shutil.rmtree(signing_folder(), ignore_errors=True)
    elif args.command == "check-draft":
        check_draft()
    else:
        globals()[args.command]()


if __name__ == "__main__":
    try:
        main()
    except (ValueError, RuntimeError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from None
