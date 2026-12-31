#!/usr/bin/env python3
"""Collects the license texts of the libraries and fonts in the apps, for the Licenses page.

    python3 tools/licenses/licenses.py          # writes crates/dm-ui/assets/licenses.txt
    python3 tools/licenses/licenses.py --check  # fails when that file is not up to date

It asks cargo which libraries each app links on each platform, and takes the license files from
their packages. A library that offers a choice of licenses is used under the first of CHOICE that
it offers. Most packages without a license file get the standard text with their authors.

The file is a list of parts, each a line of names, an empty line, and a text, with SEPARATOR
between the parts. It names no versions, so most dependency updates leave it as it is.
It needs Python 3.8 and cargo, and downloads the packages of all platforms.
"""

import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "crates/dm-ui/assets/licenses.txt"
SEPARATOR = "\n\n%%\n\n"
APPS = [
    ("dm-android", "aarch64-linux-android"), ("dm-android", "x86_64-linux-android"),
    ("dm-ios", "aarch64-apple-ios"),
    ("dm-desktop", "aarch64-apple-darwin"), ("dm-desktop", "x86_64-apple-darwin"),
    ("dm-desktop", "x86_64-pc-windows-msvc"), ("dm-desktop", "x86_64-unknown-linux-gnu"),
]
# The license files of the fonts in egui's epaint_default_fonts, and the names people know them by.
FONTS = {
    "Hack-Regular.txt": "Hack (font)", "OFL.txt": "Noto Emoji (font)", "UFL.txt": "Ubuntu Light (font)",
    "emoji-icon-font-mit-license.txt": "emoji-icon-font", "egui-icons.txt": "egui-icons (font)",
}
CHOICE = ["MIT", "MIT-0", "ISC", "Zlib", "BSD-2-Clause", "BSD-3-Clause", "BSL-1.0", "Apache-2.0"]
# Words that only the text of that license has. A file is recognized by them.
WORDS = {
    "MIT": "Permission is hereby granted, free of charge, to any person obtaining a copy",
    "ISC": "Permission to use, copy, modify, and/or distribute this software for any purpose",
    "Zlib": "This software is provided 'as-is', without any express or implied",
    "BSL-1.0": "Boost Software License - Version 1.0",
    "Apache-2.0": "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION",
    "Unlicense": "This is free and unencumbered software released into the public domain",
    "BSD": "Redistribution and use in source and binary forms, with or without",
    "CC0-1.0": "CC0 1.0 Universal",
    "GPL": "GNU GENERAL PUBLIC LICENSE",
}
MIT = """MIT License

Copyright (c) {authors}

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the "Software"), to deal in the Software without restriction,
including without limitation the rights to use, copy, modify, merge, publish, distribute,
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT
OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""


def flat(text):
    return re.sub(r"\s+", " ", text).strip()


def read(path):
    """A text without needless spaces, so that the same text from two packages is one part."""
    lines = path.read_text(encoding="utf-8", errors="replace").replace("\f", "").splitlines()
    return re.sub(r"\n{3,}", "\n\n", "\n".join(line.rstrip().expandtabs() for line in lines)).strip("\n")


def linked():
    """The packages of others that the apps link, without those that only build or test."""
    found = {}
    for app, target in APPS:
        data = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target], cwd=ROOT))
        packages = {p["id"]: p for p in data["packages"]}
        nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
        waiting, seen = [p["id"] for p in data["packages"] if p["name"] == app], set()
        while waiting:
            at = waiting.pop()
            if at in seen or "proc-macro" in packages[at]["targets"][0]["kind"]:
                continue
            seen.add(at)
            waiting += [d["pkg"] for d in nodes[at]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
        found.update({at: packages[at] for at in seen if packages[at]["source"]})
    return sorted(found.values(), key=lambda p: (p["name"], p["version"]))


def files_of(package):
    folder = Path(package["manifest_path"]).parent
    names = re.compile(r"(un)?licen[sc]e|copying|copyright|notice", re.IGNORECASE)
    return [read(p) for p in sorted(folder.iterdir()) if p.is_file() and names.match(p.name) and p.suffix != ".rs"]


def texts_of(package, spare):
    """The texts that go with this package. `spare` has texts of other packages, by license."""
    if package["name"] == "epaint_default_fonts":
        return [standard(package, "MIT", spare)]  # Its fonts are added by name.
    expression = (package["license"] or "").replace("/", " OR ")
    files = files_of(package)
    if "AND" in expression:
        if not files:
            raise SystemExit(f"{package['name']} has several licenses, but no license file")
        return files
    offered = [name.strip(" ()").split(" WITH ")[0] for name in expression.split(" OR ")]
    chosen = next((name for name in CHOICE if name in offered), offered[0])
    if not files:
        return [standard(package, chosen, spare)]
    if chosen in WORDS:
        matching = [text for text in files if WORDS[chosen] in flat(text)]
        # A file for each license: take the chosen one, with any notice.
        if matching and len(offered) > 1:
            return matching + [t for t in files if not any(words in flat(t) for words in WORDS.values())
                               and "copyright" in t.lower()]
        if chosen == "MIT" and not matching:
            return files + [standard(package, chosen, spare)]
    return files


def standard(package, name, spare):
    if name == "MIT":
        # Such as "the objc2 authors", for all packages of that repository.
        project = re.match(r"https://[^/]+/[^/]+/([^/]+?)(\.git)?(/|$)", package["repository"] or "")
        authors = ", ".join(re.sub(r"\s*<.*?>", "", a) for a in package["authors"])
        return MIT.format(authors=authors or f"the {project.group(1) if project else package['name']} authors")
    if name not in spare:
        raise SystemExit(f"{package['name']} has no license file, and there is no text for {name!r}")
    return spare[name]


def generate():
    packages = linked()
    spare = {}
    for package in packages:
        for text in files_of(package):
            for name, words in WORDS.items():
                # Only a text that names no one in particular fits another package.
                if words in flat(text) and name in ("Apache-2.0", "Unlicense", "BSL-1.0") and name not in spare:
                    spare[name] = text
    names, texts = defaultdict(list), {}
    def add(name, text):
        texts.setdefault(flat(text), text)
        if name not in names[flat(text)]:
            names[flat(text)].append(name)
    assets = OUTPUT.parent
    add("Phosphor Icons", read(assets / "PHOSPHOR-LICENSE.txt"))
    add("Groove MIDI Dataset", read(assets / "MAGENTA-CREDITS.txt"))
    add("Rust standard library", MIT.format(authors="The Rust Project Contributors"))
    for package in packages:
        if package["name"] == "epaint_default_fonts":
            files = {p.name: p for p in (Path(package["manifest_path"]).parent / "fonts").glob("*.txt")}
            if set(files) != set(FONTS):
                raise SystemExit(f"egui's fonts changed: update FONTS for {sorted(files)}")
            for name, path in files.items():
                add(FONTS[name], read(path))
        for text in texts_of(package, spare):
            add(package["name"], text)
    parts = sorted(names, key=lambda key: [name.lower() for name in names[key]])
    return SEPARATOR.join(", ".join(names[key]) + "\n\n" + texts[key] for key in parts) + "\n"


def main():
    result = generate()
    if "--check" not in sys.argv[1:]:
        OUTPUT.write_bytes(result.encode())
        print(f"{OUTPUT.relative_to(ROOT)}: {len(result.split(SEPARATOR))} texts, {len(result) // 1024} KB")
    elif not OUTPUT.exists() or OUTPUT.read_bytes() != result.encode():
        raise SystemExit(f"{OUTPUT.relative_to(ROOT)} is not up to date. Run: python3 tools/licenses/licenses.py")


if __name__ == "__main__":
    main()
