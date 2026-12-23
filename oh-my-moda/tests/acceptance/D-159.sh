#!/usr/bin/env bash
# 驗收腳本 D-159（defect；依據 docs/requirements/backlog.md D-159 列；/home/ubuntu/Workspace/oh-my-moda/handoff/SA-095-model-criteria-qa.md 文末 pm 段）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。互動輸入 /output-style <風格> 後，目前會話的下一則請求就要套用。
# 1～4 由 SA-095.sh 的 1d 移來，斷言不變；5 為切回 Default。模型是 127.0.0.1 stub，只看 ommd 送出的請求。約 10 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
# 固定 SHELL：tmux 以它啟動程式；fish／dash 不 exec 時 timeout 會落在背景行程群組，收不到按鍵
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-159 <<'PY'
import json, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
c = Case("tui").tui()
f = c.proj + "/.claude/settings.local.json"
def style():
    try: return json.load(open(f)).get("outputStyle")
    except (OSError, ValueError) as e: return "（%s）" % type(e).__name__
def switch(name, want):
    """輸入指令；回傳指令期間 stub 收到的請求數（應為 0）。"""
    n = len(c.reqs); c.key("/output-style " + name)
    end = time.time() + 10
    while time.time() < end and style() != want: time.sleep(0.2)
    time.sleep(1.5)                      # 若指令被當成提示送出，留時間讓 stub 收到
    return len(c.reqs) - n
def ask(mark):
    """送一則訊息，回傳該則請求的 system prompt；沒收到為 None。"""
    n = len(c.reqs); c.key(mark + " hello"); end = time.time() + 20
    while time.time() < end:
        m = [r for r in c.reqs[n:] if mark in r["last"]]
        if m: time.sleep(1.5); return text_of(m[0]["req"].get("system"))
        time.sleep(0.1)
def concise(s): return bool(re.search(r"^Output style \(Concise\):", s or "", re.M)) and "Answer a single question in 1-3 sentences" in s
if not c.wait(PROMPT):
    check("0", False, "互動模式未出現輸入提示；畫面：" + c.screen()[-300:])
else:
    e1 = switch("concise", "Concise"); st = style(); s1 = ask("QA-CONCISE-NEXT")
    e2 = switch("default", "Default"); st2 = style(); s2 = ask("QA-DEFAULT-NEXT")
    check("1", st == "Concise", "/output-style concise 寫入 settings.local.json：outputStyle=%s" % st)
    sent = any("/output-style" in json.dumps(r["req"].get("messages"), ensure_ascii=False) for r in c.reqs)
    check("2", e1 == 0 and e2 == 0 and not sent, "/output-style 指令沒有送給模型：指令期間請求 %d、%d 則，後續訊息含指令文字=%s" % (e1, e2, sent))
    check("3", s1 is not None, "stub 收到切換後的下一則請求=%s" % (s1 is not None))
    check("4", concise(s1), "切到 Concise 後，下一則請求的 system prompt 含 Concise 區段=%s" % concise(s1))
    check("5", concise(s1) and s2 is not None and "Output style (Concise)" not in s2 and "1-3 sentences" not in s2,
          "切回 Default 後，下一則請求不含 Concise 區段：收到請求=%s、含區段=%s、前提（切換後曾含區段）=%s；outputStyle=%s" % (s2 is not None, concise(s2), concise(s1), st2))
    if FAIL: info("畫面", c.screen()[-900:])
finish()
PY
