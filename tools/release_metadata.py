"""Shared release version and local publisher identity; never package private keys."""
from contextlib import contextmanager
from dataclasses import dataclass
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import secrets
import shutil
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]


@dataclass(frozen=True)
class Release:
    version: str
    publisher: str
    build: int


def metadata(root=ROOT):
    with (root / "Cargo.toml").open("rb") as stream:
        package = tomllib.load(stream)["package"]
    version = package["version"]
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError("Public release version must be major.minor.patch")
    major, minor, patch = map(int, version.split("."))
    build = major * 10000 + minor * 100 + patch
    if minor >= 100 or patch >= 100 or not 0 < build <= 2100000000:
        raise ValueError("Release version exceeds the supported build-number range")
    return Release(version, package["authors"][0], build)


@dataclass(frozen=True)
class SigningIdentity:
    keystore: Path
    password_file: Path
    alias: str


def signing_identity(config=None):
    config = Path(config or Path.home() / ".android/clannad-remake-signing/signing.json")
    values = json.loads(config.read_text())
    identity = SigningIdentity(
        (config.parent / values["keystore"]).resolve(),
        (config.parent / values["password_file"]).resolve(), values["alias"])
    if not identity.keystore.is_file() or not identity.password_file.is_file():
        raise ValueError("Release keystore or its password file is unavailable")
    return identity


def certificate(identity):
    data = subprocess.check_output([
        "openssl", "pkcs12", "-in", str(identity.keystore), "-passin",
        "file:" + str(identity.password_file), "-clcerts", "-nokeys"])
    subject = subprocess.check_output([
        "openssl", "x509", "-noout", "-subject", "-nameopt", "RFC2253"],
        input=data, text=False).decode().strip()
    if subject != "subject=CN=" + metadata().publisher:
        raise ValueError("Signing certificate does not match the release publisher")
    return data


def sign_windows_executable(source, destination, identity):
    tool = os.environ.get("OSSLSIGNCODE") or shutil.which("osslsigncode")
    if not tool:
        raise ValueError("Windows self-signing requires osslsigncode or OSSLSIGNCODE")
    with tempfile.TemporaryDirectory(prefix="clannad-pe-signing-") as temp:
        cert = Path(temp) / "publisher.pem"
        cert.write_bytes(certificate(identity))
        command = [tool, "sign", "-h", "sha256", "-pkcs12", str(identity.keystore),
                   "-readpass", str(identity.password_file), "-n",
                   f"CLANNAD {metadata().version} - {metadata().publisher}"]
        if timestamp := os.environ.get("CLANNAD_TIMESTAMP_URL"):
            command.extend(["-ts", timestamp])
        subprocess.run([*command, "-in", str(source), "-out", str(destination)], check=True)
        try:
            subprocess.run([tool, "verify", "-CAfile", str(cert), "-in", str(destination)], check=True)
        except BaseException:
            Path(destination).unlink(missing_ok=True)
            raise


@contextmanager
def pem_identity(identity):
    # Export only an encrypted, temporary private key inside a private directory.
    with tempfile.TemporaryDirectory(prefix="clannad-signing-") as temp:
        cert, key = Path(temp) / "publisher.pem", Path(temp) / "private.pem"
        cert.write_bytes(certificate(identity))
        key.touch(mode=0o600)
        env = dict(os.environ, CLANNAD_TEMP_KEY_PASSWORD=secrets.token_hex(32))
        subprocess.run([
            "openssl", "pkcs12", "-in", str(identity.keystore), "-passin",
            "file:" + str(identity.password_file), "-nocerts", "-out", str(key),
            "-passout", "env:CLANNAD_TEMP_KEY_PASSWORD"], check=True, env=env)
        yield cert, key, env


def sign_archive(archive, identity):
    archive = Path(archive)
    signature = Path(str(archive) + ".sig")
    temporary = Path(str(signature) + ".tmp")
    try:
        with pem_identity(identity) as (cert, key, env):
            subprocess.run([
                "openssl", "cms", "-sign", "-binary", "-md", "sha256",
                "-in", str(archive), "-signer", str(cert), "-inkey", str(key),
                "-passin", "env:CLANNAD_TEMP_KEY_PASSWORD", "-outform", "DER",
                "-out", str(temporary)], check=True, env=env)
            # The certificate is self-signed: verify the signature, not public-CA trust.
            subprocess.run([
                "openssl", "cms", "-verify", "-binary", "-inform", "DER",
                "-in", str(temporary), "-content", str(archive), "-noverify",
                "-out", os.devnull], check=True)
            (archive.parent / "Murongxin-signing-certificate.pem").write_bytes(cert.read_bytes())
        temporary.replace(signature)
        digest = sha256()
        with archive.open("rb") as stream:
            for chunk in iter(lambda: stream.read(4 * 1024 * 1024), b""):
                digest.update(chunk)
        Path(str(archive) + ".sha256").write_text(
            digest.hexdigest() + "  " + archive.name + "\n", encoding="utf-8")
    finally:
        temporary.unlink(missing_ok=True)
    print("Publisher signature:", signature)
