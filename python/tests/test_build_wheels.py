"""Tests du constructeur de roues (bibliothèque standard + pytest)."""

import base64
import hashlib
import sys
import zipfile
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import build_wheels  # noqa: E402


@pytest.mark.parametrize(
    ("semver", "expected"),
    [("0.3.0", "0.3.0"), ("0.3.0-rc.1", "0.3.0rc1"), ("1.0.0-alpha.2", "1.0.0a2"), ("1.0.0-beta.3", "1.0.0b3")],
)
def test_semver_maps_to_pep440(semver, expected):
    assert build_wheels.python_version(semver) == expected


def test_unsupported_prerelease_is_refused():
    with pytest.raises(ValueError):
        build_wheels.python_version("0.3.0-dev")


def test_wheel_is_well_formed(tmp_path):
    binary = tmp_path / "buntu-x86_64-unknown-linux-musl"
    binary.write_bytes(b"\x7fELF fake binary")
    tag = build_wheels.TARGETS["x86_64-unknown-linux-musl"][1]
    wheel = build_wheels.build_wheel(binary, tag, "0.3.0", tmp_path / "dist")

    assert wheel.name == f"buntuu-0.3.0-py3-none-{tag}.whl"
    with zipfile.ZipFile(wheel) as archive:
        names = set(archive.namelist())
        assert {"buntuu/__init__.py", "buntuu/__main__.py", "buntuu/bin/buntu"} <= names
        info = archive.getinfo("buntuu/bin/buntu")
        assert (info.external_attr >> 16) & 0o111, "le binaire doit rester exécutable"

        wheel_file = archive.read("buntuu-0.3.0.dist-info/WHEEL").decode()
        assert "Root-Is-Purelib: false" in wheel_file
        assert wheel_file.count("Tag: py3-none-") == 3  # manylinux, manylinux2014, musllinux

        # Chaque entrée du RECORD correspond au contenu réel (empreinte et taille).
        for line in archive.read("buntuu-0.3.0.dist-info/RECORD").decode().splitlines():
            path, digest, size = line.split(",")
            if path.endswith("RECORD"):
                continue
            data = archive.read(path)
            expected = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
            assert digest == f"sha256={expected}" and int(size) == len(data), path


def test_windows_wheel_keeps_the_exe_name(tmp_path):
    binary = tmp_path / "buntu-x86_64-pc-windows-msvc.exe"
    binary.write_bytes(b"MZ fake binary")
    wheel = build_wheels.build_wheel(binary, "win_amd64", "0.3.0", tmp_path)
    with zipfile.ZipFile(wheel) as archive:
        assert "buntuu/bin/buntu.exe" in archive.namelist()


def test_checksum_mismatch_is_refused(tmp_path):
    binary = tmp_path / "buntu-aarch64-apple-darwin"
    binary.write_bytes(b"binary")
    Path(f"{binary}.sha256").write_text("0" * 64 + "  buntu-aarch64-apple-darwin\n")
    with pytest.raises(SystemExit):
        build_wheels.verify(binary)
