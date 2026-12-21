"""Read local Rust source for candidate locations. Never invoke Cargo or a build."""
import os
from pathlib import Path
import re
import tomllib


def project_hints(root, rows):
    root = root.resolve(strict=True)
    manifest = root / "Cargo.toml"
    if not manifest.is_file() or manifest.is_symlink():
        raise ValueError("Expected a project directory with a regular Cargo.toml")
    lock = root / "Cargo.lock"
    packages = {}
    if lock.is_file() and not lock.is_symlink():
        with lock.open("rb") as stream:
            for package in tomllib.load(stream).get("package", []):
                packages.setdefault(package["name"], set()).add(package["version"])

    signals = {key for row in rows for key in row["signals"] if key != "Cargo.toml"}
    matches = {key: [] for key in signals}
    matches["Cargo.toml"] = [{"file": "Cargo.toml", "line": 1, "signal": "Cargo.toml"}]
    pattern = re.compile("|".join(re.escape(s) for s in sorted(signals, key=lambda s: (-len(s), s))))

    def fail(error):
        raise error

    for directory, dirs, names in os.walk(root, onerror=fail):
        dirs[:] = sorted(d for d in dirs if not d.startswith(".") and d not in
                         {"target", "vendor", "node_modules"} and not (Path(directory) / d).is_symlink())
        for name in sorted(names):
            if not name.endswith(".rs") or name.startswith("."):
                continue
            file = Path(directory) / name
            if file.is_symlink() or not file.is_file():
                continue
            with file.open(encoding="utf8", errors="replace") as stream:
                for number, text in enumerate(stream, 1):
                    if text.lstrip().startswith("//"):
                        continue
                    for key in sorted(set(pattern.findall(text))):
                        if len(matches[key]) < 3:
                            matches[key].append(dict(file=file.relative_to(root).as_posix(),
                                                     line=number, signal=key))
    found = []
    for row in rows:
        locations = [loc for key in row["signals"] for loc in matches[key]]
        versions = {crate: sorted(packages[crate]) for crate in row["crates"] if crate in packages}
        if locations or versions:
            found.append(dict(row, locations=locations, locked_versions=versions))
    return sorted(found, key=lambda r: (not r["locations"], not r["locked_versions"], r["operation"]))
