#!/usr/bin/env bash
# Package the release assets and SHA256SUMS from the CI build artifacts.
#
# Usage: bash scripts/package-release.sh ARTIFACTS_DIR OUT_DIR
#
# ARTIFACTS_DIR is what `gh run download RUN_ID -D ARTIFACTS_DIR -p 'document-privacy-studio-*'`
# writes for a CI run (one subdirectory per artifact):
#
#   document-privacy-studio-cli-linux-x64/document-privacy-inspect
#   document-privacy-studio-cli-macos-arm64/document-privacy-inspect
#   document-privacy-studio-cli-windows-x64/document-privacy-inspect.exe
#   document-privacy-studio-app-linux-x64/      the .AppImage and the .deb from `tauri build`
#   document-privacy-studio-app-macos-arm64/    the .dmg
#   document-privacy-studio-app-windows-x64/    the NSIS -setup.exe and the .msi
#   document-privacy-studio-third-party-notices/{cli,app}/THIRD-PARTY-LICENSES.html
#
# LICENSE and README.md come from this checkout, and the version from its Cargo.toml (which
# must match package.json and src-tauri/tauri.conf.json), so run the script from a checkout of
# the commit that CI built.
#
# OUT_DIR must be empty or not exist. The script writes
#
#   document-privacy-studio-cli-VERSION-linux-x64.tar.gz
#   document-privacy-studio-cli-VERSION-macos-arm64.tar.gz
#   document-privacy-studio-cli-VERSION-windows-x64.zip
#   document-privacy-studio-VERSION-linux-x64.AppImage
#   document-privacy-studio-VERSION-linux-x64.deb
#   document-privacy-studio-VERSION-macos-arm64.dmg
#   document-privacy-studio-VERSION-windows-x64-setup.exe
#   document-privacy-studio-VERSION-windows-x64.msi
#   SHA256SUMS
#
# Each CLI archive holds document-privacy-studio-cli-VERSION/ with the binary, LICENSE,
# README.md and THIRD-PARTY-LICENSES.html. The archives are reproducible: entries are sorted,
# timestamps fixed (1970-01-01 in tar, 1980-01-01 in zip), owner and group 0, modes 0755 for
# the binary and 0644 otherwise, whatever the file system reports. The desktop bundles are
# copied byte for byte under the names above (they already contain LICENSE and the app's
# THIRD-PARTY-LICENSES.html; see src-tauri/tauri.release.conf.json).
# Runs in Linux and Git Bash; needs Python 3.8+ (the archive and checksum code) and sha256sum.
set -euo pipefail

if [ "$#" -ne 2 ]; then
    echo "usage: bash scripts/package-release.sh ARTIFACTS_DIR OUT_DIR" >&2
    exit 2
fi
artifacts=$1
out=$2
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)

python=
for candidate in python3 python; do
    if "$candidate" -c 'import sys; sys.exit(sys.version_info < (3, 8))' >/dev/null 2>&1; then
        python=$candidate
        break
    fi
done
if [ -z "$python" ]; then
    echo "error: Python 3.8 or newer is required" >&2
    exit 1
fi

"$python" -I - "$root" "$artifacts" "$out" <<'PY'
import gzip
import hashlib
import io
import json
import os
import re
import struct
import sys
import tarfile
import zipfile

root, artifacts, out = sys.argv[1:4]
NAME = "document-privacy-studio"
CLI = "document-privacy-inspect"
NOTICES = "THIRD-PARTY-LICENSES.html"
TAR_MTIME = 0  # 1970-01-01T00:00:00Z
ZIP_DATE = (1980, 1, 1, 0, 0, 0)  # earliest date a zip entry can hold


def fail(message):
    sys.exit(f"error: {message}")


def read(path):
    try:
        with open(path, "rb") as f:
            return f.read()
    except OSError as e:
        fail(f"cannot read {path}: {e.strerror}")


def text_file(path):
    data = read(path)
    if b"\r\n" in data:
        fail(f"{path} has CRLF line endings; check out the repository with LF line endings")
    return data


# One version everywhere: Cargo.toml (workspace), package.json, package-lock.json, tauri.conf.json.
match = re.search(r'^\[workspace\.package\]\s*\nversion = "([^"]+)"', read(os.path.join(root, "Cargo.toml")).decode(), re.M)
if not match:
    fail("no [workspace.package] version in Cargo.toml")
version = match.group(1)
for path, keys in (
    ("package.json", ("version",)),
    ("package-lock.json", ("version",)),
    ("package-lock.json", ("packages", "", "version")),
    (os.path.join("src-tauri", "tauri.conf.json"), ("version",)),
):
    value = json.loads(read(os.path.join(root, path)))
    for key in keys:
        value = value[key]
    if value != version:
        fail(f"{path} has version {value!r}, Cargo.toml has {version!r}")


def is_elf_x86_64(data):
    return data[:4] == b"\x7fELF" and data[4] == 2 and struct.unpack_from("<H", data, 18)[0] == 0x3E


def is_macho_arm64(data):
    return data[:4] == b"\xcf\xfa\xed\xfe" and struct.unpack_from("<I", data, 4)[0] == 0x0100000C


def is_pe(data, machine=None):
    if data[:2] != b"MZ" or len(data) < 0x40:
        return False
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe:pe + 4] != b"PE\0\0":
        return False
    return machine is None or struct.unpack_from("<H", data, pe + 4)[0] == machine


def is_pe_x64(data):
    return is_pe(data, 0x8664)


def is_appimage_x86_64(data):
    return is_elf_x86_64(data) and data[8:11] == b"AI\x02"


