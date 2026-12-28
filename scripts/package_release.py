"""Package a CI-built executable and its corresponding source (stdlib only).

Input source_dir is an exported Git commit plus the exact Cargo-vendored
dependencies and relative Cargo source configuration. Do not package working
tree secrets, build caches or locally installed game files.
"""
from __future__ import annotations

import argparse
import hashlib
import re
import shutil
import tempfile
import tomllib
import zipfile
from pathlib import Path

DOCS = ("LICENSE", "README.md", "README.en.md", "CHANGELOG.md", "RELEASE_NOTES.md", "SECURITY.md")
LEGAL_WORDS = ("license", "licenses", "licence", "licences", "copying", "copyright", "notice", "authors", "unlicense", "ofl")
SKIP_SUFFIXES = {".rs", ".c", ".cpp", ".h", ".hpp", ".o", ".obj", ".exe", ".dll", ".lib"}


def is_legal_file(path: Path, root: Path) -> bool:
    relative = path.relative_to(root)
    parts = [part.casefold() for part in relative.parts]
    if path.suffix.casefold() in SKIP_SUFFIXES:
        return False
    return any(
        part == word or part.startswith(word + ".") or part.startswith(word + "-") or part.startswith(word + "_")
        for part in parts
        for word in LEGAL_WORDS
    )


def copy_notices(source: Path, destination: Path) -> None:
    """Preserve supplied dependency notices, including nested asset licenses.

    The source ZIP separately retains every vendored file. The notice index
    declares what each upstream manifest reports, not a new license assignment.
    """
    destination.mkdir(parents=True, exist_ok=True)
    index = ["# Third-party license notices", "",
             "The following license declarations and notice files come from the vendored Cargo packages.",
             "This includes build-only and other-platform packages, not only libraries linked into the Windows executable.",
             "See the accompanying source ZIP for each complete upstream package and its original notices.", ""]
    manifests = sorted((source / "vendor").glob("*/Cargo.toml"))
    if not manifests:
        raise ValueError("No vendored Cargo package manifests found")
    for manifest in manifests:
        root = manifest.parent
        package = tomllib.loads(manifest.read_text(encoding="utf-8"))["package"]
        identity = f'{package["name"]} {package["version"]}'
        index.extend([f"## {identity}", "", f'Upstream license declaration: {package.get("license", "see upstream license file")}', ""])
        files = {path for path in root.rglob("*") if path.is_file() and is_legal_file(path, root)}
        declared = package.get("license-file")
        if declared:
            named = (root / declared).resolve()
            if not named.is_relative_to(root.resolve()) or not named.is_file():
                raise ValueError(f"Missing or external license file for {identity}: {declared}")
            files.add(named)
        # Normalize paths before relative_to; explicit manifest license paths
        # may be absolute after validation above.
        relative_files = sorted({x.resolve().relative_to(root.resolve()) for x in files})
        for relative in relative_files:
            src = root / relative
            dest = destination / root.name / relative
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dest)
            index.append(f"- `{(Path(root.name) / relative).as_posix()}`")
        if not relative_files:
            index.append("- No standalone notice file collected; consult the full package source and manifest.")
        index.append("")
    (destination / "README.md").write_text("\n".join(index) + "\n", encoding="utf-8")


def archive_tree(root: Path, archive: Path) -> None:
    # pathlib includes .cargo/config.toml and vendored .cargo-checksum.json.
    # Do not follow symbolic links to files outside the staged export.
    # Vendored files can have timestamps outside ZIP's supported 1980–2107
    # range. Clamp only the ZIP metadata without modifying staged files.
    with zipfile.ZipFile(
        archive, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6,
        strict_timestamps=False,
    ) as z:
        for path in sorted(root.rglob("*")):
            if path.is_symlink():
                raise ValueError(f"Unexpected symlink in stage: {path}")
            if path.is_file():
                z.write(path, path.relative_to(root).as_posix())
    with zipfile.ZipFile(archive) as z:
        failed = z.testzip()
        if failed:
            raise ValueError(f"Invalid archive entry: {failed}")


