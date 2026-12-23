#!/usr/bin/env -S python3 -I
"""moda_env.py：金鑰只進子行程環境、清掉 ANTHROPIC_*、沒有金鑰照跑（不帶 token）、用法錯 exit 2。"""
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ME = Path(__file__).resolve().parents[1] / "py" / "moda_env.py"
SHOW = "import os,json;print(json.dumps({k:os.environ.get(k) for k in ('OMMD_AUTH_TOKEN','OMMD_BASE_URL','OMMD_MODEL','ANTHROPIC_API_KEY','OMMD_API_KEY')}))"


class ModaEnv(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.kf = Path(self.td.name) / "k"

    def tearDown(self):
        self.td.cleanup()

    def run_me(self, *args, extra=None):
        env = {k: v for k, v in os.environ.items() if not k.startswith(("OMMD_", "ANTHROPIC_", "CLAUDE_MODA"))}
        env.update(OMMD_TEST_ROOT=self.td.name, MODA_ENV_KEY_FILE_TEST=str(self.kf), ANTHROPIC_API_KEY="x", OMMD_API_KEY="y", **(extra or {}))
        return subprocess.run([sys.executable, "-I", str(ME), *args], capture_output=True, text=True, env=env, timeout=60, check=False)

    def test_injects_token_and_clears(self):
        self.kf.write_text("tok-123\n")
        p = self.run_me(sys.executable, "-c", SHOW)
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn('"OMMD_AUTH_TOKEN": "tok-123"', p.stdout)
        self.assertIn('"OMMD_BASE_URL": "http://127.0.0.1:4000"', p.stdout)
        self.assertIn('"ANTHROPIC_API_KEY": null', p.stdout)
        self.assertIn('"OMMD_API_KEY": null', p.stdout)
        self.assertNotIn("tok-123", p.stderr)

    def test_model_override(self):
        self.kf.write_text("t")
        p = self.run_me(sys.executable, "-c", SHOW, extra={"CLAUDE_MODA_MODEL": "gpt-oss-120b"})
        self.assertIn('"OMMD_MODEL": "gpt-oss-120b"', p.stdout)

    def test_no_key_runs_without_token(self):
        p = self.run_me(sys.executable, "-c", SHOW)
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn('"OMMD_AUTH_TOKEN": null', p.stdout)
        self.assertIn("MODA-ENV WARN", p.stderr)

    def test_usage_and_missing_cmd(self):
        self.assertEqual(self.run_me().returncode, 2)
        self.kf.write_text("t")
        p = self.run_me("/nonexistent/cmd-xyz")
        self.assertEqual(p.returncode, 1)
        self.assertIn("MODA-ENV FAIL", p.stderr)

    def test_child_home_isolated(self):
        self.kf.write_text("tok-9")
        ch = Path(self.td.name) / "fakehome"
        ch.mkdir()
        show = "import os,json;print(json.dumps({k:os.environ.get(k) for k in ('HOME','OMMD_AUTH_TOKEN','XDG_CONFIG_HOME','MODA_ENV_CHILD_HOME')}))"
        p = self.run_me(sys.executable, "-c", show, extra={"MODA_ENV_CHILD_HOME": str(ch), "XDG_CONFIG_HOME": "/real/.config"})
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn(f'"HOME": "{ch}"', p.stdout)
        self.assertIn('"OMMD_AUTH_TOKEN": "tok-9"', p.stdout)   # 金鑰仍以真 HOME（測試注入的金鑰檔）讀取
        self.assertIn('"XDG_CONFIG_HOME": null', p.stdout)
        self.assertIn('"MODA_ENV_CHILD_HOME": null', p.stdout)
        self.assertEqual(list(ch.iterdir()), [])   # 假 HOME 不放任何複本

    def test_shell_forced_bash(self):
        """REGRESS-shell-fish：從 SHELL=/usr/bin/fish 啟動，子行程（驗收腳本的 script -qec）看到 SHELL=/bin/bash。"""
        p = self.run_me("bash", "-c", 'echo "SHELL=$SHELL"', extra={"SHELL": "/usr/bin/fish"})
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(p.stdout.strip(), "SHELL=/bin/bash")

    def test_child_home_must_exist(self):
        p = self.run_me(sys.executable, "-c", "pass", extra={"MODA_ENV_CHILD_HOME": "relative/dir"})
        self.assertEqual(p.returncode, 1)
        self.assertIn("MODA-ENV FAIL", p.stderr)


if __name__ == "__main__":
    unittest.main()
