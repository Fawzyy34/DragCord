"""Package a native Windows x64 build and its corresponding GPL source."""

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tomllib
import uuid
import zipfile

from release_package import ROOT, dependency_notices, digest, zip_directory


def git(*arguments):
    return subprocess.check_output(["git", *arguments], cwd=ROOT, text=True).strip()


def require_amd64(executable):
    with executable.open("rb") as stream:
        header = stream.read(64)
        if len(header) != 64 or header[:2] != b"MZ":
            raise SystemExit("Expected a PE executable")
        stream.seek(struct.unpack_from("<I", header, 60)[0])
        if stream.read(6) != b"PE\0\0\x64\x86":
            raise SystemExit("Expected a Windows x64 executable")


def production_dependencies():
    """Use the built graph so offline packaging needs no test-only crates."""
    tree = subprocess.check_output(
        ["cargo", "tree", "--locked", "--target", "x86_64-pc-windows-msvc",
         "-p", "dragcord", "--edges", "normal,build", "--prefix", "none",
         "--format", "{p}|{l}|{r}"], cwd=ROOT, text=True,
    )
    with (ROOT / "Cargo.lock").open("rb") as manifest:
        lock = tomllib.load(manifest)["package"]
    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    packages = {}
    for row in tree.splitlines():
        package, license_name, repository = row.split("|", 2)
        package = package.removesuffix(" (*)").replace(" (proc-macro)", "")
        match = re.fullmatch(r"([^ ]+) v([^ ]+)(?: \((.+)\))?", package)
        if match is None:
            raise SystemExit(f"Unexpected cargo tree entry: {package}")
        name, version, location = match.groups()
        if name == "dragcord":
            continue
        key = (name, version, location)
        if key in packages:
            continue
        source = next(
            (item.get("source") for item in lock if (item["name"], item["version"]) == (name, version)),
            None,
        )
        if location and (Path(location) / "Cargo.toml").is_file():
            candidates = [Path(location) / "Cargo.toml"]
        elif source and source.startswith("git+"):
            revision = source.rsplit("#", 1)[-1][:7]
            candidates = []
            for checkout in (cargo / "git/checkouts").glob(f"*/{revision}*"):
                for manifest_path in checkout.rglob("Cargo.toml"):
                    with manifest_path.open("rb") as manifest:
                        item = tomllib.load(manifest).get("package", {})
                    if item.get("name") == name:
                        candidates.append(manifest_path)
        else:
            candidates = list((cargo / "registry/src").glob(f"*/{name}-{version}/Cargo.toml"))
        if len(candidates) != 1:
            raise SystemExit(f"Cannot identify one manifest for {name} {version}")
        packages[key] = {
            "name": name, "version": version, "source": source,
            "license": license_name or None, "repository": repository or None,
            "manifest_path": str(candidates[0]),
        }
    return {"packages": list(packages.values())}


