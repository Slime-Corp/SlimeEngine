"""Tests rules.py: python3 -m unittest discover --start-directory scripts --pattern "test_*.py"."""

import subprocess
import tempfile
import unittest
from pathlib import Path

import rules

PAGE = """# When it draws

Concerns: `src/draw.rs`

- **A hidden window holds its frames.** `Surface::has_room` says when; see `src/draw.rs`.

## Not built yet

- **The display's rate** comes with M6 (`Surface::rate`, `src/rate.rs`).
"""


class Pages(unittest.TestCase):
    def problems(self, text):
        return rules.problems_of(text, ["src/draw.rs", "src/deep/one.rs"], {"Surface", "has_room"})

    def test_a_right_page_has_no_problem(self):
        self.assertEqual(self.problems(PAGE), [])

    def test_a_name_or_a_path_that_is_gone_is_refused(self):
        self.assertIn("has_space", self.problems(PAGE.replace("has_room", "has_space"))[0])
        self.assertIn("src/old.rs", self.problems(PAGE.replace("see `src/draw.rs`", "see `src/old.rs`"))[0])
        self.assertIn("src/old.py", self.problems(PAGE.replace("see `src/draw.rs`", "run `src/old.py --write`"))[0])

    def test_plain_words_between_backticks_are_let_through(self):
        self.assertEqual(self.problems(PAGE.replace("see `", "`main`, `cargo test --workspace`, `~/a/b`, `play/time`, `")), [])

    def test_a_page_says_what_it_concerns(self):
        self.assertTrue(self.problems(PAGE.replace("Concerns:", "About:")))
        self.assertTrue(self.problems(PAGE.replace("Concerns: `src/draw.rs`", "Concerns: `src/gone`")))
        self.assertEqual(self.problems(PAGE.replace("Concerns: `src/draw.rs`", "Concerns: `src`,\n`src/*/one.rs`")), [])

    def test_a_page_too_long_or_without_a_rule_is_refused(self):
        self.assertTrue(self.problems(PAGE + "word " * 1200))
        self.assertTrue(self.problems(PAGE.replace("- **", "")))
        # A topic all of whose rules are still to build has its page too.
        self.assertEqual(self.problems(PAGE.replace("- **A hidden", "**A hidden")), [])

    def test_the_pages_of_a_file_are_found(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "docs/rules/deep").mkdir(parents=True)
            (root / "docs/rules/deep/draw.md").write_text(PAGE)
            (root / "docs/rules/README.md").write_text(PAGE)
            self.assertEqual(rules.concerning(root, ["src/draw.rs"]), ["docs/rules/deep/draw.md"])
            self.assertEqual(rules.concerning(root, ["src"]), ["docs/rules/deep/draw.md"])
            self.assertEqual(rules.concerning(root, ["src/draw"]), [])
            for path in ["./src/draw.rs", "src/", str(root / "src/draw.rs")]:
                self.assertEqual(rules.concerning(root, [path]), ["docs/rules/deep/draw.md"], path)
            starred = PAGE.replace("Concerns: `src/draw.rs`", "Concerns: `crates/ui-*/src/error.rs`")
            (root / "docs/rules/deep/draw.md").write_text(starred)
            self.assertEqual(rules.concerning(root, ["crates/ui-kdl/src/error.rs"]), ["docs/rules/deep/draw.md"])
            self.assertEqual(rules.concerning(root, ["crates/ui-kdl"]), ["docs/rules/deep/draw.md"])
            self.assertEqual(rules.concerning(root, ["crates/ui/src/error.rs"]), [])

    def test_what_every_session_reads_stays_short(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            self.assertEqual(rules.too_long(root), [])
            (root / "docs").mkdir()
            (root / "AGENTS.md").write_text("a line of words\n" * 120)
            (root / "docs/PLAN.md").write_text("word " * 1500)
            self.assertEqual(rules.too_long(root), [])
            (root / "AGENTS.md").write_text("line\n" * 121)
            (root / "docs/PLAN.md").write_text("word " * 1501)
            self.assertEqual(len(rules.too_long(root)), 2)

    def test_outside_a_repository_what_git_says_is_told(self):
        with tempfile.TemporaryDirectory() as folder, self.assertRaisesRegex(SystemExit, "Git"):
            rules.tracked(Path(folder))

    def test_files_not_added_yet_count_and_ignored_ones_do_not(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            subprocess.run(["git", "init", "-q", folder], check=True)
            (root / ".gitignore").write_text("built\n")
            (root / "built").write_text("gone_name")
            (root / "new.rs").write_text("fn new_name() {}")
            files = rules.tracked(root)
            self.assertIn("new.rs", files)
            self.assertIn("new_name", rules.words_of(root, files))
            self.assertNotIn("gone_name", rules.words_of(root, files))


if __name__ == "__main__":
    unittest.main()
