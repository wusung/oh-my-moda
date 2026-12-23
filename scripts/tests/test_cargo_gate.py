"""cargo_gate.py：repo 主 tree／-wt／ommd-sandbox 底下（含 --manifest-path）擋編譯，其他目錄放行。"""
import io
import pathlib
import sys
import tempfile
import unittest

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import cargo_gate as G  # noqa: E402


class Gate(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        b = pathlib.Path(self.tmp.name).resolve()
        self.root = b / "oh-my-moda"
        for d in (self.root / "oh-my-moda", b / "oh-my-moda-wt" / "SA-1-swe-1" / "oh-my-moda", b / "ommd-sandbox" / "x", b / "other", b / "oh-my-moda-old"):
            d.mkdir(parents=True)
        self.b = b
        self.rs = G.roots(self.root)

    def tearDown(self):
        self.tmp.cleanup()

    def test_paths(self):
        for p in (self.root, self.root / "oh-my-moda", self.b / "oh-my-moda-wt/SA-1-swe-1/oh-my-moda", self.b / "ommd-sandbox/x"):
            self.assertTrue(G.blocked(str(p), ["build"], self.rs), p)
        for p in (self.root, self.root / "oh-my-moda", self.b / "ommd-sandbox/x"):
            self.assertTrue(G.blocked(str(p), ["check"], self.rs), p)

    def test_swe_worktree_check_test_allowed(self):
        """使用者 2026-12-14「跑 check and test」：-wt/ 底下只放行 check／test；build／clippy／install 仍擋；主 tree 仍擋。"""
        wt = str(self.b / "oh-my-moda-wt/SA-1-swe-1/oh-my-moda")
        for a in (["check", "--workspace", "--tests"], ["test", "--workspace", "--no-fail-fast"], ["+stable", "t"], ["-q", "c"]):
            self.assertEqual(G.blocked(wt, a, self.rs), "", a)
        for a in (["build"], ["clippy"], ["install", "--path", "."], ["run"]):
            self.assertTrue(G.blocked(wt, a, self.rs), a)
        self.assertTrue(G.blocked(wt, ["test", "--manifest-path", str(self.root / "oh-my-moda/Cargo.toml")], self.rs), "manifest 指回主 tree")
        for p in (self.b / "other", self.b / "oh-my-moda-old"):
            self.assertEqual(G.blocked(str(p), ["build"], self.rs), "", p)

    def test_manifest_path(self):
        o = str(self.b / "other")
        self.assertTrue(G.blocked(o, ["build", "--manifest-path", str(self.root / "oh-my-moda/Cargo.toml")], self.rs))
        self.assertTrue(G.blocked(o, ["build", f"--manifest-path=../oh-my-moda/Cargo.toml"], self.rs))
        self.assertEqual(G.blocked(o, ["build", "--manifest-path", "Cargo.toml"], self.rs), "")

    def test_shared_target_note(self):
        """2026-12-23 REGRESS-verdict-gate 第 8 點：共用 target 換 worktree → 提醒（不擋）；同 worktree、自己的 target、沒設 target → 不提醒。"""
        w2 = self.b / "oh-my-moda-wt" / "SA-2-swe-2" / "oh-my-moda"
        w2.mkdir(parents=True)
        w1 = str(self.b / "oh-my-moda-wt/SA-1-swe-1/oh-my-moda")
        td = self.b / "shared-target"
        env = {"CARGO_TARGET_DIR": str(td)}
        self.assertEqual(G.shared_target_note(w1, ["test"], env, self.root), "", "第一次只記錄")
        self.assertEqual((td / G.MARK).read_text().strip(), str(self.b / "oh-my-moda-wt/SA-1-swe-1"))
        self.assertEqual(G.shared_target_note(w1, ["check"], env, self.root), "", "同 worktree")
        n = G.shared_target_note(str(w2), ["test"], env, self.root)
        self.assertIn("SA-1-swe-1", n)
        self.assertIn("touch", n)
        self.assertTrue(n.splitlines()[-1].startswith("CARGO-GATE NOTE 共用 target "))
        self.assertEqual((td / G.MARK).read_text().strip(), str(self.b / "oh-my-moda-wt/SA-2-swe-2"), "記錄改為本次")
        self.assertIn("SA-2-swe-2", G.shared_target_note(w1, ["test", "--target-dir", str(td)], {}, self.root), "--target-dir 同樣適用")
        self.assertEqual(G.shared_target_note(str(w2), ["test"], {}, self.root), "", "沒設 target＝各自的 target")
        self.assertEqual(G.shared_target_note(str(w2), ["test"], {"CARGO_TARGET_DIR": "target"}, self.root), "", "target 在 worktree 內")
        self.assertEqual(G.shared_target_note(str(self.b / "other"), ["test"], env, self.root), "", "不在 -wt/ 底下")
        err = io.StringIO()
        G.ROOT, old = self.root, G.ROOT
        try:
            self.assertEqual(G.main(["test"], cwd=str(w2), err=err, env=env), 0, "只提醒不擋")
        finally:
            G.ROOT = old
        self.assertIn("CARGO-GATE NOTE", err.getvalue())

    def test_main_message(self):
        err = io.StringIO()
        G.ROOT, old = self.root, G.ROOT
        try:
            self.assertEqual(G.main(["test", "--workspace"], cwd=str(self.root / "oh-my-moda"), err=err), 3)
            self.assertEqual(G.main(["test"], cwd=str(self.b / "other"), err=io.StringIO()), 0)
        finally:
            G.ROOT = old
        self.assertIn("GitHub Actions", err.getvalue())
        self.assertTrue(err.getvalue().rstrip().splitlines()[-1].startswith("CARGO-GATE BLOCK test "))


if __name__ == "__main__":
    unittest.main()
