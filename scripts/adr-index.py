#!/usr/bin/env python3
"""Writes, or checks, the index of docs/adr/README.md from the ADRs, and that of docs/rules/README.md from its pages.

Each ADR's title is its heading; its status in the index is read from the `Status` lines. A
relation between two ADRs, one amending or superseding the other, whole or in part, counts when
either one's status names it: the oldest ADRs wrote it on one side alone. An ADR superseded in part
stays in force for the rest. The check refuses a status that names an ADR
that does not exist, and, from ADR-0280 on, a supersession that both sides do not name.

A page of docs/rules/ holds the rules in force on a topic, each with the ADR that decided it. The check
refuses a page that is not of the form its README gives, one that cites an ADR superseded whole, and an ADR
in force that no page cites and that the README does not list as holding no rule
(docs/adr/0410-the-rules-in-force-on-pages-the-reasons-in-the-adrs.md).

    scripts/adr-index.py           check that both indexes are the ones the ADRs and the pages give
    scripts/adr-index.py --write   write them
"""

import re
import sys
from pathlib import Path

ADR_DIRECTORY = Path(__file__).resolve().parent.parent / "docs" / "adr"
README = ADR_DIRECTORY / "README.md"
INDEX_HEADER = "| ADR | Title | Rules | Status |\n|---|---|---|---|\n"
RULES_DIRECTORY = ADR_DIRECTORY.parent / "rules"
RULES_README = RULES_DIRECTORY / "README.md"
RULES_INDEX_START = "<!-- index: written by scripts/adr-index.py --write -->\n"
RULES_INDEX_END = "<!-- end of the index -->\n"
RULES_WITHOUT = "## Decisions without a rule"
SIDES = {"engine": "The engine", "uwui": "uwui"}
# A page's sections: the first is always there.
RULES_SECTIONS = ["In force", "Decided, not built", "See also"]
PAGE_WORDS = 1200
# The first ADR whose supersessions both sides must name.
BOTH_SIDES_FROM = 280

LINK = re.compile(r"\[(?:ADR-)?(\d{4})\]\([^)]*\)")
# A link to an ADR, once made a token: so that a date's year is not read as one.
TOKEN = re.compile(r"⟦(\d{4})⟧")
# The words that start a list of ADRs in a status, longest first: "amended by" before "amended".
RELATION_WORDS = [
    ("superseded in part by", "superseded_in_part_by"),
    ("supersedes in part", "supersedes_in_part"),
    ("superseded by", "superseded_by"),
    ("supersedes", "supersedes"),
    ("amended by", "amended_by"),
    ("it amended", "amends"),
    ("amended", "amended_by"),
    ("amends", "amends"),
]
RELATIONS = [
    "superseded_by",
    "supersedes",
    "superseded_in_part_by",
    "supersedes_in_part",
    "amends",
    "amended_by",
]
OPPOSITE = {
    "amends": "amended_by",
    "amended_by": "amends",
    "supersedes": "superseded_by",
    "superseded_by": "supersedes",
    "supersedes_in_part": "superseded_in_part_by",
    "superseded_in_part_by": "supersedes_in_part",
}


def outside_parentheses(text):
    """The text, each link to an ADR made a token, every parenthesis dropped with what it holds."""
    text = LINK.sub(r"⟦\1⟧", text)
    kept, depth = [], 0
    for character in text:
        if character == "(":
            depth += 1
        elif character == ")":
            depth = max(depth - 1, 0)
        elif depth == 0:
            kept.append(character)
    return " ".join("".join(kept).split())


