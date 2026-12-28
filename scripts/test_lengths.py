"""Tests lengths.py: python3 -I -B -m unittest discover --start-directory scripts --pattern "test_*.py"."""

import subprocess
import tempfile
import unittest
from pathlib import Path

import lengths


class Lengths(unittest.TestCase):
    def test_a_function_goes_from_its_name_to_its_last_brace(self):
        text = "fn a() {\n    if b { c } else { d }\n}\n\nfn e<const N: usize>(f: [u8; 4]) -> [u8; 4]\nwhere\n    [u8; N]: Sized,\n{\n}\n"
        self.assertEqual(lengths.lengths(text), (9, [("a", 3), ("e", 5)]))

    def test_braces_in_texts_and_comments_close_nothing(self):
        text = (
            "fn a<'a>(b: &'a str) {\n"
            "    // } it is not over\n"
            "    /* } /* } */ } */\n"
            '    let c = "}\\"}";\n'
            '    let d = r#"}"}"#;\n'
            "    let e = ['}', '\\'', '\\u{7d}', b'}'];\n"
            "}\n"
        )
        self.assertEqual(lengths.lengths(text), (7, [("a", 7)]))

    def test_a_function_without_a_body_or_a_pointer_to_one_is_not_one(self):
        text = "trait T {\n    fn a(&self) -> [u8; 2];\n    fn b(&self, c: fn(u8) -> u8) {\n    }\n}\n"
        self.assertEqual(lengths.lengths(text)[1], [("b", 2)])

    def test_tests_do_not_count(self):
        text = (
            "fn a() {}\n"
            "#[cfg(test)]\nmod tests;\n"
            "#[cfg(test)]\nmod more {\n    #[cfg(test)]\n    fn b() {\n    }\n}\n"
            "#[cfg(test)]\nfn c() {\n}\n"
            "#[cfg(all(test, unix))]\nmod linked {\n}\n"
            "#[cfg(all(feature = \"x\", test))]\nmod other {\n}\n"
            "struct E {\n    #[cfg(test)]\n    seen: u32,\n}\n"
            "fn d() {}\n"
        )
        self.assertEqual(lengths.lengths(text), (6, [("a", 1), ("d", 1)]))

    def test_what_is_too_long_is_found_in_the_repository_but_in_its_tests(self):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            subprocess.run(["git", "init", "--quiet"], cwd=root, check=True)
            for name in ["src/long.rs", "src/long_tests.rs", "src/part/tests.rs", "tests/long.rs"]:
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_text("fn f() {\n" + "\n" * 1000 + "}\n")
            self.assertEqual(lengths.too_long(root), {("src/long.rs", ""): [1002], ("src/long.rs", "f"): [1002]})

    def test_outside_a_repository_what_git_says_is_told(self):
        with tempfile.TemporaryDirectory() as folder, self.assertRaisesRegex(SystemExit, "Git"):
            lengths.too_long(Path(folder))

    def test_a_length_listed_may_only_fall(self):
        listed = lengths.read("# why\n1200 a.rs\n120 a.rs f\n150 a.rs f\n")
        self.assertEqual(lengths.read(lengths.written(listed)), listed)
        said = lambda found: list(lengths.problems(found, listed))
        self.assertEqual(said(dict(listed)), [])
        self.assertIn("grew from 1200 to 1201", said({**listed, ("a.rs", ""): [1201]})[0])
        self.assertIn("--write", said({**listed, ("a.rs", "f"): [149, 120]})[0])
        self.assertIn("--write", said({("a.rs", ""): [1200]})[0])
        # Each function of a name for itself.
        self.assertIn("grew from 120 to 130", said({**listed, ("a.rs", "f"): [150, 130]})[0])
        self.assertIn("more than 100", said({**listed, ("a.rs", "f"): [150, 120, 101]})[0])
        self.assertIn("more than 100", said({**listed, ("b.rs", "g"): [101]})[0])


if __name__ == "__main__":
    unittest.main()
