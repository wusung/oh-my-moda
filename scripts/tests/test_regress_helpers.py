"""回歸器只執行以 Task ID 命名的腳本；輔助檔（檔名含底線）不執行。"""
import pathlib
import subprocess
import tempfile
import unittest

RUNNER = pathlib.Path(__file__).resolve().parents[1] / "regress-acceptance.sh"


class HelperFiles(unittest.TestCase):
    def test_helpers_are_not_collected(self):
        line = next(l for l in RUNNER.read_text(encoding="utf-8").splitlines() if l.startswith("mapfile -t S "))
        with tempfile.TemporaryDirectory() as td:
            for name in ("SA-001.sh", "D-002.py", "MAIN-CI-fail-ab12.sh", "SEC-ommd-env.sh", "qa_lib.py", "sa210_pty.py"):
                pathlib.Path(td, name).touch()
            out = subprocess.run(
                ["bash", "-c", f'TD=$1; {line}\nprintf "%s\\n" "${{S[@]##*/}}"', "-", td],
                capture_output=True, text=True, check=True,
            ).stdout.split()
        self.assertEqual(sorted(out), ["D-002.py", "MAIN-CI-fail-ab12.sh", "SA-001.sh", "SEC-ommd-env.sh"])


if __name__ == "__main__":
    unittest.main()