class Adr:
    """One ADR's number, file, title, state, and the relations that its own status names."""

    def __init__(self, path):
        self.number = path.name[:4]
        self.file = path.name
        text = path.read_text(encoding="utf-8")
        heading = re.search(r"^# (\d{4})\. (.+)$", text, re.MULTILINE)
        if not heading or heading.group(1) != self.number:
            raise SystemExit(f"{path.name}: its first heading is not `# {self.number}. Title`")
        self.title = heading.group(2).strip()
        status = re.search(r"^- Status: (.*?)^- Date:", text, re.MULTILINE | re.DOTALL)
        if not status:
            raise SystemExit(f"{path.name}: no `- Status:` line followed by `- Date:`")
        self.read_status(outside_parentheses(" ".join(status.group(1).split())))

    def read_status(self, text):
        self.state = re.match(r"[A-Za-z]+", text).group(0)
        self.named = {relation: [] for relation in RELATIONS}
        # What follows the first ADR that supersedes it, up to a comma: "for the engine".
        self.supersession_note = ""
        lowered, relation, position = text.lower(), None, 0
        while position < len(text):
            word = next((pair for pair in RELATION_WORDS if lowered.startswith(pair[0], position)), None)
            token = TOKEN.match(text, position)
            if word:
                relation = word[1]
                position += len(word[0])
            elif token and relation:
                if relation == "superseded_by" and not self.named[relation]:
                    note = re.match(r"\s*([^;,]*)", text[token.end():]).group(1)
                    self.supersession_note = TOKEN.sub(r"\1", note).strip()
                self.named[relation].append(token.group(1))
                position = token.end()
            else:
                if text[position] == ";":
                    relation = None
                position += 1


def listed(numbers):
    numbers = sorted(numbers)
    return numbers[0] if len(numbers) == 1 else ", ".join(numbers[:-1]) + " and " + numbers[-1]


def index_status(adr, relations):
    superseded_by = sorted(relations["superseded_by"])
    if superseded_by:
        first = " ".join(filter(None, [superseded_by[0], adr.supersession_note]))
        rest = f", and {listed(superseded_by[1:])}" if superseded_by[1:] else ""
        parts = [f"Superseded by {first}{rest}"]
    else:
        parts = [adr.state]
    for relation, words in (
        ("supersedes", "supersedes"),
        ("supersedes_in_part", "supersedes in part"),
        ("superseded_in_part_by", "superseded in part by"),
        ("amends", "amends"),
        ("amended_by", "amended by"),
    ):
        if relations[relation]:
            parts.append(f"{words} {listed(relations[relation])}")
    return "; ".join(parts)


def relations_of(adrs, problems):
    """Each ADR's relations, gathered from both sides; a pair superseded is not also amended."""
    known = {adr.number: adr for adr in adrs}
    relations = {number: {relation: set() for relation in RELATIONS} for number in known}
    for adr in adrs:
        for relation, numbers in adr.named.items():
            for other in numbers:
                if other not in known:
                    problems.append(f"{adr.number}'s status names {other}, which does not exist")
                    continue
                relations[adr.number][relation].add(other)
                relations[other][OPPOSITE[relation]].add(adr.number)
    for number, own in relations.items():
        own["amends"] -= own["supersedes"]
        own["amended_by"] -= own["superseded_by"]
        for older, newer, words in (
            ("superseded_by", "supersedes", "supersedes"),
            ("superseded_in_part_by", "supersedes_in_part", "supersedes in part"),
        ):
            for later in own[older]:
                if int(later) >= BOTH_SIDES_FROM:
                    if later not in known[number].named[older]:
                        problems.append(f"{number}'s status does not say that {later} {words} it")
                    if number not in known[later].named[newer]:
                        problems.append(f"{later}'s status does not say that it {words} {number}")
    return relations


