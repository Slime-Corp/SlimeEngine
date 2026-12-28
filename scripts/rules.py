#!/usr/bin/env python3
"""Checks the pages of rules, docs/rules/**/*.md but its README, against the repository, and the length of what every session reads.

A page opens with its title, then says which files it concerns:

    # When the engine draws

    Concerns: `crates/app/src/windowed.rs`, `crates/gpu`

Its rules are the items `- **Name.** ...`; those under `## Not built yet` name what does not exist yet.
Refused: a page of another form or too long, and a rule in force that cites a path or a name that no
file of the repository holds any more. It cannot tell that a rule is true: the review does.

    scripts/rules.py             check every page
    scripts/rules.py <path>...   list the pages that concern these files
"""

import fnmatch
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MOST_WORDS = 1200
# What every session reads: the file, the most it may hold, of what.
SHORT = [("AGENTS.md", 120, "lines"), ("docs/PLAN.md", 1500, "words")]
CODE = re.compile(r"`([^`\n]+)`")
# A name that only code gives: `Surface::has_room`, `MAX_WAITS`, `has_room()`, `DrawList`.
NAME = re.compile(r"^(?:\w+(?:::|\.))*(\w+)(?:\(\))?$")
CODE_LIKE = re.compile(r"_|::|\(\)|[a-z][A-Z]")
PATH_LIKE = re.compile(r"^(?![~$/])[\w.@-]+(?:/[\w.@*-]+)+/?$")


def tracked(root):
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        cwd=root, capture_output=True, text=True,
    )
    if listed.returncode:
        sys.exit(f"the repository's files are asked to Git, which says: {listed.stderr.strip()}")
    return [name for name in listed.stdout.split("\0") if name and (root / name).is_file()]


def words_of(root, files):
    """Every word of the repository's files, Markdown left out: a name that documents alone hold is gone."""
    words = set()
    for name in files:
        if not name.endswith(".md"):
            words.update(re.findall(r"\w+", (root / name).read_text(encoding="utf-8", errors="ignore")))
            words.update(re.findall(r"\w+", name))
    return words


def is_path(cited, files):
    """Whether what a rule cites names a file here: `play/time`, a request of a protocol, does not."""
    first = cited.split("/")[0] + "/"
    return bool(PATH_LIKE.match(cited)) and any(name.startswith(first) for name in files)


def exists(path, files):
    path = path.rstrip("/")
    if "*" in path:
        pattern = re.compile(re.escape(path).replace(r"\*", "[^/]*") + r"(/|$)")
        return any(pattern.match(name) for name in files)
    return any(name == path or name.startswith(path + "/") for name in files)


def concerned(text):
    line = re.search(r"^Concerns: (.+(?:\n(?!\n).+)*)", text, re.MULTILINE)
    return CODE.findall(line.group(1)) if line else []


def problems_of(text, files, words):
    problems = []
    if not re.match(r"# .+\n", text):
        problems.append("its first line is not a title")
    paths = concerned(text)
    if not paths:
        problems.append("no line `Concerns:` with the files it is about, between backticks")
    problems += [f"it concerns `{path}`, which does not exist" for path in paths if not exists(path, files)]
    in_force = re.split(r"^## Not built yet$", text, flags=re.MULTILINE)[0]
    if "\n- **" not in text:
        problems.append("it holds no rule, `- **Name.** ...`")
    for cited in dict.fromkeys(CODE.findall(in_force)):
        name = NAME.match(cited)
        # A command: the script that it runs.
        cited = cited.split()[0] if cited.strip() else cited
        if is_path(cited, files):
            if cited not in paths and not exists(cited, files):
                problems.append(f"`{cited}` does not exist: correct the rule, or move it under `## Not built yet`")
        elif name and CODE_LIKE.search(cited) and name.group(1) not in words:
            problems.append(f"nothing is named `{cited}` any more: correct the rule, or move it under `## Not built yet`")
    # What a reader reads: neither the targets of links, nor the ADRs cited, nor the files concerned.
    read = re.sub(r"^Concerns: .+(?:\n(?!\n).+)*", "", re.sub(r"\]\([^)]*\)", "]", text), flags=re.MULTILINE)
    count = len(re.sub(r"\(?\[ADR-\d+\][,)]?", "", read).split())
    if count > MOST_WORDS:
        problems.append(f"{count} words, more than {MOST_WORDS}: cut it by question")
    return problems


def too_long(root):
    problems = []
    for name, most, unit in SHORT:
        if (root / name).is_file():
            text = (root / name).read_text(encoding="utf-8")
            count = len(text.splitlines() if unit == "lines" else text.split())
            if count > most:
                problems.append(f"{name}: {count} {unit}, more than {most}: every session reads it, so cut it")
    return problems


def pages(root):
    rules = root / "docs" / "rules"
    return sorted(page for page in rules.rglob("*.md") if page != rules / "README.md")


def meet(concerned, asked):
    """Whether one of two paths is the other or a folder above it, a star in `concerned` standing for one name or a part of it."""
    pairs = zip(concerned.split("/"), asked.split("/"))
    return all(fnmatch.fnmatchcase(name, pattern) for pattern, name in pairs)


def from_root(root, path):
    """The path `path`, whole or from the repository's root, as a page writes it."""
    return Path(os.path.relpath(os.path.join(root, path), root)).as_posix()


def concerning(root, asked):
    """The pages that name one of these paths, a folder above it or a file below it."""
    asked = [from_root(root, path) for path in asked]
    found = []
    for page in pages(root):
        for path in concerned(page.read_text(encoding="utf-8")):
            if any(meet(path.rstrip("/"), one) for one in asked):
                found.append(page.relative_to(root).as_posix())
                break
    return found


def main():
    if sys.argv[1:]:
        print("\n".join(concerning(ROOT, sys.argv[1:])) or "no page concerns them")
        return
    files = tracked(ROOT)
    words = words_of(ROOT, files)
    failed = False
    for problem in too_long(ROOT):
        print(problem, file=sys.stderr)
        failed = True
    for page in pages(ROOT):
        for problem in problems_of(page.read_text(encoding="utf-8"), files, words):
            print(f"{page.relative_to(ROOT)}: {problem}", file=sys.stderr)
            failed = True
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
