#!/usr/bin/env -S python3 -I
"""rc 啟動的書面同意閘門（reference/release.md：新 rc 啟動須有書面同意）。

同意檔：<handoff>/RC-consent-<X.Y.Z-rc.N>.md。第一個非空行必須逐字為 `RC CONSENT <X.Y.Z-rc.N>`
（行尾空白與 CR 容許；行首空白、BOM、其他文字一律不符）。檔內另寫同意人（PM 或 lead）與理由。
缺檔／首行不符／版號不符／不可讀（含 UTF-8 解碼失敗、目錄）一律視為沒有同意。
只管新 rc 的啟動：已打 tag 的 rc（例：v0.11.0-rc.2）不經過本閘門，進行中的出版不中止。

需求裁決（PR #802 review，coordinator 2026-12-25）：
  1. 寫入者：同意檔由 PM 或 lead 寫入，為**文件約定**（reference/release.md），本閘門不驗寫入者。不以 git-guard 限制 RC-consent-*.md：
     hook 屬防護範圍，改動須使用者合併；另列為待使用者裁決的選項（若要機械強制，需使用者決定）。
  2. 綁定：同意只綁版號，不綁 main hash。release.sh 啟動時自行重算 rc 與 hash；dry-check 到啟動之間 main 可前進的
     窗口為秒級。若要綁 hash，須同時改 release.sh 的參數與同意檔格式，屬另案。

用法：
  rc_consent.py check <rc>... [--handoff DIR]          rc 為 X.Y.Z-rc.N 或 vX.Y.Z-rc.N；全部有同意才 exit 0
  rc_consent.py check --run-line "<RELEASE WOULD-RUN 行>" [--handoff DIR]
                                                       取 release.sh --dry-check 的 WOULD-RUN 行中所有 rc 判定
輸出（最後一行，單行）：`RC CONSENT OK <rc…>` 或 `RC CONSENT NONE <原因>`。
退出碼：0 有同意；3 沒有同意（不得啟動 release.sh，只能跑 --dry-check；含 WOULD-RUN 行解析不出 rc）；2 用法錯誤（同樣不得啟動）。
被 pump.sh（規則 1）、batch-done.sh（批次合入後）與 pr_merge.py（task_post_merge）呼叫；pr_merge.py 直接 import gate_run_line。
"""
import argparse
import re
import sys
from pathlib import Path

RC_RE = re.compile(r"^v?(\d+\.\d+\.\d+-rc\.\d+)$")
RUN_PREFIX = "RELEASE WOULD-RUN "
DEFAULT_HANDOFF = Path(__file__).resolve().parents[2] / "handoff"

OK, NO_CONSENT, USAGE = 0, 3, 2


def norm_rc(text):
    """X.Y.Z-rc.N 或 vX.Y.Z-rc.N → X.Y.Z-rc.N；不合格式回傳 None。"""
    m = RC_RE.match(text.strip())
    return m.group(1) if m else None


def rcs_from_run_line(line):
    """`RELEASE WOULD-RUN v1.2.3-rc.1 [v…] main <hash>` → [rc…]；格式不符或含非 rc 的 token → None（fail closed）。"""
    if not line.startswith(RUN_PREFIX):
        return None
    body = line[len(RUN_PREFIX):].split(" main ")[0].split()
    rcs = [norm_rc(t) for t in body]
    return rcs if body and all(rcs) else None


def judge(ver, handoff):
    """單一 rc 的同意判定 → (ok, 原因)。"""
    path = Path(handoff) / f"RC-consent-{ver}.md"
    expected = f"RC CONSENT {ver}"
    try:
        if not path.exists():
            return False, f"無同意檔 {path.name}"
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as e:
        return False, f"同意檔不可讀（{type(e).__name__}）"
    first = next((ln for ln in text.splitlines() if ln.strip()), "")
    if first.rstrip() == expected:
        return True, ""
    if first.startswith("RC CONSENT ") and first.rstrip() != expected:
        return False, f"同意檔版號不符（首行 {first.rstrip()!r}，應為 {expected!r}）"
    return False, f"同意檔首行不符（應為 {expected!r}）"


def check(rcs, handoff):
    """全部 rc 有同意 → (True, 摘要)；否則 (False, 所有缺漏原因)。rcs 須已 norm_rc。"""
    bad = []
    for ver in rcs:
        ok, why = judge(ver, handoff)
        if not ok:
            bad.append(f"{ver}：{why}")
    return (not bad), ("; ".join(bad) if bad else " ".join(rcs))


def gate_run_line(line, handoff):
    """release.sh --dry-check 的 WOULD-RUN 行 → (ok, 單行摘要)。供 pr_merge.py 與 CLI 共用。"""
    rcs = rcs_from_run_line(line)
    if rcs is None:
        return False, f"無法從 {line[:80]!r} 解析 rc，視為沒有同意"
    ok, detail = check(rcs, handoff)
    return ok, detail


def main(argv):
    ap = argparse.ArgumentParser(prog="rc_consent.py", description="rc 啟動書面同意閘門")
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("check")
    c.add_argument("rc", nargs="*")
    c.add_argument("--run-line")
    c.add_argument("--handoff", default=str(DEFAULT_HANDOFF))
    try:
        a = ap.parse_args(argv)
    except SystemExit:
        return USAGE
    if a.run_line is not None:
        ok, detail = gate_run_line(a.run_line, a.handoff)
    else:
        rcs = [norm_rc(r) for r in a.rc]
        if not a.rc or not all(rcs):
            print(f"RC CONSENT NONE 用法錯誤或 rc 格式不符：{a.rc}")
            return USAGE
        ok, detail = check(rcs, a.handoff)
    if ok:
        print(f"RC CONSENT OK {detail}")
        return OK
    print(f"RC CONSENT NONE {detail}")
    return NO_CONSENT


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
