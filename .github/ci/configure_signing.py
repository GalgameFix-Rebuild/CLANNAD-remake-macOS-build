"""Store the existing publisher identity in encrypted GitHub Actions secrets."""
import argparse
import base64
from hashlib import sha256
import json
from pathlib import Path
import subprocess

from release import CERTIFICATE_SHA256


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repository", default="MuRongxin/CLANNAD-remake")
    parser.add_argument("--config", type=Path,
                        default=Path.home() / ".android/clannad-remake-signing/signing.json")
    args = parser.parse_args()
    config = json.loads(args.config.read_text())
    key = (args.config.parent / config["keystore"]).resolve()
    password_file = (args.config.parent / config["password_file"]).resolve()
    if config["alias"] != "murongxin":
        raise SystemExit("Expected the existing murongxin signing alias")
    certificate = subprocess.check_output([
        "openssl", "pkcs12", "-in", str(key), "-passin", "file:" + str(password_file),
        "-clcerts", "-nokeys"], stderr=subprocess.DEVNULL)
    der = subprocess.check_output(["openssl", "x509", "-outform", "DER"], input=certificate)
    if sha256(der).hexdigest() != CERTIFICATE_SHA256:
        raise SystemExit("Certificate differs from the published release identity")
    password = password_file.read_text().rstrip("\r\n")
    values = {"CLANNAD_RELEASE_P12_BASE64": base64.b64encode(key.read_bytes()).decode(),
              "CLANNAD_RELEASE_PASSWORD": password}
    for name, value in values.items():
        # gh encrypts with the repository's public key. Never put secret values in argv/logs.
        subprocess.run(["gh", "secret", "set", name, "--repo", args.repository],
                       input=value, text=True, check=True)
        print("Configured encrypted Actions secret:", name)


if __name__ == "__main__":
    main()
