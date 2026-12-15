#!/usr/bin/env -S python3 -I
"""驗收腳本 CC-ALLTOOLS（REQ-250 cc-all-tools）。用法：python3 -I cc_alltools_acceptance.py <沙盒路徑> <執行檔名，例 ommd>

輸出契約：每條印 `PASS|FAIL|SKIP <#> <說明>`；有 FAIL 則 exit 1。
與 oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh 同等邏輯（依 scripts.md「新腳本預設 Python：scripts/py/」改寫，輸出契約不變）。
"""
import re
import subprocess
import sys


def run_tools(bin_path, tools_arg):
    try:
        r = subprocess.run(
            [bin_path, "--tools", tools_arg],
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            timeout=60,
        )
    except subprocess.TimeoutExpired:
        return "", -1
    return r.stdout + r.stderr, r.returncode


def main():
    if len(sys.argv) < 2:
        print("用法：python3 -I cc_alltools_acceptance.py <沙盒> [執行檔]")
        return 2
    sb = sys.argv[1]
    bin_path = sys.argv[2] if len(sys.argv) > 2 else "ommd"
    fail = 0

    def ok(n, desc):
        print(f"PASS {n} {desc}")

    def ng(n, desc):
        nonlocal fail
        fail = 1
        print(f"FAIL {n} {desc}")

    def skip(n, desc):
        print(f"SKIP {n} {desc}")

    try:
        os_chdir = __import__("os").chdir
        os_chdir(sb)
    except OSError as e:
        print(f"FAIL setup 無法進入沙盒 {sb}: {e}")
        return 2

    # 1 AC-250-R04：--tools "" ＝無內建工具，空值拒絕 exit 2
    out, rc = run_tools(bin_path, "")
    if rc == 2 and re.search(r"invalid value", out) and re.search(r"requires at least one tool name", out):
        ok(1, "--tools '' exit 2，stderr：invalid value '' for '--tools <TOOLS>': --tools requires at least one tool name")
    else:
        ng(1, f"--tools '' 行為不符（rc={rc}）")
        print("\n".join(out.splitlines()[:20]))

    # 2 AC-250-R04：--tools "bogus" ＝stderr 列有效名稱、exit 2
    out, rc = run_tools(bin_path, "bogus")
    if rc == 2 and re.search(r"\b(Read|Write|Edit|Bash|Glob|Grep|WebFetch|TodoWrite|NotebookEdit)\b", out, re.IGNORECASE):
        ok(2, "--tools bogus exit 2，stderr 列有效工具名")
    else:
        ng(2, "--tools bogus exit 2 但 stderr 未列有效工具名（現狀：不符合 AC-250-R04）")
        print("\n".join(out.splitlines()[:20]))

    # 3-7：文件／REQ 層檢查（詳見 docs/acceptance/CC-ALLTOOLS.md），此處以 skip 保留，不以黑箱斷言
    skip(3, "AC-250-R01 總表列齊 9 種 Claude Code 內建工具（讀 REQ-250 §2，詳驗收檔）")
    skip(4, "AC-250-R02 每缺口皆有對應 FR 與 AC（讀 REQ-250 §5，詳驗收檔）")
    skip(5, "AC-250-R03 工具非預設啟用；stream-json init tools 反映實際註冊清單（需模型，詳驗收檔）")
    skip(6, "AC-250-R05 互動模式與 -p 行為一致；停用工具被呼叫回報明確錯誤（需模型，詳驗收檔）")
    skip(7, "AC-250-R06 swe 日常必需六件套行為對齊（需模型與 REQ-202，詳驗收檔）")

    sys.exit(fail)


if __name__ == "__main__":
    main()
