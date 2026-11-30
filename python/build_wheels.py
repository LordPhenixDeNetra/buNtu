"""Construit les roues du paquet ``buntuu`` à partir des binaires signés d'une release.

Aucune compilation (ADR-0010) : chaque roue contient le module ``buntuu`` et le binaire brut
publié par ``release-delivery.yml``, après vérification de sa somme SHA-256.

    python python/build_wheels.py --version 0.3.0 --binaries dist-bin --out dist

Format : https://packaging.python.org/en/latest/specifications/binary-distribution-format/
Étiquettes : https://packaging.python.org/en/latest/specifications/platform-compatibility-tags/
(consultés le 2026-11-30). Bibliothèque standard seulement.
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import re
import zipfile
from pathlib import Path

NAME = "buntuu"
HERE = Path(__file__).parent

# Cible Rust -> (binaire de la release, étiquette de plateforme de la roue).
# Les binaires Linux sont statiques (musl) : ils tournent sur glibc comme sur musl.
TARGETS = {
    "x86_64-unknown-linux-musl": (
        "buntu-x86_64-unknown-linux-musl",
        "manylinux_2_17_x86_64.manylinux2014_x86_64.musllinux_1_1_x86_64",
    ),
    "aarch64-unknown-linux-musl": (
        "buntu-aarch64-unknown-linux-musl",
        "manylinux_2_17_aarch64.manylinux2014_aarch64.musllinux_1_1_aarch64",
    ),
    "aarch64-apple-darwin": ("buntu-aarch64-apple-darwin", "macosx_11_0_arm64"),
    "x86_64-pc-windows-msvc": ("buntu-x86_64-pc-windows-msvc.exe", "win_amd64"),
}

PRERELEASE = re.compile(r"^(\d+\.\d+\.\d+)-(alpha|beta|rc)\.(\d+)$")
PEP440_SUFFIX = {"alpha": "a", "beta": "b", "rc": "rc"}


def python_version(semver: str) -> str:
    """Version SemVer de buNtu -> version PEP 440 (``0.3.0-rc.1`` -> ``0.3.0rc1``)."""
    match = PRERELEASE.match(semver)
    if match:
        base, kind, number = match.groups()
        return f"{base}{PEP440_SUFFIX[kind]}{number}"
    if not re.fullmatch(r"\d+\.\d+\.\d+", semver):
        raise ValueError(f"version not supported: {semver}")
    return semver


def _digest(data: bytes) -> str:
    return "sha256=" + base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()


def _metadata(version: str) -> str:
    readme = (HERE / "README.md").read_text(encoding="utf-8")
    return (
        "Metadata-Version: 2.1\n"
        f"Name: {NAME}\n"
        f"Version: {version}\n"
        "Summary: buNtu AI gateway, started for you from Python (embedded binary)\n"
        "License: Apache-2.0\n"
        "Requires-Python: >=3.9\n"
        "Project-URL: Source, https://github.com/LordPhenixDeNetra/buNtu\n"
        "Project-URL: Documentation, https://github.com/LordPhenixDeNetra/buNtu/blob/main/docs/langages.md\n"
        "Classifier: License :: OSI Approved :: Apache Software License\n"
        "Classifier: Programming Language :: Python :: 3\n"
        "Description-Content-Type: text/markdown\n"
        "\n"
        f"{readme}"
    )


def build_wheel(binary: Path, platform_tag: str, version: str, out: Path) -> Path:
    """Écrit une roue pour une plateforme ; rend son chemin."""
    binary_name = "buntu.exe" if binary.name.endswith(".exe") else "buntu"
    dist_info = f"{NAME}-{version}.dist-info"
    tags = "\n".join(f"Tag: py3-none-{tag}" for tag in platform_tag.split("."))
    files: dict[str, tuple[bytes, int]] = {}
    for source in sorted((HERE / NAME).glob("*.py")):
        files[f"{NAME}/{source.name}"] = (source.read_bytes(), 0o644)
    files[f"{NAME}/bin/{binary_name}"] = (binary.read_bytes(), 0o755)
    files[f"{dist_info}/METADATA"] = (_metadata(version).encode(), 0o644)
    files[f"{dist_info}/WHEEL"] = (
        f"Wheel-Version: 1.0\nGenerator: buntuu-build-wheels\nRoot-Is-Purelib: false\n{tags}\n".encode(),
        0o644,
    )
    files[f"{dist_info}/entry_points.txt"] = (b"[console_scripts]\nbuntu = buntuu.__main__:main\n", 0o644)
    files[f"{dist_info}/licenses/LICENSE"] = ((HERE.parent / "LICENSE").read_bytes(), 0o644)

    record = [f"{path},{_digest(data)},{len(data)}" for path, (data, _) in files.items()]
    record.append(f"{dist_info}/RECORD,,")
    files[f"{dist_info}/RECORD"] = (("\n".join(record) + "\n").encode(), 0o644)

    out.mkdir(parents=True, exist_ok=True)
    wheel = out / f"{NAME}-{version}-py3-none-{platform_tag}.whl"
    with zipfile.ZipFile(wheel, "w", zipfile.ZIP_DEFLATED) as archive:
        for path, (data, mode) in files.items():
            entry = zipfile.ZipInfo(path, date_time=(1980, 1, 1, 0, 0, 0))
            entry.external_attr = (0o100000 | mode) << 16  # fichier ordinaire + droits Unix
            entry.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(entry, data)
    return wheel


def verify(binary: Path) -> None:
    """Compare le binaire à sa somme ``.sha256`` publiée avec la release."""
    expected = Path(f"{binary}.sha256").read_text(encoding="utf-8").split()[0].lower()
    actual = hashlib.sha256(binary.read_bytes()).hexdigest()
    if actual != expected:
        raise SystemExit(f"checksum mismatch for {binary.name}: {actual} != {expected}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--version", required=True, help="version SemVer, avec ou sans « v »")
    parser.add_argument("--binaries", type=Path, required=True, help="dossier des binaires bruts")
    parser.add_argument("--out", type=Path, default=Path("dist"))
    args = parser.parse_args()

    version = python_version(args.version.removeprefix("v"))
    for target, (asset, platform_tag) in TARGETS.items():
        binary = args.binaries / asset
        if not binary.is_file():
            raise SystemExit(f"missing binary for {target}: {binary}")
        verify(binary)
        print(build_wheel(binary, platform_tag, version, args.out))


if __name__ == "__main__":
    main()
