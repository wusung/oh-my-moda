#!/usr/bin/env -S python3 -I
"""regress_timeout.py（每支驗收腳本的時間上限）與 regress-acceptance.sh 的接線：只用暫存目錄，不跑真回歸。"""
import importlib.util
import io
import os
import re
import subprocess
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parents[1]
ROOT = SCRIPTS.parent
spec = importlib.util.spec_from_file_location("regress_timeout", SCRIPTS / "py" / "regress_timeout.py")
T = importlib.util.module_from_spec(spec)
spec.loader.exec_module(T)
RA = (SCRIPTS / "regress-acceptance.sh").read_text(encoding="utf-8")


CALL = '$(python3 -I "$ROOT/scripts/py/regress_timeout.py" get "{v}" || echo 300)'


def tmo_bash(arg, env_extra):
    """以 regress-acceptance.sh 裡 timeout 參數的原文（命令替換）在暫存目錄由 bash 展開（不 source 整支腳本）。"""
    self_check = CALL.format(v="$s")
    assert self_check in RA
    env = {k: v for k, v in os.environ.items() if k != "REGRESS_TIMEOUT"}
    env.update(env_extra, ROOT=str(ROOT))
    with tempfile.TemporaryDirectory() as td:
        r = subprocess.run(["bash", "-c", 's=$1; echo "' + self_check + '"', "x", arg], cwd=td, env=env,
                           capture_output=True, text=True, check=True)
    return r.stdout.strip()


class AC1Limits(unittest.TestCase):
    def test_sa196_600_others_300(self):
        self.assertEqual(T.limit("SA-196", env={}), 600)
        self.assertEqual(T.limit("SA-999", env={}), 300)
        self.assertEqual(T.limit("D-123", env={}), 300)

    def test_list_entries_have_reason_and_sorted(self):
        self.assertEqual(list(T.LIMITS), sorted(T.LIMITS))
        for k, (secs, why) in T.LIMITS.items():
            self.assertRegex(k, r"^[A-Z]+-\d+$")
            self.assertGreater(secs, T.DEFAULT)
            self.assertTrue(why.strip(), k)

    def test_bash_wiring_current_and_base_same_limit(self):
        with tempfile.TemporaryDirectory() as td:
            acc = Path(td)
            for n in ("SA-196.sh", "SA-999.sh", "SA-196.py"):
                (acc / n).write_text("#!/bin/bash\n")
            self.assertEqual(tmo_bash(str(acc / "SA-196.sh"), {}), "600")
            self.assertEqual(tmo_bash(str(acc / "SA-196.py"), {}), "600")
            self.assertEqual(tmo_bash(str(acc / "SA-999.sh"), {}), "300")

    def test_all_timeout_calls_use_tmo(self):
        calls = re.findall(r'timeout "([^"]+)"', RA)
        self.assertEqual(len(calls), 3, calls)   # base_fails 1 處＋本次 .py／.sh 各 1 處
        self.assertIn('timeout "' + CALL.format(v="$1") + '"', RA)   # base_fails（基準執行檔）
        self.assertEqual(RA.count('timeout "' + CALL.format(v="$s") + '"'), 2)
        self.assertNotIn("REGRESS_TIMEOUT:-300", RA)


class AC2EnvPrecedence(unittest.TestCase):
    def test_explicit_env_overrides_list_and_default(self):
        self.assertEqual(T.limit("SA-196", env={"REGRESS_TIMEOUT": "120"}), 120)
        self.assertEqual(T.limit("SA-999", env={"REGRESS_TIMEOUT": "900"}), 900)

    def test_invalid_env_ignored_with_warning(self):
        for bad in ("abc", "0", "-5", "1.5", " 60"):
            err = io.StringIO()
            with redirect_stderr(err):
                self.assertEqual(T.limit("SA-196", env={"REGRESS_TIMEOUT": bad}), 600)
            self.assertIn("REGRESS-TIMEOUT", err.getvalue())

    def test_empty_env_is_unset(self):
        self.assertEqual(T.limit("SA-196", env={"REGRESS_TIMEOUT": ""}), 600)

    def test_bash_wiring_env(self):
        self.assertEqual(tmo_bash("/x/SA-196.sh", {"REGRESS_TIMEOUT": "42"}), "42")
        self.assertEqual(tmo_bash("/x/SA-196.sh", {"REGRESS_TIMEOUT": "bad"}), "600")

    def test_precedence_documented(self):
        self.assertIn("優先順序", RA)
        self.assertIn("優先順序", T.__doc__)


class Cli(unittest.TestCase):
    def test_get_and_list(self):
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(T.main(["list"]), 0)
        self.assertTrue(out.getvalue().startswith("SA-196 600 "))
        with redirect_stderr(io.StringIO()):
            self.assertEqual(T.main(["bogus"]), 2)
        self.assertEqual(T.task_id_of("/a/b/SA-196.py"), "SA-196")
        self.assertEqual(T.task_id_of("SA-196"), "SA-196")


if __name__ == "__main__":
    unittest.main()