class Page:
    """One page of rules: its path from docs/rules/, its title, and the ADRs that its rules name."""

    def __init__(self, path, problems):
        self.path = path.relative_to(RULES_DIRECTORY).as_posix()
        text = path.read_text(encoding="utf-8")
        heading = re.match(r"# (.+)\n", text)
        self.title = heading.group(1) if heading else self.path
        parts = re.split(r"^## (.+)\n", text, flags=re.MULTILINE)
        sections = dict(zip(parts[1::2], parts[2::2]))
        if not heading:
            problems.append(f"docs/rules/{self.path}: its first line is not a title")
        in_order = [name for name in RULES_SECTIONS if name in sections]
        if parts[1::2] != in_order or not {"In force", "Decided, not built"} & sections.keys():
            problems.append(f"docs/rules/{self.path}: its sections are not {', '.join(RULES_SECTIONS)}, in that order")
        self.adrs = set()
        for name in RULES_SECTIONS[:2]:
            for rule in re.split(r"^- ", sections.get(name, ""), flags=re.MULTILINE)[1:]:
                rule = re.split(r"\n\n(?!  )", rule)[0]
                self.adrs |= set(LINK.findall(rule))
                if "](" not in rule:
                    problems.append(f"docs/rules/{self.path}: a rule names no decision: {rule[:60]!r}")
        # Without the links' targets, which a reader does not read.
        words = len(re.sub(r"\]\([^)]*\)", "]", text).split())
        if words > PAGE_WORDS:
            problems.append(f"docs/rules/{self.path}: {words} words, more than {PAGE_WORDS}: cut it by question")


def pages_index(pages):
    lines = []
    for side, name in SIDES.items():
        lines.append(f"\n### {name}\n\n")
        own = sorted((page for page in pages if page.path.startswith(side + "/")), key=lambda page: page.title.lower())
        lines += [f"- [{page.title}]({page.path})\n" for page in own]
    return "".join(lines) + "\n"


def check_pages(pages, adrs, relations, without, problems):
    superseded = {adr.number for adr in adrs if relations[adr.number]["superseded_by"]}
    known, cited = {adr.number for adr in adrs}, set()
    for page in pages:
        cited |= page.adrs
        for number in sorted(page.adrs & superseded):
            problems.append(f"docs/rules/{page.path} names {number}, which is superseded")
        for number in sorted(page.adrs - known):
            problems.append(f"docs/rules/{page.path} names {number}, which does not exist")
    for number in sorted(known - superseded - cited - without):
        problems.append(f"{number} is in force: no page of docs/rules/ names it, and its README does not say why")
    for number in sorted(without & (cited | superseded)):
        problems.append(f"docs/rules/README.md lists {number} as without a rule: a page names it, or it is superseded")


def main():
    if sys.argv[1:] not in ([], ["--write"]):
        raise SystemExit("usage: scripts/adr-index.py [--write]")
    adrs = [Adr(path) for path in sorted(ADR_DIRECTORY.glob("[0-9][0-9][0-9][0-9]-*.md"))]
    problems = []
    relations = relations_of(adrs, problems)
    pages = [Page(path, problems) for side in SIDES for path in sorted((RULES_DIRECTORY / side).glob("*.md"))]
    rules_text = RULES_README.read_text(encoding="utf-8")
    without = set(LINK.findall(rules_text[rules_text.index("\n" + RULES_WITHOUT) :]))
    check_pages(pages, adrs, relations, without, problems)

    def rules_of(adr):
        return ", ".join(f"[{Path(page.path).stem}](../rules/{page.path})" for page in pages if adr.number in page.adrs)

    rows = "".join(
        f"| [{adr.number}]({adr.file}) | {adr.title} | {rules_of(adr)} | {index_status(adr, relations[adr.number])} |\n"
        for adr in adrs
    )
    text = README.read_text(encoding="utf-8")
    start = text.index(INDEX_HEADER) + len(INDEX_HEADER)
    end = start
    while text.startswith("| [", end):
        end = text.index("\n", end) + 1
    written = text[:start] + rows + text[end:]
    head, rest = rules_text.split(RULES_INDEX_START)
    rules_written = head + RULES_INDEX_START + pages_index(pages) + RULES_INDEX_END + rest.split(RULES_INDEX_END)[1]
    for path, old, new in ((README, text, written), (RULES_README, rules_text, rules_written)):
        if sys.argv[1:] == ["--write"]:
            path.write_text(new, encoding="utf-8")
        elif new != old:
            name = path.relative_to(ADR_DIRECTORY.parent.parent)
            problems.append(f"{name}'s index is not current: run scripts/adr-index.py --write")
    for problem in problems:
        print(problem, file=sys.stderr)
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
