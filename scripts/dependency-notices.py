"""Collect the license texts shipped by the locked Linux dependencies."""

import json
import shutil
import subprocess
import sys
from pathlib import Path

destination = Path(sys.argv[1])
metadata = subprocess.check_output([
    "cargo", "metadata", "--locked", "--format-version", "1",
    "--filter-platform", "aarch64-unknown-linux-gnu",
])
for package in json.loads(metadata)["packages"]:
    if not package["source"]:
        continue
    crate = Path(package["manifest_path"]).parent
    notices = [
        path for path in crate.iterdir()
        if path.is_file() and path.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE"))
    ]
    if package["license_file"]:
        notices.append(crate / package["license_file"])
    for path in notices:
        target = destination / f"{package['name']}-{package['version']}"
        target.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, target / path.name)
