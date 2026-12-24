#!/usr/bin/env bash
# 驗收腳本 SA-210 #4（交接單 V0110RC1-D-105-SA-210-accept-qa.md 第 4 項）：--resume 恢復會話後，第一個回合的進度列 token 數只算該回合，不沿用上一個會話的數字。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 60 秒。
# 做法：會話 1（--session-id 固定 UUID）回合 1 回報 3000 輸出 token 並保持 8 秒；離開後以 --resume 恢復同一 UUID，回合 2 回報 120 token 並保持 8 秒。
#       對照：回合 1 必須顯示 ≥ 3000（證明量測有效）；回合 2 所有進度列的 token 數必須 ≤ 120 且出現 120。
#       127.0.0.1 假端點；tmux 120x40；取樣每 0.25 秒。
SHELL=/bin/bash exec python3 -I - "$1" "${2:-ommd}" "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)" SA-210-resume <<'PY'
import sys, os, re, time, json, uuid
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾；沒有 D-114 的版本會忽略
if re.search(r"oh-my-moda-cli 0\.[1-9]\.", VERSION):
    print("SKIP all 本輪功能自 v0.10.0-rc.5 起才有，%s 不適用" % VERSION); finish()
PLAN = {}
def do_POST(self):
    req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"); tag = self.path.split("/")[1]
    with LOCK: mine = bool(req.get("tools") and PLAN.get(tag)); steps = PLAN[tag].pop(0) if mine else [("text", 0, "STUB-SIDE")]
    if not req.get("stream"):
        return self._json({"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [{"type": "text", "text": "STUB-SIDE"}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
    self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
    def out(t, **d): self.wfile.write(("event: %s\ndata: %s\n\n" % (t, json.dumps(dict(d, type=t)))).encode()); self.wfile.flush()
    try:
        out("message_start", message={"id": "msg_%d" % time.time_ns(), "type": "message", "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}})
        usage = next((s[1] for s in steps if s[0] == "usage"), 5); i = 0
        for s in steps:
            if s[0] == "text":
                out("content_block_start", index=i, content_block={"type": "text", "text": ""})
                out("content_block_delta", index=i, delta={"type": "text_delta", "text": s[2]}); out("content_block_stop", index=i); i += 1
                time.sleep(s[1])
        out("message_delta", delta={"stop_reason": "end_turn", "stop_sequence": None}, usage={"output_tokens": usage})
        time.sleep(sum(s[1] for s in steps if s[0] == "hold")); out("message_stop")
    except (BrokenPipeError, ConnectionResetError): pass
Handler.do_POST = do_POST
SYM = "·✢*✶✻✽"
RUN = re.compile(r"^[%s] \S+… \((?:\d+m )?\d+s · ↓ (\d{1,3}|\d+\.\dk) tokens" % SYM)
def tokn(x):
    return int(round(float(x[:-1]) * 1000)) if x.endswith("k") else int(x)
def turn(c, text, plan, hold_s=8):
    """送出一回合，取樣進度列，回傳觀察到的 token 數列表。"""
    PLAN[c.tag] = [plan]
    c.tm("send-keys", "-t", c.tag, "-l", text); time.sleep(.3); c.tm("send-keys", "-t", c.tag, "Enter")
    seen = []; t0 = time.time()
    while time.time() - t0 < hold_s + 15:
        for x in c.screen().split("\n"):
            m = RUN.match(x.rstrip())
            if m: seen.append(tokn(m[1]))
        if not PLAN[c.tag] and time.time() - t0 > hold_s + 2: break
        time.sleep(.25)
    time.sleep(2)
    return seen
SID = str(uuid.uuid4())
# 會話 1
c1 = Case("r1")
c1.tui("--session-id", SID, "--permission-mode", "bypassPermissions")
up1 = c1.wait(PROMPT, 30); time.sleep(.5)
s1 = turn(c1, "QA-first", [("text", 0.2, "FIRST-REPLY"), ("usage", 3000), ("hold", 8)])
c1.tm("send-keys", "-t", "r1", "-l", "/exit"); time.sleep(.3); c1.tm("send-keys", "-t", "r1", "Enter"); time.sleep(3)
# 會話 2：恢復同一 UUID（新 tmux 會話，相同隔離 HOME 與工作目錄）
c2 = Case("r2", None, None)
# 與會話 1 共用隔離 HOME 與專案目錄，才能以 --resume 找到該會話
c2.home, c2.proj, c2.d = c1.home, c1.proj, c1.d
c2.env = dict(c1.env, OMMD_BASE_URL=URL + "/r2")   # 端點路徑需對應本情境的標籤，否則假端點會取錯回合計畫
c2.tui("--resume", SID, "--permission-mode", "bypassPermissions")
up2 = c2.wait(PROMPT, 30); time.sleep(.5)
s2 = turn(c2, "QA-second", [("text", 0.2, "SECOND-REPLY"), ("usage", 120), ("hold", 8)])
print("  會話1 up=%s 觀察 %s" % (up1, sorted(set(s1))), flush=True)
print("  會話2（resume）up=%s 觀察 %s" % (up2, sorted(set(s2))), flush=True)
check("4a", up1 and max(s1, default=0) >= 3000, "對照：會話 1 回合的進度列 token 數達 3000（觀察最大值 %s）" % (max(s1, default=0),))
check("4b", up2 and s2 and max(s2) == 120, "恢復後第一個回合的進度列 token 數為 120（觀察最大值 %s，取樣 %d 次）" % (max(s2, default=0), len(s2)))
check("4c", up2 and s2 and all(v <= 120 for v in s2), "恢復後回合的所有進度列 token 數都不超過 120（不沿用 3000）：%s" % (sorted(set(s2)),))
finish()
PY
