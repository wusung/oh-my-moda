#!/usr/bin/env -S python3 -I
"""CC-ALLTOOLS qa 驗收（REQ-250，AC-250-R04 行為要點）。

用法：python3 -I scripts/py/cc-alltools.py <沙盒路徑> <執行檔>
例如：python3 -I scripts/py/cc-alltools.py /tmp/cc-alltools-sb target/debug/ommd

輸出契約：最後一行 `QA-ACCEPTANCE OK` (exit 0) 或 `QA-ACCEPTANCE FAIL` (exit 1)。
只用標準庫；subprocess 傳陣列，不使用 shell=True。
"""
import os
import re
import subprocess
import sys
import tempfile

REQ = "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-250-cc-all-tools.md"


def run_ommd(bin_path, args):
    """以輸出上限執行 ommd，合併 stdout/stderr，回傳 (exit_code, 輸出文字)。"""
    tmp = tempfile.NamedTemporaryFile("w+b", delete=False, prefix="cc-alltools-")
    tmp_path = tmp.name
    try:
        p = subprocess.run(
            [bin_path] + list(args),
            stdout=tmp,
            stderr=subprocess.STDOUT,
            timeout=30,
        )
        tmp.flush()
        with open(tmp_path, "rb") as f:
            data = f.read()
    except subprocess.TimeoutExpired:
        print("ommd 超時（30 秒）")
        return 124, ""
    finally:
        try:
            os.unlink(tmp_path)
        except OSError:
            pass
    text = data.decode("utf-8", errors="replace")
    for line in text.splitlines()[:200]:
        print(line)
    return p.returncode, text


def main():
    if len(sys.argv) != 3:
        print("用法：python3 -I scripts/py/cc-alltools.py <沙盒路徑> <執行檔>")
        return 2
    sb = sys.argv[1]
    bin_path = sys.argv[2]
    os.chdir(sb)
    fail = 0

    def ok(tag, msg):
        print(f"PASS {tag} {msg}")

    def ng(tag, msg):
        nonlocal fail
        fail = 1
        print(f"FAIL {tag} {msg}")

    print("=== CC-ALLTOOLS qa 驗收（REQ-250，AC-250-R04 為行為要點）===")

    # AC-250-R04 #1：--tools "" ＝無內建工具，空值拒絕 exit 2，訊息含 requires at least one tool name
    ec, out = run_ommd(bin_path, ["--tools", ""])
    if ec == 2 and "requires at least one tool name" in out:
        ok("R04-1", "--tools '' exit 2，訊息含 requires at least one tool name")
    else:
        ng("R04-1", f"--tools '' 期望 exit 2 + requires at least one tool name，實際 exit={ec}")

    # AC-250-R04 #2：--tools "bogus" ＝stderr 列有效名稱、exit 2
    ec, out = run_ommd(bin_path, ["--tools", "bogus"])
    if ec == 2 and "Read" in out and "Write" in out and "Edit" in out:
        ok("R04-2", '--tools "bogus" exit 2 且 stderr 列有效工具名')
    else:
        ng("R04-2", f'--tools "bogus" 期望 exit 2 且列有效工具名，實際 exit={ec}')

    # AC-250-R01：總表列齊 9 種 Claude Code 內建工具
    try:
        with open(REQ, encoding="utf-8", errors="replace") as f:
            req = f.read()
    except OSError:
        req = ""
        ng("R01", "REQ-250 檔案不可讀")
    if req and re.search(
        r"Read.*Write.*Edit.*Bash.*Glob.*Grep.*WebFetch.*TodoWrite.*NotebookEdit", req, re.S
    ):
        ok("R01", "REQ-250 §2 總表列齊 9 種內建工具")
    else:
        if req:
            ng("R01", "REQ-250 §2 未列齊 9 種內建工具")

    # AC-250-R03：工具非預設啟用（預設僅 bash + 非重疊內建，不含 Read/Write/Edit/Glob/Grep/WebFetch）
    if req and re.search(r"非預設啟用|預設停用|--tools default", req):
        ok("R03", "REQ-250 §4 工具非預設啟用")
    elif req:
        ng("R03", "REQ-250 §4 未規定工具非預設啟用")

    print("=== CC-ALLTOOLS qa 驗收結束 ===")
    if fail == 0:
        print("QA-ACCEPTANCE OK")
    else:
        print("QA-ACCEPTANCE FAIL")
    return fail


if __name__ == "__main__":
    sys.exit(main())
