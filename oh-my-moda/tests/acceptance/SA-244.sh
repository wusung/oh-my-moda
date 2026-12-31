#!/usr/bin/env bash
# 驗收腳本 SA-244（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-242-code-conventions.md，AC-242-04）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# AC-242-04 是單元測試；本腳本只做黑箱旁證：送給模型的 system prompt 是否帶 FR-242-03 的英文文字。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; cd "$SB" || exit 2
export HOME="$SB/SA-244-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" SA-244 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

LINE = "- If the conventions are unclear, follow the style of the surrounding code."
for tag, repo, files in (("n-empty", False, {}), ("g-empty", True, {}),
                         ("g-clear", True, {"a.py": "def add_numbers(a):\n  return a\n\n\ndef sub_numbers(a):\n  return a\n"})):
    c = Case(tag)
    for k, v in files.items():
        put(c.proj + "/" + k, v)
    if repo:
        subprocess.run(["git", "-C", c.proj, "init", "-q", "-b", "main"], check=True)
        if files:
            subprocess.run(["git", "-C", c.proj, "add", "-A"], check=True)
    c.run("-p", "add a function")
    s = text_of(c.reqs[0]["req"].get("system") or "") if c.reqs else ""
    seg = s[s.find("Code conventions:"):] if "Code conventions:" in s else ""
    seg = seg.split("\n\nYou are")[0][:600]
    info(tag, "段落=『%s』" % one(seg, 600))
    check("04-" + tag, c.rc == 0 and LINE in seg and "ask the user" not in seg.lower(),
          "%s：rc=%s system 含 FR-242-03 英文文字=%s；慣例段含 ask the user=%s" % (tag, c.rc, LINE in seg, "ask the user" in seg.lower()))
c = Case("bare")
c.run("--bare", "-p", "add a function")
s = text_of(c.reqs[0]["req"].get("system") or "") if c.reqs else ""
check("04-ctl", bool(c.reqs) and LINE not in s, "對照（只多 --bare，不組慣例段）：請求數=%d system 含該文字=%s" % (len(c.reqs), LINE in s))
print("SKIP 04-unit 單元測試是否存在並通過屬原始碼／CI 證據，見驗收檔", flush=True)
finish()
PY
