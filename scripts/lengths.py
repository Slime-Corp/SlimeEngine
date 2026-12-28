#!/usr/bin/env python3
"""Refuses a Rust file or a function that is too long, tests left out, so that code is cut before nobody can read it whole.

    scripts/lengths.py           check every file
    scripts/lengths.py --write   lower in scripts/lengths.txt what became shorter, take out what is short enough

Those too long when the check came are in scripts/lengths.txt, each with its length, which may only fall: a file listed that grows is
refused, and one that shrank has its line lowered, by `--write`, in the same change. `--write` never raises a length nor adds one. A
function that moves to another file, or a file renamed, has its line moved by hand, its length not raised: the review looks at any other
line raised or added, which nothing here can tell from a move.

A length bounds a size. It does not say that a cut is good: a file cut in two that must be read together is no shorter. Review does.
"""

import re
import subprocess
import sys
from itertools import zip_longest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LISTED = Path("scripts/lengths.txt")
MOST_OF_FILE = 1000
MOST_OF_FUNCTION = 100
# The files of tests: a list of cases, long without being hard to read.
TESTS = re.compile(r"(^|/)(tests?|benches)/|(^|/)(tests?|\w+_tests?)\.rs$")
TOKEN = re.compile(
    r"""(?P<comment>//[^\n]*)
      | (?P<block>/\*)
      | (?P<raw>\b[bc]?r(?P<hashes>\#*)"(?s:.*?)"(?P=hashes))
      | (?P<text>\b[bc]?"(?:[^"\\]|\\(?s:.))*"|"(?:[^"\\]|\\(?s:.))*")
      | (?P<char>'(?:[^'\\\n]|\\(?:u\{[^}]*\}|x..|.))')
      | (?P<test>\#\[cfg\((?:test\)|all\((?:[^()\]]*,\s*)?test\b[^\]]*)\])
      | (?P<fn>\bfn\s+(?P<name>\w+))
      | (?P<mark>[{}();\[\]])""",
    re.X,
)
BLOCK = re.compile(r"/\*|\*/")


def after_block(text, at):
    """Where the block comment that opens at `at` ends: Rust's nest."""
    depth = 0
    for mark in BLOCK.finditer(text, at):
        depth += 1 if mark.group() == "/*" else -1
        if depth == 0:
            return mark.end()
    return len(text)


def lengths(text):
    """The lines of `text` but its tests, and its functions, `(name, lines)` each, from `fn` to the last brace, without the tests'."""
    functions, tested = [], 0
    # What is open, `(brace, what it is, where it starts)`: a function's body, a test's item, or neither.
    opened = []
    # The function whose body, or the test's item whose start, is awaited; and how deep that is.
    function, test, depth = None, None, 0
    at = 0

    def line(place):
        return text.count("\n", 0, place) + 1

    while token := TOKEN.search(text, at):
        at = token.end()
        kind = token.lastgroup
        if token["block"]:
            at = after_block(text, token.start())
        elif token["test"]:
            if test is None and not any(what == "test" for what, _ in opened):
                test, depth = token.start(), len(opened)
        elif token["fn"]:
            function = (token["name"], token.start(), len(opened))
        elif kind == "mark":
            mark = token["mark"]
            if mark in "{([":
                what = None
                if mark == "{" and test is not None and len(opened) == depth:
                    what, test, function = ("test", test), None, None
                elif mark == "{" and function and len(opened) == function[2]:
                    what, function = ("function", function), None
                opened.append(what or ("", None))
            elif mark == ";":
                # A function without a body, a test's `use` or `mod`.
                if function and len(opened) == function[2]:
                    function = None
                if test is not None and len(opened) == depth:
                    tested += line(at) - line(test) + 1
                    test = None
            elif opened:
                what, start = opened.pop()
                if test is not None and len(opened) < depth:
                    # It was a field, or a case of an enumeration: too short to count.
                    test = None
                if what == "test":
                    tested += line(at) - line(start) + 1
                elif what == "function" and not any(what == "test" for what, _ in opened):
                    functions.append((start[0], line(at) - line(start[1]) + 1))
    return text.count("\n") - tested, functions


def too_long(root):
    """What is too long in the repository `root`: `{(path, function or ""): lines}`, a list for the functions of one name, the longest first."""
    listed = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "*.rs"],
                            cwd=root, capture_output=True, text=True)
    if listed.returncode:
        sys.exit(f"the repository's files are asked to Git, which says: {listed.stderr.strip()}")
    found = {}
    for path in filter(None, listed.stdout.split("\0")):
        if TESTS.search(path) or not (root / path).is_file():
            continue
        lines, functions = lengths((root / path).read_text(encoding="utf-8"))
        if lines > MOST_OF_FILE:
            found[path, ""] = [lines]
        for name, lines in functions:
            if lines > MOST_OF_FUNCTION:
                found.setdefault((path, name), []).append(lines)
    return {key: sorted(lines, reverse=True) for key, lines in found.items()}


def read(text):
    listed = {}
    for line in text.splitlines():
        if line and not line.startswith("#"):
            lines, path, *function = line.split()
            listed.setdefault((path, function[0] if function else ""), []).append(int(lines))
    return {key: sorted(lines, reverse=True) for key, lines in listed.items()}


def written(listed):
    head = [
        "# The Rust files and functions too long when scripts/lengths.py came, with their lengths in lines, which may only fall.",
        "# `scripts/lengths.py --write` lowers them. No line is added, but for one that follows what moved.",
    ]
    lines = [f"{one} {path} {name}".rstrip() for (path, name), each in sorted(listed.items()) for one in each]
    return "\n".join(head + lines) + "\n"


def named(path, function):
    return f"the function `{function}` of {path}" if function else path


def problems(found, listed):
    for key in sorted(found.keys() | listed.keys()):
        most = MOST_OF_FUNCTION if key[1] else MOST_OF_FILE
        for lines, before in zip_longest(found.get(key, []), listed.get(key, []), fillvalue=0):
            if not before:
                yield f"{named(*key)} has {lines} lines, tests left out, more than {most}: cut it by responsibility"
            elif lines > before:
                yield f"{named(*key)} grew from {before} to {lines} lines, and is too long already: put what is new elsewhere, or cut it"
            elif lines < before:
                yield f"{named(*key)} is shorter than {LISTED} says, {before} lines: run scripts/lengths.py --write"


def main():
    found = too_long(ROOT)
    listed = read((ROOT / LISTED).read_text(encoding="utf-8"))
    if sys.argv[1:] == ["--write"]:
        kept = {key: [min(pair) for pair in zip(lines, found[key])] for key, lines in listed.items() if key in found}
        (ROOT / LISTED).write_text(written(kept), encoding="utf-8")
        listed = kept
    elif sys.argv[1:]:
        sys.exit(__doc__)
    said = list(problems(found, listed))
    if said:
        sys.exit("\n".join(said))


if __name__ == "__main__":
    main()
