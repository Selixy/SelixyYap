"""What scripts/package-windows.py and scripts/package-linux.py share: the
source snapshot each release carries, and the dependencies' licenses and
notices each package holds."""
import hashlib
import os
import shutil
import subprocess
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE_FILES = ("Cargo.toml", "Cargo.lock", "build.rs", "rust-toolchain.toml", "README.md", "LICENSE", ".gitignore")
SOURCE_DIRECTORIES = (".cargo", "src", "ui", "translations", "packaging", "crates", "scripts", "nix", "vendor", "testing", "docs")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def zip_directory(source, destination, modes=None):
    """Zips source; modes, by relative path, replaces the files' own, which
    Windows doesn't keep, so the source snapshot is the same zipped anywhere."""
    # Nix inputs use an epoch timestamp, which predates ZIP's 1980 minimum.
    with zipfile.ZipFile(destination, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6, strict_timestamps=False) as archive:
        for path in sorted(source.rglob("*"), key=lambda path: path.relative_to(source).as_posix()):
            if path.is_file():
                relative = path.relative_to(source).as_posix()
                info = zipfile.ZipInfo.from_file(path, source.name + "/" + relative, strict_timestamps=False)
                if modes is not None:
                    info.create_system = 3
                    info.external_attr = modes[relative] << 16
                info.compress_type = zipfile.ZIP_DEFLATED
                with path.open("rb") as stream:
                    archive.writestr(info, stream.read(), compresslevel=6)


def license_file(path):
    name = path.name.upper()
    # FTL.TXT is the FreeType License, which FreeType's LICENSE.TXT only names.
    return path.is_file() and (name.startswith(("LICENSE", "COPYING", "NOTICE", "OFL")) or name == "FTL.TXT")


def names_home(contents):
    """Whether a binary names this machine's home folder, as Rust's panic
    messages and C's asserts do when built without scripts/release-env."""
    return any(str(Path.home()).encode(encoding) in contents for encoding in ("utf-8", "utf-16-le"))


def source_snapshot(base, temporary, destination):
    """Zips the repository's tracked source to destination."""
    source = temporary / f"{base}-source"
    source.mkdir()
    # Only what the repository tracks: the folders also hold private,
    # ignored material.
    listing = subprocess.check_output(["git", "ls-files", "-s", "-z", "--", *SOURCE_FILES, *SOURCE_DIRECTORIES],
                                      cwd=ROOT, timeout=30).decode().split("\0")
    modes = {line.split("\t", 1)[1]: int(line.split()[0], 8) for line in listing if line}
    for name in modes:
        (source / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / name, source / name)
    # Every file takes the commit's time, so two builds of one commit, such as
    # a nightly's Linux and Windows jobs, zip the same snapshot.
    committed = int(subprocess.check_output(["git", "log", "-1", "--format=%ct"], cwd=ROOT, timeout=30))
    for path in source.rglob("*"):
        os.utime(path, (committed, committed), follow_symlinks=os.utime not in os.supports_follow_symlinks)
    zip_directory(source, destination, modes)


def dependency_notices(metadata, package, licenses, webrtc):
    """Copies each crate's and libwebrtc's licenses and notices into licenses,
    and returns the crates' entries for THIRD-PARTY.json, with paths relative
    to package."""
    dependencies = []
    licenses.mkdir()
    font_notices = licenses / "fonts"
    font_notices.mkdir()
    for path in sorted((ROOT / "crates/common/assets/fonts").iterdir()):
        if license_file(path) or path.name == "README.md":
            shutil.copy2(path, font_notices / path.name)
    shutil.copy2(ROOT / "src/LICENSE-emojibase.txt", licenses / "LICENSE-emojibase.txt")
    for item in sorted(metadata["packages"], key=lambda value: (value["name"], value["version"])):
        if item["name"] == "selixyyap":
            continue
        directory = Path(item["manifest_path"]).parent
        target = licenses / (item["name"] + "-" + item["version"])
        files = set()
        for parent in (directory, directory.parent, directory.parent.parent):
            files.update(path for path in parent.iterdir() if license_file(path))
        files.update(path for path in directory.rglob("*") if license_file(path))
        copied = []
        for index, path in enumerate(sorted(files)):
            target.mkdir(exist_ok=True)
            name = f"{index}-{path.name}"
            shutil.copy2(path, target / name)
            copied.append((target / name).relative_to(package).as_posix())
        dependencies.append({
            "name": item["name"], "version": item["version"], "license": item["license"],
            "source": item["source"], "repository": item["repository"], "license_files": copied,
        })
    shutil.copy2(webrtc / "LICENSE.md", licenses / "libwebrtc-LICENSE.md")
    # Twemoji's pictures, which the picker's and reactions' emoji are drawn from:
    # CC-BY 4.0, which asks for the attribution its README.selixyyap.md carries.
    twemoji = ROOT / "vendor" / "twemoji"
    twemoji_licenses = []
    for name in ["LICENSE-GRAPHICS", "LICENSE", "README.md", "README.selixyyap.md"]:
        target = licenses / ("twemoji-" + name)
        shutil.copy2(twemoji / name, target)
        twemoji_licenses.append(target.relative_to(package).as_posix())
    dependencies.append({
        "name": "twemoji",
        "version": (twemoji / "REVISION").read_text().strip(),
        "license": "CC-BY-4.0",
        "source": "https://github.com/discord/twemoji",
        "repository": "https://github.com/discord/twemoji",
        "license_files": twemoji_licenses,
    })
    # Some crates ship a license only their owner may read (fnv's are 0600),
    # and the AppImage's files all belong to root.
    for path in licenses.rglob("*"):
        if path.is_file():
            path.chmod(0o644)
    return dependencies
