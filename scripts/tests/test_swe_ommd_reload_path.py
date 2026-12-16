"""scripts/swe-ommd-reload.sh 提示「繼續原任務」時的交接單路徑（2026-12-16：任務名 SA-079-swe-ommd 又被接一次後綴，
提示成 handoff/SA-079-swe-ommd-swe-ommd.md，實際檔是 handoff/SA-079-swe-ommd.md）。
直接取腳本中的 `hf=` 那一行以 bash 執行（不跑整支 reload，不連 herdr），確保測的是實際腳本。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import pathlib
import subprocess
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "swe-ommd-reload.sh"


def hf_line():
    lines = [ln for ln in SCRIPT.read_text(encoding="utf-8").splitlines() if ln.startswith("hf=")]
    assert len(lines) == 1, lines
    return lines[0]


class ReloadHandoffPath(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.h = pathlib.Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def hf(self, task_id, *files):
        for f in files:
            (self.h / f).write_text("x\n")
        r = subprocess.run(["bash", "-c", f'HANDOFF_DIR=$1; id=$2; {hf_line()}\nprintf %s "$hf"', "_", str(self.h), task_id],
                           capture_output=True, text=True, check=True, timeout=10)
        return pathlib.Path(r.stdout).name

    def test_id_with_suffix_not_doubled(self):
        """事故案例：任務名已含 -swe-ommd → SA-079-swe-ommd.md，不是 SA-079-swe-ommd-swe-ommd.md。"""
        self.assertEqual(self.hf("SA-079-swe-ommd", "SA-079-swe-ommd.md"), "SA-079-swe-ommd.md")
        self.assertEqual(self.hf("D-025-swe-ommd"), "D-025-swe-ommd.md", "檔案不存在時也不重複後綴")

    def test_id_without_suffix(self):
        self.assertEqual(self.hf("SA-080", "SA-080-swe-ommd.md"), "SA-080-swe-ommd.md")
        self.assertEqual(self.hf("SA-081"), "SA-081-swe-ommd.md", "都不存在 → 慣例檔名 <TaskID>-swe-ommd.md")

    def test_prefers_existing_file(self):
        """慣例檔名不存在、<id>.md 存在 → 用實際存在的檔。"""
        self.assertEqual(self.hf("PARITY", "PARITY.md"), "PARITY.md")
        self.assertEqual(self.hf("PARITY2", "PARITY2.md", "PARITY2-swe-ommd.md"), "PARITY2-swe-ommd.md", "兩者都在 → 慣例檔名優先")


if __name__ == "__main__":
    unittest.main()