def supplemental_notices(notices, folder):
    source = ROOT / "packaging/windows/enhanced-licenses"
    index = json.loads((source / "index.json").read_text(encoding="utf-8"))
    destination = folder / "licenses/enhanced"
    destination.mkdir()
    for dependency in notices:
        key = f"{dependency['name']}@{dependency['version']}"
        extra = index.get(key)
        if dependency["license_files"] or extra is None:
            continue
        for name in extra["license_files"]:
            path = destination / name
            if not path.exists():
                shutil.copy2(source / name, path)
            dependency["license_files"].append(path.relative_to(folder).as_posix())
        dependency["license_sources"] = extra["sources"]
        dependency["license_text_from"] = extra["license_text_from"]
    missing = [entry["name"] for entry in notices if not entry["license_files"]]
    if missing:
        raise SystemExit("Missing dependency license material: " + ", ".join(missing))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--iscc", required=True, type=Path)
    args = parser.parse_args()
    executable = args.exe.resolve()
    require_amd64(executable)
    if git("status", "--porcelain"):
        raise SystemExit("Commit the source before exporting the release")
    commit = git("rev-parse", "HEAD")
    metadata = production_dependencies()
    with (ROOT / "Cargo.toml").open("rb") as manifest:
        version = tomllib.load(manifest)["package"]["version"]
    binary = executable.read_bytes().lower()
    for home in (str(Path.home()), Path.home().as_posix()):
        if any(home.lower().encode(encoding) in binary for encoding in ("utf-8", "utf-16-le")):
            raise SystemExit("The executable contains a local home path. Rebuild with path remapping.")
    del binary
    reported = subprocess.check_output([str(executable), "--version"], cwd=ROOT).decode("utf-8").strip()
    if not reported.startswith(f"DragCord v{version} ") or commit[:8] not in reported:
        raise SystemExit("The executable does not identify this source checkout")

    args.output = args.output.resolve()
    args.output.mkdir(parents=True, exist_ok=True)
    base = f"DragCord-{version}"
    exe_name = "DragCord.exe"
    source = args.output / f"{base}-source.zip"
    portable = args.output / f"{base}-windows-x64-portable.zip"
    setup = args.output / f"{base}-windows-x64-setup.exe"
    license_root = Path(os.environ["LK_CUSTOM_WEBRTC"])
    work = args.output / (".yfe-" + uuid.uuid4().hex)
    work.mkdir()
    try:
        source_zip = work / source.name
        git("archive", "--format=zip", f"--prefix={base}-source/",
            f"--output={source_zip}", commit)
        folder = work / f"{base}-windows-x64"
        folder.mkdir()
        shutil.copy2(executable, folder / exe_name)
        shutil.copy2(ROOT / "LICENSE", folder / "LICENSE.txt")
        shutil.copy2(ROOT / "docs/enhanced-windows.md", folder / "README.md")
        shutil.copy2(ROOT / "docs/enhanced-native-source.md", folder / "NATIVE-SOURCE.md")
        shutil.copy2(ROOT / "docs/dragcord-release.md", folder / "CHANGELOG.md")
        (folder / "DragCord-low-memory.cmd").write_text(
            '@echo off\nsetlocal\nset YAPFAST_LOW_MEMORY_GIFS=1\nstart "" "%~dp0DragCord.exe" %*\n',
            encoding="utf-8", newline="\r\n",
        )
        (folder / "SOURCE.txt").write_text(
            f"DragCord {version}\nCommit: {commit}\n"
            f"Corresponding source: {source.name}\nSHA-256: {digest(source_zip)}\n",
            encoding="utf-8",
        )
        notices = dependency_notices(metadata, folder, folder / "licenses", license_root)
        supplemental_notices(notices, folder)
        (folder / "THIRD-PARTY.json").write_text(json.dumps(notices, indent=2) + "\n", encoding="utf-8")
        build = {
            "version": version,
            "commit": commit,
            "upstream_tag": "v0.5.0",
            "upstream_commit": "f899b4698a8dfddccde84b150590f49b088ce3f7",
            "target": "x86_64-pc-windows-msvc",
            "cargo_profile": "release",
            "rustc": subprocess.check_output(["rustc", "--version"], cwd=ROOT, text=True).strip(),
            "executable_sha256": digest(executable),
            "source_archive_sha256": digest(source_zip),
            "cargo_lock_sha256": digest(ROOT / "Cargo.lock"),
            "webrtc_library_sha256": digest(license_root / "lib/webrtc.lib"),
        }
        (folder / "BUILD.json").write_text(json.dumps(build, indent=2) + "\n", encoding="utf-8")
        (folder / "dragcord.portable").touch()
        subprocess.run([
            str(args.iscc.resolve()), "/Qp", f"/O{work}", f"/DAppVersion={version}",
            f"/DVersionNumber={version.split('-', 1)[0]}.0", f"/DSourceDir={folder}",
            str(ROOT / "packaging/windows/dragcord.iss"),
        ], cwd=ROOT, check=True)
        built_setup = work / setup.name
        if not built_setup.is_file():
            raise SystemExit("Inno Setup produced no installer")
        portable_zip = work / portable.name
        zip_directory(folder, portable_zip)
        for archive in (source_zip, portable_zip):
            with zipfile.ZipFile(archive) as opened:
                if opened.testzip() is not None:
                    raise SystemExit(f"Invalid archive: {archive.name}")
        source_zip.replace(source)
        portable_zip.replace(portable)
        built_setup.replace(setup)
    finally:
        shutil.rmtree(work)
    (args.output / "SHA256SUMS.txt").write_text(
        "".join(f"{digest(path)}  {path.name}\n" for path in (setup, portable, source)),
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
