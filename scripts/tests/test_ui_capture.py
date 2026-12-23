"""ui_capture.py 單元測試：情境檢查、遮蔽、啟動指令、步驟執行（假後端，不需要 herdr）。"""
import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parents[1] / "py"))
import ui_capture as U  # noqa: E402

SCEN_DIR = Path(__file__).resolve().parents[1] / "ui-scenarios"


class FakeTerm:
    """依送出的按鍵切換畫面的假終端。"""

    def __init__(self, width=80, height=40, cwd="", cmd="", screens=None, wait_ok=True):
        self.width = width
        self.screens = screens or {"start": "dialog ❯ No, exit"}
        self.state = "start"
        self.sent = []
        self.wait_ok = wait_ok
        self.closed = False

    def screen(self, ansi=False):
        return self.screens.get(self.state, "")

    def text(self, s):
        self.sent.append(("text", s))

    def key(self, k):
        self.sent.append(("key", k))
        self.state = {"down": "yes", "enter": "ready"}.get(k, self.state)

    def wait(self, pattern, timeout):
        return self.wait_ok

    def close(self):
        self.closed = True


class Scenario(unittest.TestCase):
    def write(self, steps):
        f = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
        json.dump(steps, f)
        f.close()
        self.addCleanup(Path(f.name).unlink)
        return f.name

    def test_default_scenarios_valid(self):
        files = sorted(SCEN_DIR.glob("*.json"))
        self.assertGreaterEqual(len(files), 3)
        for f in files:
            steps = U.load_scenario(f)
            self.assertTrue(any("snap" in s for s in steps), f)

    def test_default_scenarios_submit_no_prompt(self):
        """預設情境只操作 UI：不得在送出文字後按 enter（避免模型呼叫）。"""
        for f in SCEN_DIR.glob("*.json"):
            steps = U.load_scenario(f)
            typed = False
            for s in steps:
                if "text" in s:
                    typed = True
                if s.get("key") == "enter" and typed:
                    self.fail(f"{f.name}：送出文字後按 enter")

    def test_rejects_bad_steps(self):
        for bad in ([], [{"nope": 1}], [{"wait": "("}], [{"snap": "../x"}]):
            with self.assertRaises(U.ScenarioError):
                U.load_scenario(self.write(bad))


class Redact(unittest.TestCase):
    def test_redacts_identity_and_brand(self):
        t = U.redact("me@ex.com at /home/u/x on box1 by u id 6c1e0b97-e5f6-43d0-8f51-3517178b2c96 Claude Code v2 Anthropic Claude /tmp/ui-capture-1",
                     home="/home/u", tmpdir="/tmp/ui-capture-1", host="box1", user="u")
        for leak in ("me@ex.com", "/home/u", "box1", "6c1e0b97", "Claude", "Anthropic", "ui-capture-1"):
            self.assertNotIn(leak, t)
        self.assertIn("<email>", t)
        self.assertIn("<cwd>", t)
        self.assertIn("<brand> v2", t)

    def test_user_word_boundary(self):
        self.assertEqual(U.redact("u-x ubuntu u", home="/h/q", host="", user="u"), "u-x ubuntu <user>")


class Launch(unittest.TestCase):
    def test_launch_line_sets_size_and_quotes(self):
        line = U.launch_line(80, 40, "claude --foo 'a b'")
        self.assertTrue(line.startswith("env OMMD_TRUST_WORKSPACE=1 sh -c "))   # D-114：只加在這次啟動
        self.assertIn("stty cols 80 rows 40 && exec claude --foo", line)


class Steps(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.addCleanup(self.td.cleanup)
        self.out = Path(self.td.name)

    def run_steps(self, term, steps):
        buf = io.StringIO()
        with redirect_stdout(buf):
            r = U.run_steps(term, steps, self.out, "/tmp/x", sleep=lambda s: None)
        return r, buf.getvalue()

    def test_when_handles_trust_dialog_then_snaps(self):
        term = FakeTerm(screens={"start": "❯ No, exit", "yes": "❯ Yes, I trust this folder", "ready": "Claude ready"})
        steps = [{"when": "❯ No, exit", "key": "down"}, {"when": "❯ Yes, I trust", "key": "enter"},
                 {"when": "never", "key": "esc"}, {"text": "/"}, {"snap": "s1"}]
        (n, why), out = self.run_steps(term, steps)
        self.assertEqual((n, why), (1, None))
        self.assertEqual(term.sent, [("key", "down"), ("key", "enter"), ("text", "/")])
        body = (self.out / "s1.txt").read_text()
        self.assertTrue(body.startswith("# ui_capture"))
        self.assertIn("<brand> ready", body)

    def test_wait_timeout_writes_timeout_snap(self):
        (n, why), _ = self.run_steps(FakeTerm(wait_ok=False), [{"wait": "x"}, {"snap": "never"}])
        self.assertEqual(n, 0)
        self.assertIn("第 1 步", why)
        self.assertTrue((self.out / "_timeout-step1.txt").exists())
        self.assertFalse((self.out / "never.txt").exists())

    def test_main_with_fake_backend_closes_terminals(self):
        made = []

        def backend(w, h, cwd, cmd):
            t = FakeTerm(w, h, cwd, cmd, screens={"start": "hello"})
            made.append(t)
            return t

        scen = SCEN_DIR / "welcome.json"
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = U.main(["--cmd", "fake", "--scenario", str(scen), "--widths", "80,120", "--out", str(self.out)], backend=backend)
        self.assertEqual(rc, 0, buf.getvalue())
        self.assertTrue(buf.getvalue().rstrip().endswith("UI-CAPTURE OK 2"))
        self.assertEqual([t.width for t in made], [80, 120])
        self.assertTrue(all(t.closed for t in made))
        self.assertTrue((self.out / "fake" / "welcome" / "120" / "welcome.txt").exists())


if __name__ == "__main__":
    unittest.main()