def require_entries(archive: Path, entries: set[str]) -> None:
    with zipfile.ZipFile(archive) as z:
        missing = entries - set(z.namelist())
    if missing:
        raise ValueError(f"{archive.name}: missing {sorted(missing)}")


def sha256(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def package(source: Path, executable: Path, out: Path, version: str) -> None:
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.+-]+)?", version):
        raise ValueError(f"Invalid package version: {version}")
    for name in (*DOCS, "Cargo.toml", "Cargo.lock", "build.rs", ".cargo/config.toml", "assets/resonance.png"):
        if not (source / name).is_file():
            raise ValueError(f"Missing from source export: {name}")
    if not executable.is_file():
        raise ValueError("Missing compiled executable")
    source_manifest = tomllib.loads((source / "Cargo.toml").read_text(encoding="utf-8"))
    if source_manifest["package"]["version"] != version:
        raise ValueError("Package version differs from source manifest")
    if source_manifest["package"]["license"] != "GPL-3.0-only":
        raise ValueError("Unexpected project license")
    if (source / "RELEASE_NOTES.md").read_text(encoding="utf-8").splitlines()[:1] != [f"## Resonance Trainer v{version}"]:
        raise ValueError("Release notes version does not match package version")
    manifests = list((source / "vendor").glob("*/Cargo.toml"))
    if not manifests or any(not (m.parent / ".cargo-checksum.json").is_file() for m in manifests):
        raise ValueError("Vendored package checksums are missing")
    out.mkdir(parents=True, exist_ok=True)
    name = f"ResonanceTrainer-v{version}"
    windows_zip = out / f"{name}-windows-x64.zip"
    source_zip = out / f"{name}-source.zip"
    with tempfile.TemporaryDirectory(prefix="resonance-distribution-") as tmp:
        stage = Path(tmp)
        shutil.copyfile(executable, stage / "ResonanceTrainer.exe")
        for doc in DOCS:
            shutil.copyfile(source / doc, stage / doc)
        (stage / "assets").mkdir()
        shutil.copyfile(source / "assets/resonance.png", stage / "assets/resonance.png")
        copy_notices(source, stage / "THIRD_PARTY_LICENSES")
        (stage / "SOURCE.txt").write_text(
            f"Corresponding source: {source_zip.name}\n"
            f"Download alongside this archive: https://github.com/valtanders/ResonanceTrainer/releases/tag/v{version}\n"
            f"Tagged project source: https://github.com/valtanders/ResonanceTrainer/tree/v{version}\n"
            "See the source archive's README for offline build instructions.\n",
            encoding="utf-8",
        )
        archive_tree(stage, windows_zip)
    archive_tree(source, source_zip)
    require_entries(windows_zip, {"ResonanceTrainer.exe", *DOCS, "SOURCE.txt", "assets/resonance.png", "THIRD_PARTY_LICENSES/README.md"})
    require_entries(source_zip, {"Cargo.toml", "Cargo.lock", "LICENSE", "build.rs", ".cargo/config.toml", "RELEASE_NOTES.md"})
    with zipfile.ZipFile(source_zip) as z:
        if not any(n.startswith("vendor/") and n.endswith("/.cargo-checksum.json") for n in z.namelist()):
            raise ValueError("Vendored package checksums missing from source ZIP")
    checksum = "\n".join(f"{sha256(p)}  {p.name}" for p in (windows_zip, source_zip)) + "\n"
    (out / "SHA256SUMS.txt").write_bytes(checksum.encode("ascii"))
    shutil.copyfile(source / "RELEASE_NOTES.md", out / "RELEASE_NOTES.md")
    print(checksum, end="")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--source-dir", required=True, type=Path)
    parser.add_argument("--executable", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--version", required=True)
    args = parser.parse_args()
    package(args.source_dir.resolve(), args.executable.resolve(), args.output.resolve(), args.version)


if __name__ == "__main__":
    main()
