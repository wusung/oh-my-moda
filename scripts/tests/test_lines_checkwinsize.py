"""lib-release.sh 的 LINES（並行槽目錄）不可被 bash checkwinsize 改寫成終端機列數（取代 PR #569）。"""
import os, subprocess, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class LinesCheckwinsize(unittest.TestCase):
    def test_sourcing_disables_checkwinsize_and_keeps_lines(self):
        sh = f'. "{ROOT}/scripts/lib-release.sh" >/dev/null 2>&1; shopt -q checkwinsize && echo ON || echo OFF; /bin/true; echo "$LINES"'
        out = subprocess.run(["bash", "-c", sh], capture_output=True, text=True,
                             env={**os.environ, "LINES": "24"}).stdout.split("\n")
        self.assertEqual(out[0], "OFF")
        self.assertTrue(out[1].endswith("/lines"), out[1])


if __name__ == "__main__":
    unittest.main()
