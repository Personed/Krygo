"""Package the tested GitHub Actions artifacts without rebuilding the compiler."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
from sbom import generate

ROOT = Path(__file__).resolve().parents[1]
REPO = "https://github.com/Personed/Krygo"
PLATFORMS = {
    "Linux-X64": ("linux-x86_64", "x86_64-unknown-linux-gnu", "krygo"),
    "Windows-X64": ("windows-x86_64", "x86_64-pc-windows-msvc", "krygo.exe"),
    "macOS-ARM64": ("macos-arm64", "aarch64-apple-darwin", "krygo"),
}


def checksum(path):
    return f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n"


def archive(path, *files):
    with ZipFile(path, "x", compression=ZIP_DEFLATED) as package:
        # Normalize ordering, ZIP timestamps and mode bits across staging hosts.
        for file in sorted(files, key=lambda item: item.name):
            info = ZipInfo(file.name, (1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = (0o100755 if file.name in {"krygo", "krygo.exe"} else 0o100644) << 16
            package.writestr(info, file.read_bytes(), compress_type=ZIP_DEFLATED)


def package(source, assets, version, commit):
    assets.mkdir()
    prefix = f"krygo-{version}"
    for runner, (platform, host, name) in PLATFORMS.items():
        folder = source / f"krygo-{runner}"
        binary = folder / name
        install = folder / "INSTALL.txt"
        sums = folder / "SHA256SUMS"
        expected = [f"krygo {version} for {host}", f"{REPO}/tree/{commit}"]
        if install.read_text(encoding="utf-8").splitlines()[:2] != expected:
            raise ValueError(f"Unexpected version, target or revision for {runner}")
        if sums.read_text() != checksum(binary):
            raise ValueError(f"Checksum mismatch for {runner}")
        # Actions downloads regular files without their executable bit.
        binary.chmod(0o755)
        archive(assets / f"{prefix}-{platform}.zip", binary, install, sums)

    vsix = source / "krygo-vscode" / f"{prefix}.vsix"
    with ZipFile(vsix) as extension:
        manifest = json.loads(extension.read("extension/package.json"))
        if (manifest["publisher"], manifest["name"], manifest["version"]) != (
                "personed", "krygo", version):
            raise ValueError("Unexpected VS Code extension")
    shutil.copyfile(vsix, assets / vsix.name)

    results = source / "krygo-benchmarks-linux-x64"
    samples = results / "samples.json"
    data = json.loads(samples.read_bytes())
    if (data["environment"]["revision"] != commit or
            f"Krygo — krygo {version}" not in data["versions"]):
        raise ValueError("Unexpected benchmark revision or version")
    archive(assets / f"{prefix}-benchmarks-linux-x86_64.zip", samples, results / "summary.md")
    (assets / f"{prefix}.spdx.json").write_bytes(generate(commit).encode())
    sums = "".join(checksum(file) for file in sorted(assets.iterdir()))
    (assets / "SHA256SUMS").write_text(sums, encoding="ascii")


def release_notes(version):
    changelog = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    heading, body = changelog.split("\n## ", 2)[1].split("\n", 1)
    if heading.split()[0] != version:
        raise ValueError("Expected the current version at the top of CHANGELOG.md")
    tree = f"{REPO}/blob/v{version}"
    changes = re.sub(r"\]\((?!https?://)", f"]({tree}/", body.strip())
    return f"""{changes}

## Install

Choose the Linux x86-64, Windows x86-64 or macOS ARM64 ZIP. Download
`SHA256SUMS` and `SHA256SUMS.sigstore.json` alongside it. Follow the
[verification guide]({tree}/docs/1.1.md#reproduce-and-verify) to check the signed
manifest, your archive checksum and build provenance. The compiler dependency
inventory is in `krygo-{version}.spdx.json`.

Extract the archive and follow `INSTALL.txt`. Run `krygo --version` to
check the installation. Scalar programs can use `--target native` with the compiler alone.
For C11, install GCC or Clang on Linux or macOS, or MinGW-w64
GCC on Windows. The default backend needs stable Rust and a linker.

Install the VS Code extension with `code --install-extension krygo-{version}.vsix`.
The standalone `krygo lsp` command requires Node.js 20 or later.
The benchmarks ZIP contains the Linux comparison report and raw samples for this commit.

[Getting started]({tree}/README.md#get-started) · [Português]({tree}/docs/pt-BR.md)
"""


if __name__ == "__main__":
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError("Expected a stable release version")
    target = ROOT / "target"
    notes = release_notes(version)
    package(target / "release-input", target / "release-assets", version, os.environ["GITHUB_SHA"])
    (target / "release-notes.md").write_text(notes, encoding="utf-8")
    print(version)