def is_deb(data):
    return data.startswith(b"!<arch>\ndebian-binary")


def is_dmg(data):
    return len(data) > 512 and data[-512:-508] == b"koly"


def is_msi(data):
    return data[:8] == b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"


CLI_PLATFORMS = [
    # (asset suffix, binary name, format check, archive type)
    ("linux-x64", CLI, is_elf_x86_64, "tar.gz"),
    ("macos-arm64", CLI, is_macho_arm64, "tar.gz"),
    ("windows-x64", CLI + ".exe", is_pe_x64, "zip"),
]

APP_BUNDLES = [
    # (asset suffix, file name ending in the tauri build output, format check, release name ending)
    ("linux-x64", ".AppImage", is_appimage_x86_64, ".AppImage"),
    ("linux-x64", ".deb", is_deb, ".deb"),
    ("macos-arm64", ".dmg", is_dmg, ".dmg"),
    ("windows-x64", "-setup.exe", is_pe, "-setup.exe"),  # the NSIS installer stub is 32-bit
    ("windows-x64", ".msi", is_msi, ".msi"),
]

license_text = text_file(os.path.join(root, "LICENSE"))
readme = text_file(os.path.join(root, "README.md"))
notices_dir = os.path.join(artifacts, f"{NAME}-third-party-notices")
cli_notices = text_file(os.path.join(notices_dir, "cli", NOTICES))
app_notices = text_file(os.path.join(notices_dir, "app", NOTICES))
# Sections that scripts/third-party-notices.sh must have produced.
for notices, markers in (
    (cli_notices, (">zip 9.", ">quick-xml 0.", ">zlib-rs 0.", ">sha2 0.")),
    (app_notices, (">tauri 2.", ">wry 0.", ">zip 9.", ">option-ext 0.", "Mozilla Public License",
                   "@tauri-apps/api 2.")),
):
    for marker in markers:
        if marker.encode() not in notices:
            fail(f"{NOTICES} does not contain {marker!r}; regenerate it with scripts/third-party-notices.sh")


def write_tar_gz(path, entries):
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.USTAR_FORMAT) as tar:
        for arcname, data, mode in entries:
            info = tarfile.TarInfo(arcname)
            info.size = len(data)
            info.mode = mode
            info.mtime = TAR_MTIME
            info.uid = info.gid = 0
            info.uname = info.gname = ""
            tar.addfile(info, io.BytesIO(data))
    with open(path, "wb") as f:
        with gzip.GzipFile(filename="", mode="wb", fileobj=f, compresslevel=9, mtime=0) as gz:
            gz.write(raw.getvalue())


def write_zip(path, entries):
    with zipfile.ZipFile(path, "w") as zf:
        for arcname, data, mode in entries:
            info = zipfile.ZipInfo(arcname, date_time=ZIP_DATE)
            info.create_system = 3  # Unix, so external_attr carries the file mode
            info.external_attr = (0o100000 | mode) << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            zf.writestr(info, data, compresslevel=9)


if os.path.isdir(out) and os.listdir(out):
    fail(f"{out} is not empty")
os.makedirs(out, exist_ok=True)

written = []
prefix = f"{NAME}-cli-{version}"
for suffix, binary_name, check, kind in CLI_PLATFORMS:
    binary_path = os.path.join(artifacts, f"{NAME}-cli-{suffix}", binary_name)
    binary = read(binary_path)
    if not check(binary):
        fail(f"{binary_path} is not a {suffix} executable")
    entries = sorted([
        (f"{prefix}/{binary_name}", binary, 0o755),
        (f"{prefix}/LICENSE", license_text, 0o644),
        (f"{prefix}/README.md", readme, 0o644),
        (f"{prefix}/{NOTICES}", cli_notices, 0o644),
    ])
    archive = f"{prefix}-{suffix}.{kind}"
    (write_zip if kind == "zip" else write_tar_gz)(os.path.join(out, archive), entries)
    written.append(archive)
    print(f"{archive}:")
    for arcname, data, mode in entries:
        print(f"  {mode:o} {len(data):>10} {arcname}")

for suffix, ending, check, release_ending in APP_BUNDLES:
    directory = os.path.join(artifacts, f"{NAME}-app-{suffix}")
    if not os.path.isdir(directory):
        fail(f"{directory} not found")
    found = sorted(n for n in os.listdir(directory) if n.endswith(ending))
    if len(found) != 1:
        fail(f"{directory} must contain exactly one *{ending} file, found {found}")
    # Tauri names bundles "<productName>_<version>_<arch>...", for example
    # "Document Privacy Studio_0.1.0_x64-setup.exe".
    if f"_{version}_" not in found[0]:
        fail(f"{found[0]} is not version {version}")
    data = read(os.path.join(directory, found[0]))
    if not check(data):
        fail(f"{found[0]} is not a valid {ending} file")
    name = f"{NAME}-{version}-{suffix}{release_ending}"
    with open(os.path.join(out, name), "wb") as f:
        f.write(data)
    written.append(name)
    print(f"{name}: {len(data)} bytes, from {found[0]}")

lines = []
for name in sorted(written):
    digest = hashlib.sha256(read(os.path.join(out, name))).hexdigest()
    lines.append(f"{digest}  {name}\n")
with open(os.path.join(out, "SHA256SUMS"), "w", encoding="ascii", newline="\n") as f:
    f.writelines(lines)
print("SHA256SUMS:")
print("".join(lines), end="")
PY

cd "$out"
sha256sum --check --strict SHA256SUMS
