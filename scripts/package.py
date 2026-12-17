"""Package a native release build and optionally attach it to a GitHub draft."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import tarfile
import tempfile
from urllib.request import Request, urlopen
import zipfile


def package(binary, version, host, universal=False):
    """Bundle the program, documentation and both licenses for its platform."""
    dest = binary.parent
    if universal and host != "x86_64-apple-darwin":
        raise ValueError("Use an Intel Mac and build both macOS targets")
    target = "universal-apple-darwin" if universal else host
    name = f"flipoxide-{version}-{target}"
    with tempfile.TemporaryDirectory(dir=dest) as temp:
        root = Path(temp) / name
        root.mkdir()
        for path in ("README.md", "LICENSE", "assets/OFL.txt"):
            shutil.copy(path, root)
        if host.endswith("-apple-darwin"):
            bundle = root / "Flipoxide.app/Contents"
            (bundle / "MacOS").mkdir(parents=True)
            app = bundle / "MacOS/flipoxide"
            if universal:
                arm = dest.parent / "aarch64-apple-darwin/release/flipoxide"
                subprocess.run(["lipo", "-create", binary, arm, "-output", app], check=True)
                subprocess.run(["lipo", app, "-verify_arch", "x86_64", "arm64"], check=True)
            else:
                shutil.copy(binary, app)
            (bundle / "Info.plist").write_bytes(plistlib.dumps({
                "CFBundleExecutable": "flipoxide",
                "CFBundleIdentifier": "com.github.rahmanshaon.flipoxide",
                "CFBundleName": "Flipoxide",
                "CFBundlePackageType": "APPL",
                "CFBundleShortVersionString": version,
                "CFBundleVersion": version,
                "NSHighResolutionCapable": True,
            }))
            if universal:
                subprocess.run(["codesign", "--force", "--sign", "-", bundle.parent], check=True)
                subprocess.run(["codesign", "--verify", "--strict", bundle.parent], check=True)
        else:
            shutil.copy(binary, root)
        if "-windows-" in host:
            archive = dest / f"{name}.zip"
            with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as out:
                for path in root.iterdir():
                    out.write(path, path.relative_to(temp))
        else:
            archive = dest / f"{name}.tar.gz"
            with tarfile.open(archive, "w:gz") as out:
                out.add(root, arcname=name)
        return archive


def upload(archive, version):
    """Accept only a public repository's existing draft for this exact build."""
    draft_id = os.environ["DRAFT_ID"]
    if not draft_id.isdecimal():
        raise ValueError("Expected a numeric draft release ID")
    repo = os.environ["GITHUB_REPOSITORY"]
    headers = {"Authorization": "Bearer " + os.environ["GH_TOKEN"]}
    api = f"https://api.github.com/repos/{repo}"

    def read(url):
        with urlopen(Request(url, headers=headers), timeout=30) as response:
            return json.load(response)

    draft = read(f"{api}/releases/{draft_id}")
    if (draft["draft"] is not True or draft["tag_name"] != f"v{version}"
            or draft["target_commitish"] != os.environ["GITHUB_SHA"]):
        raise ValueError("The draft must match the package version and commit SHA")
    if read(api)["visibility"] != "public":
        raise ValueError("Refusing to upload to a non-public repository")

    url = f"https://uploads.github.com/repos/{repo}/releases/{draft_id}/assets"
    payload = archive.read_bytes()
    sha = "sha256:" + hashlib.sha256(payload).hexdigest()
    headers["Content-Type"] = "application/octet-stream"
    request = Request(f"{url}?name={archive.name}", data=payload, headers=headers)
    with urlopen(request, timeout=180) as response:
        asset = json.load(response)
    if asset["state"] != "uploaded" or asset["digest"] != sha:
        raise ValueError("Release asset checksum verification failed")
    print(archive.name, sha)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--universal", action="store_true", help="combine Intel and Apple silicon builds")
    parser.add_argument("--upload", action="store_true", help="attach to a draft in Actions")
    args = parser.parse_args()
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
    ))
    version = metadata["packages"][0]["version"]
    host = next(line.split()[1] for line in subprocess.check_output(
        ["rustc", "-vV"], text=True
    ).splitlines() if line.startswith("host:"))
    binary = "flipoxide.exe" if "-windows-" in host else "flipoxide"
    archive = package(Path(metadata["target_directory"]) / "release" / binary,
                      version, host, universal=args.universal)
    print(archive)
    if args.upload:
        upload(archive, version)


if __name__ == "__main__":
    main()
