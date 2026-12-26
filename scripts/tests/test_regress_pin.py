#!/usr/bin/env -S python3 -I
"""regress_pin.py：固定副本在來源中途被換後仍是原版；版號／sha256 驗證；PATH shim；報告首行與中途更換註記；clean 只刪自己的目錄。
一律用 tempdir 內的假執行檔（sh 腳本），不碰已部署的 ommd。"""
import hashlib
import importlib.util
import io
import json
import os
import subprocess
import tempfile
import time
import unittest
from contextlib import redirect_stdout
from pathlib import Path

ME = Path(__file__).resolve().parents[1] / "py" / "regress_pin.py"
_spec = importlib.util.spec_from_file_location("regress_pin", ME)
P = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(P)


def fake(path, ver):
    path.write_text(f'#!/bin/sh\n[ "$1" = --version ] && echo "oh-my-moda-cli {ver}" && exit 0\necho "run {ver}"\n')
    path.chmod(0o755)
    return hashlib.sha256(path.read_bytes()).hexdigest()


class Pin(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.t = Path(self.td.name)
        self.src = self.t / "deploy" / "ommd"
        self.src.parent.mkdir()
        self.sha = fake(self.src, "0.8.0-rc.13")
        self.stamp = self.t / "deployed.json"
        self.stamp.write_text(json.dumps({"hash": "ecabb7cb9", "semver": "0.8.0-rc.13", "sha256": self.sha}))
        self.into = self.t / "pins"
        self.into.mkdir()

    def tearDown(self):
        self.td.cleanup()

    def pin(self, *args):
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = P.main(["pin", *args])
        return rc, buf.getvalue().strip()

    def run_by_name(self, d, name):
        env = {"PATH": f"{d}:/usr/bin:/bin"}
        return subprocess.run(["sh", "-c", f"{name} x"], capture_output=True, text=True, env=env, check=False).stdout.strip()

    def test_swap_after_pin_keeps_pinned_version(self):
        rc, out = self.pin("--stamp", str(self.stamp), "--into", str(self.into), str(self.src))
        self.assertEqual(rc, 0, out)
        d, exe, ver = out.split(" ", 2)
        self.assertEqual(ver, "oh-my-moda-cli 0.8.0-rc.13")
        self.assertEqual(oct(os.stat(d).st_mode & 0o777), "0o700")
        fake(self.src, "0.9.0-rc.1")   # 部署中途換掉來源
        self.assertEqual(subprocess.run([exe, "x"], capture_output=True, text=True, check=False).stdout.strip(), "run 0.8.0-rc.13")
        self.assertEqual(self.run_by_name(d, "ommd"), "run 0.8.0-rc.13")        # PATH 最前面：名稱呼叫拿到副本
        self.assertEqual(self.run_by_name(d, "ommd-moda"), "run 0.8.0-rc.13")
        rep = self.t / "regress.md"
        rep.write_text("# 驗收回歸 ecabb7cb9（/x/ommd 0.9.0-rc.1；2026-12-20 18:00:00；沙盒 /sb）\n上一份：無。\n\nREGRESS PASS\n")
        log = self.t / "patrol.log"
        self.assertEqual(P.main(["finish", d, str(rep), "--log", str(log)]), 0)
        lines = rep.read_text().split("\n")
        self.assertTrue(lines[0].startswith(f"# 驗收回歸 ecabb7cb9（{self.src} oh-my-moda-cli 0.8.0-rc.13（固定副本 sha256 {self.sha[:12]}）；2026-12-20"), lines[0])
        self.assertNotIn("0.9.0-rc.1", lines[0])
        self.assertTrue(lines[1].startswith("**執行檔中途更換：**") and "0.9.0-rc.1" in lines[1], lines[1])
        self.assertIn("[regress] 執行檔中途更換", log.read_text())
        self.assertEqual(lines[-2:], ["REGRESS PASS", ""])   # 結尾換行保留

    def test_finish_keeps_invalid_utf8_bytes(self):
        """REGRESS-verdict-gate 第 3 點：失敗明細含被切斷的中文字元（無效 UTF-8）時 finish 不得失敗，原始位元組保留。"""
        rc, out = self.pin("--stamp", str(self.stamp), "--into", str(self.into), str(self.src))
        d = out.split(" ", 1)[0]
        rep = self.t / "bad.md"
        broken = "中文".encode()[:-1]   # 切斷最後一個字元
        rep.write_bytes("# 驗收回歸 ecabb7cb9（ommd 0.8.0-rc.13；t；沙盒 /sb）\n### SA-095\n".encode() + broken + b"\nREGRESS FAIL 1\n")
        self.assertEqual(P.main(["finish", d, str(rep)]), 0)
        raw = rep.read_bytes()
        self.assertIn(b"\n" + broken + b"\nREGRESS FAIL 1\n", raw)
        self.assertIn("固定副本 sha256".encode(), raw.split(b"\n")[0])

    def test_finish_no_swap_no_note(self):
        rc, out = self.pin("--stamp", str(self.stamp), "--into", str(self.into), str(self.src))
        d = out.split(" ", 1)[0]
        rep = self.t / "r.md"
        rep.write_text("# 驗收回歸 ecabb7cb9（ommd 0.8.0-rc.13；t；沙盒 /sb）\nx\n")
        self.assertEqual(P.main(["finish", d, str(rep)]), 0)
        lines = rep.read_text().split("\n")
        self.assertIn("固定副本 sha256", lines[0])
        self.assertEqual(lines[1], "x")

    def test_version_mismatch_fails_and_leaves_nothing(self):
        rc, out = self.pin("--expect", "0.9.0-rc.1", "--into", str(self.into), str(self.src))
        self.assertEqual(rc, 1)
        self.assertTrue(out.startswith("REGRESS-PIN FAIL ") and "不符" in out, out)
        self.assertEqual(list(self.into.iterdir()), [])

    def fake_line(self, line):
        self.src.write_text(f'#!/bin/sh\n[ "$1" = --version ] && echo "{line}" && exit 0\necho run\n')
        self.src.chmod(0o755)

    def test_new_version_format_exact(self):
        """REBRAND-version-check：「<版號> (oh my jet)」版號完全相等才過；錯版號、多餘字、套件名不符都 FAIL。"""
        self.fake_line("0.11.0-rc.1 (oh my jet)")
        rc, out = self.pin("--expect", "0.11.0-rc.1", "--into", str(self.into), str(self.src))
        self.assertEqual(rc, 0, out)
        self.assertTrue(out.endswith(" 0.11.0-rc.1 (oh my jet)"), out)
        for line, expect in (("0.11.0-rc.2 (oh my jet)", "0.11.0-rc.1"), ("0.11.0 (oh my jet)", "0.11.0-rc.1"),
                             ("0.11.0-rc.1 (oh my jet) x", "0.11.0-rc.1"), ("0.11.0-rc.1 (Claude Code)", "0.11.0-rc.1"),
                             ("other-cli 0.8.0-rc.13", "0.8.0-rc.13"), ("oh-my-moda-cli 0.8.0-rc.130", "0.8.0-rc.13")):
            self.fake_line(line)
            rc, out = self.pin("--expect", expect, "--into", str(self.into), str(self.src))
            self.assertEqual(rc, 1, (line, out))
            self.assertTrue(out.startswith("REGRESS-PIN FAIL ") and "不符" in out, out)
        self.assertEqual(len(list(self.into.iterdir())), 1)   # 只剩第一次成功的那個

    def test_stamp_sha_mismatch_fails(self):
        fake(self.src, "0.8.0-rc.13 ")   # 版號相同、內容不同
        rc, out = self.pin("--stamp", str(self.stamp), "--into", str(self.into), str(self.src))
        self.assertEqual(rc, 1)
        self.assertIn("sha256", out)

    def test_name_and_missing(self):
        rc, out = self.pin("--into", str(self.into), "--name", "ommd", str(self.t / "nope"))
        self.assertEqual(rc, 1)
        rc, out = self.pin("--into", str(self.into), "--name", "../x", str(self.src))
        self.assertEqual(rc, 1)
        rc, out = self.pin("--into", str(self.into), "--name", "ommd", str(self.src))   # 不給預期版號：只要有輸出
        self.assertEqual(rc, 0, out)
        self.assertTrue(out.split(" ", 2)[1].endswith("/ommd"))

    def test_clean_reaps_only_this_runs_processes(self):
        """殘留的固定副本（忽略 SIGTERM 者也算）與沙盒內 tmux 伺服器及其子行程結束；別輪的不動（2026-12-27）。"""
        sb, other = self.t / "a/b/sandbox", self.t / "a/b/sandbox2"
        d, d2 = self.t / "regress-pin-aa", self.t / "regress-pin-aa2"
        for x in (sb, other, d, d2):
            x.mkdir(parents=True)
        (d / ".pin.json").write_text("{}", encoding="utf-8")
        run = lambda argv0, *rest: subprocess.Popen([argv0, *rest], executable="/bin/bash", start_new_session=True)
        body = "trap '' TERM; echo; while :; do sleep 0.1; done"
        gone = [run(f"{d}/ommd", "-c", body), run("tmux", "-c", "sleep 60 & wait", "-S", f"{sb}/t.sock")]
        keep = [run(f"{d2}/ommd", "-c", body), run("tmux", "-c", "sleep 60 & wait", "-S", f"{other}/t.sock"),
                run("cat", "-c", "sleep 60 & wait", "-S", f"{sb}/t.sock")]
        try:
            time.sleep(0.5)
            kids = [p for p, (pp, _) in P.processes().items() if pp == gone[1].pid]
            self.assertTrue(kids)
            P.main(["clean", str(d), "--sandbox", str(sb)])
            for p in gone:
                self.assertIsNotNone(p.wait(timeout=3))
            self.assertFalse(set(kids) & set(P.processes()))
            self.assertEqual([p.poll() for p in keep], [None] * 3)
            self.assertFalse(d.exists())
        finally:
            for p in gone + keep:
                try:
                    os.killpg(p.pid, 9)
                except OSError:
                    pass
                p.wait()

    def test_clean_only_own_dirs(self):
        rc, out = self.pin("--into", str(self.into), str(self.src))
        d = Path(out.split(" ", 1)[0])
        other = self.t / "regress-pin-other"
        other.mkdir()   # 沒有 .pin.json → 不刪
        P.main(["clean", str(other)])
        P.main(["clean", str(self.t)])
        self.assertTrue(other.is_dir() and self.t.is_dir())
        P.main(["clean", str(d)])
        self.assertFalse(d.exists())

    def test_gc_stale(self):
        old = self.into / "regress-pin-old"
        old.mkdir()
        (old / ".pin.json").write_text("{}")
        os.utime(old, (1, 1))
        keep = self.into / "regress-pin-new"
        keep.mkdir()
        (keep / ".pin.json").write_text("{}")
        P.gc_stale(self.into)
        self.assertFalse(old.exists())
        self.assertTrue(keep.exists())


if __name__ == "__main__":
    unittest.main()
