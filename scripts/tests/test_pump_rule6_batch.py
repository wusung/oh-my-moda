"""pump.sh 規則 6 的 deploy_contains 批次段（PUMP-perf／PROC-pump-120s 2026-12-24）的 unittest。

以 pump.sh 原文擷取「# 規則 6 deploy_contains 批次」至主迴圈 `for id in $r6_ids; do   # bash-ok: 既有迴圈改讀` 之前的程式，在 bash 中執行：
  - 假的 deploy_contains.py（臨時 ROOT/scripts/py）依 ID 回覆固定行；
  - 驗證：只有 Deployed 且驗收非 fresh 的 ID 進批次；行首對應的退出碼（MISSING 1、SLOT-QA 4、SLOT 3、其餘 0）；
    沒有輸出行的 ID（程序例外）不進查表 → 迴圈退回逐 ID 呼叫。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_pump_rule6_batch.py'
"""
import os
import pathlib
import subprocess
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
PUMP = SCRIPTS / "pump.sh"
BEGIN = "declare -A R6_DM=()"
END = "for id in $r6_ids; do   # bash-ok: 既有迴圈改讀"

FAKE = """#!/usr/bin/env python3
import sys
for i in sys.argv[sys.argv.index('--handoff') + 2:]:
    if i == 'X-ERR':
        continue   # 模擬程序例外：沒有輸出行
    kind = {'M-1': 'DEPLOY-MISSING', 'S-1': 'DEPLOY-SLOT', 'Q-1': 'DEPLOY-SLOT-QA'}.get(i, 'DEPLOY-IN')
    print(f'{kind} {i} why')
"""


def snippet():
    text = PUMP.read_text(encoding="utf-8").splitlines()
    s = next(i for i, ln in enumerate(text) if ln.startswith(BEGIN))
    e = next(i for i, ln in enumerate(text) if i > s and ln.startswith(END))
    return "\n".join(text[s:e])


class Rule6Batch(unittest.TestCase):
    def run_snippet(self, r6_ids, st, acc):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "scripts" / "py").mkdir(parents=True)
            fake = root / "scripts" / "py" / "deploy_contains.py"
            fake.write_text(FAKE, encoding="utf-8")
            driver = root / "driver.sh"
            decl = "\n".join(f'R6_ST[{k}]={v}' for k, v in st.items()) + "\n" + \
                   "\n".join(f'R6_ACC[{k}]={v}' for k, v in acc.items())
            driver.write_text(
                'set -u\nROOT=%s\nHANDOFF_DIR=%s\ndeclare -A R6_ST=() R6_ACC=()\n%s\nr6_ids="%s"\n%s\n'
                'for id in $r6_ids; do echo "ID|$id|${R6_DM[$id]-}|${R6_DMRC[$id]-}"; done\n'
                'echo "LIST|${r6_dc[*]-}"\n'
                % (root, root / "handoff", decl, " ".join(r6_ids), snippet()),
                encoding="utf-8")
            p = subprocess.run(["bash", str(driver)], capture_output=True, text=True, check=False,
                               env={**os.environ, "PATH": os.environ["PATH"]})
            self.assertEqual(p.returncode, 0, p.stderr)
            return p.stdout.splitlines()

    def test_only_deployed_non_fresh_go_to_batch(self):
        ids = ["A-1", "B-1", "C-1", "D-1"]
        st = {"A-1": "Deployed", "B-1": "Deployed", "C-1": "Done", "D-1": "Deployed"}
        acc = {"A-1": "fresh", "B-1": "none", "C-1": "stale", "D-1": "stale"}
        out = self.run_snippet(ids, st, acc)
        self.assertIn("LIST|B-1 D-1", out)

    def test_exit_mapping_and_missing_fallback(self):
        ids = ["M-1", "S-1", "Q-1", "I-1", "X-ERR"]
        st = {i: "Deployed" for i in ids}
        acc = {i: "none" for i in ids}
        out = set(self.run_snippet(ids, st, acc))
        self.assertIn("ID|M-1|DEPLOY-MISSING M-1 why|1", out)
        self.assertIn("ID|S-1|DEPLOY-SLOT S-1 why|3", out)
        self.assertIn("ID|Q-1|DEPLOY-SLOT-QA Q-1 why|4", out)
        self.assertIn("ID|I-1|DEPLOY-IN I-1 why|0", out)
        self.assertIn("ID|X-ERR||", out)   # 沒有行 → 查表為空，pump.sh 退回逐 ID 呼叫


if __name__ == "__main__":
    unittest.main()
