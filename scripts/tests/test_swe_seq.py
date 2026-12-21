"""scripts/py/swe_seq.py：swe／rel-swe 原子取號（併發不重號、高於既有 tab／分支／交接單、只增不減）與 lib-roles.sh next_n 接線。"""
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SS = REPO / "scripts" / "py" / "swe_seq.py"


class SweSeq(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.root = Path(self.td.name)
        (self.root / "handoff").mkdir()
        (self.root / "docs" / "coordination").mkdir(parents=True)
        self.bin = self.root / "bin"
        self.bin.mkdir()
        self.herdr = self.bin / "herdr"
        self.set_tabs([])

    def tearDown(self):
        self.td.cleanup()

    def set_tabs(self, labels):
        js = '{"result":{"tabs":[' + ",".join('{"label":"%s"}' % x for x in labels) + "]}}"
        self.herdr.write_text(f"#!/bin/sh\necho '{js}'\n", encoding="utf-8")
        self.herdr.chmod(0o755)

    def env(self):
        e = {k: v for k, v in os.environ.items() if k != "OMMD_TEST_ROOT"}
        e["SWE_SEQ_HERDR"] = str(self.herdr)
        return e

    def run_ss(self, *a):
        r = subprocess.run([sys.executable, "-I", str(SS), "--root", str(self.root), *a],
                           capture_output=True, text=True, env=self.env(), timeout=120)
        return r.returncode, r.stdout.strip()

    def test_concurrent_two_processes_never_same_number(self):
        code = ("import sys; sys.path.append(%r); import swe_seq\n"
                "for _ in range(40): print(swe_seq.alloc(%r, floor=0), flush=True)\n") % (str(SS.parent), str(self.root))
        ps = [subprocess.Popen([sys.executable, "-I", "-c", code], stdout=subprocess.PIPE, text=True, env=self.env())
              for _ in range(2)]
        got = []
        for p in ps:
            out, _ = p.communicate(timeout=120)
            self.assertEqual(p.returncode, 0)
            got += [int(x) for x in out.split()]
        self.assertEqual(len(got), 80)
        self.assertEqual(sorted(got), list(range(1, 81)), "兩個行程各取 40 號：不重號、不跳號")
        self.assertEqual(self.run_ss("show"), (0, "SWE-SEQ 80"))

    def test_concurrent_cli_processes(self):
        ps = [subprocess.Popen([sys.executable, "-I", str(SS), "--root", str(self.root), "alloc", "--floor", "7"],
                               stdout=subprocess.PIPE, text=True, env=self.env()) for _ in range(12)]
        got = [p.communicate(timeout=120)[0].strip() for p in ps]
        self.assertEqual(sorted(got, key=lambda s: int(s.split("-")[1])), [f"swe-{n}" for n in range(8, 20)])

    def test_above_existing_tab_branch_ticket(self):
        (self.root / "handoff" / "SA-1-backport-v0.8.0-rel-swe-120.md").write_text("x", encoding="utf-8")
        self.set_tabs(["lead", "swe-ommd", "swe-130", "rel-swe-125"])
        rc, out = self.run_ss("alloc", "--note", "SA-1")
        self.assertEqual((rc, out), (0, "swe-131"), "高於開著的 tab")
        subprocess.run(["git", "init", "-q", str(self.root)], check=True)
        subprocess.run(["git", "-C", str(self.root), "-c", "user.name=t", "-c", "user.email=t@t",
                        "commit", "-q", "--allow-empty", "-m", "D-1 swe-150 init"], check=True)
        subprocess.run(["git", "-C", str(self.root), "branch", "D-2-swe-160"], check=True)
        self.assertEqual(self.run_ss("alloc"), (0, "swe-161"), "高於分支與 commit 標題")
        self.set_tabs([])
        self.assertEqual(self.run_ss("alloc"), (0, "swe-162"))
        (self.root / "handoff" / "X-swe-500.md").write_text("x", encoding="utf-8")
        self.assertEqual(self.run_ss("alloc"), (0, "swe-501"), "高於交接單")

    def test_monotonic_counter_beats_lower_floor(self):
        self.assertEqual(self.run_ss("alloc", "--floor", "20262094"), (0, "swe-20262095"))
        self.assertEqual(self.run_ss("alloc", "--floor", "20262094"), (0, "swe-20262096"),
                         "已發出的號碼保留：同一掃描結果不再發同號（2026-12-21 rel-swe-20262095 撞號）")
        self.assertEqual(self.run_ss("alloc", "--floor", "3"), (0, "swe-20262097"), "只增不減")
        self.assertEqual(self.run_ss("alloc", "--floor", "20262200"), (0, "swe-20262201"))
        log = (self.root / "docs" / "coordination" / ".pump" / "swe-seq.log").read_text(encoding="utf-8")
        self.assertEqual(len(log.splitlines()), 4)

    def test_fail_prints_nothing_on_stdout(self):
        (self.root / "docs" / "coordination" / ".pump").write_text("not a dir", encoding="utf-8")
        rc, out = self.run_ss("alloc", "--floor", "5")
        self.assertEqual((rc, out), (1, ""))

    @unittest.skipUnless(shutil.which("rg") and shutil.which("jq"), "需要 rg 與 jq")
    def test_lib_roles_next_n_uses_allocator(self):
        lines = (REPO / "scripts" / "lib-roles.sh").read_text(encoding="utf-8").splitlines()
        i = next(k for k, ln in enumerate(lines) if ln.startswith("next_n() {"))
        j = next(k for k in range(i, len(lines)) if lines[k] == "}")
        # next_n 呼叫 $ROOT/scripts/py/swe_seq.py：在暫存 root 放同一支腳本
        (self.root / "scripts" / "py").mkdir(parents=True)
        shutil.copy(SS, self.root / "scripts" / "py" / "swe_seq.py")
        sh = (f'WS=wD; ROOT={self.root}; HANDOFF_DIR={self.root}/handoff; PATH={self.bin}:$PATH\n'
              + "\n".join(lines[i:j + 1]) + '\nnext_n swe; next_n swe; next_n qa\n')
        (self.root / "handoff" / "A-rel-swe-40.md").write_text("**To:** rel-swe-40\n", encoding="utf-8")
        r = subprocess.run(["bash", "-c", sh], capture_output=True, text=True, env=self.env(), timeout=120)
        self.assertEqual(r.stdout.split(), ["swe-41", "swe-42", "qa-1"], r.stderr)
        # 取號器失敗（.pump 不是目錄）→ 退回掃描結果
        shutil.rmtree(self.root / "docs" / "coordination" / ".pump")
        (self.root / "docs" / "coordination" / ".pump").write_text("x", encoding="utf-8")
        r = subprocess.run(["bash", "-c", sh.replace("next_n swe; next_n swe; next_n qa", "next_n swe")],
                           capture_output=True, text=True, env=self.env(), timeout=120)
        self.assertEqual(r.stdout.split(), ["swe-41"])

    def test_swe_label_ticket_excludes_rel_swe_same_number(self):
        """swe-N 的派工單不得認到 *-rel-swe-N.md（撞號後 swe_facts／swe_slots／redo_active 歸錯任務；同 #548 work_audit）。"""
        sys.path.append(str(SS.parent))
        import swe_facts
        hd = self.root / "handoff"
        (hd / "D-079-swe-95.md").write_text("x", encoding="utf-8")
        os.utime(hd / "D-079-swe-95.md", (1, 1))
        (hd / "SA-210-backport-v0.8.0-rel-swe-95.md").write_text("x", encoding="utf-8")
        self.assertEqual(swe_facts.latest_ticket(hd, "swe-95").name, "D-079-swe-95.md")
        self.assertEqual(swe_facts.latest_ticket(hd, "rel-swe-95").name, "SA-210-backport-v0.8.0-rel-swe-95.md")
        lib = (REPO / "scripts" / "lib-roles.sh").read_text(encoding="utf-8")
        self.assertEqual(lib.count('*-"$l".md 2>/dev/null | rg -v -- "-rel-$l\\.md\\$"'), 2, "swe_slots 與 redo_active 都排除 rel-swe 同號單")
        if shutil.which("rg"):
            r = subprocess.run(["bash", "-c", 'l=swe-95; ls -t "$1"/*-"$l".md 2>/dev/null | rg -v -- "-rel-$l\\.md\\$" | head -1', "_", str(hd)],
                               capture_output=True, text=True, timeout=30)
            self.assertEqual(Path(r.stdout.strip()).name, "D-079-swe-95.md")


if __name__ == "__main__":
    unittest.main()
