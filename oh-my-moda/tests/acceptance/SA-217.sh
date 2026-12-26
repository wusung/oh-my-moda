#!/usr/bin/env bash
# 驗收腳本 SA-217（docs/requirements/sa/REQ-217-agent-prompt.md，AC-217-01～05）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。`ommd agent-prompt <代理> <提示詞>` 送到指定代理並顯示回應，不影響主工作階段。約 5 秒。
# 2026-12-23 改寫：原腳本沒有載入 reviewer（REQ 的前提是「代理已載入」）也沒有 stub，AC-217-03 以讀原始碼帶過，且使用已不存在的 --label 旗標；
#   改為 --agents 載入自訂代理＋127.0.0.1 stub（/chat/completions），逐條看實際送出的請求。
# 2026-12-25 條件變更（REQ-217 FR-217-03 名稱部分比對、AC-217-04 多符合）：新增 5a／5b（載入 code-auditor 後 `audit` 結束碼 1、列出名稱、不送請求）；4c 改為檢核 label 欄位不參與比對。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-217 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
CHAT = {}   # 情境 → agent-prompt 送出的請求（它走 POST <base>/chat/completions，主工作階段走 /v1/messages）
anthropic = Handler.do_POST
def post(self):
    if not self.path.endswith("/chat/completions"): return anthropic(self)
    # ommd 把整串訊息轉成 JSON 字串，放進單一 user 訊息；不要求 role，只要送出的內容含代理的 prompt 就算有用到
    raw = self.rfile.read(int(self.headers.get("content-length") or 0)).decode("utf-8", "replace"); req = json.loads(raw)
    raw = json.dumps(req, ensure_ascii=False); who = re.search(r"QA-SYS-[A-Z]+", raw)
    with LOCK: CHAT.setdefault(self.path.split("/")[1], []).append({"raw": raw, "roles": [m.get("role") for m in req.get("messages") or []]})
    self._json({"id": "c1", "object": "chat.completion", "model": req.get("model"), "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2},
                "choices": [{"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": "REPLY-FROM-" + (who[0] if who else "UNKNOWN")}}]})
Handler.do_POST = post
AG = json.dumps([{"name": "reviewer", "description": "審查", "prompt": "You are QA-SYS-REVIEWER."}, {"name": "sec-auditor", "description": "安全", "prompt": "You are QA-SYS-AUDITOR.", "label": "vault"}], ensure_ascii=False)
Q = "檢查這段程式碼是否有漏洞"
def ask(c, target, q, pre=("--agents", AG)):
    n = len(CHAT.get(c.tag, [])); c.run(*pre, "agent-prompt", target, q); return CHAT.get(c.tag, [])[n:]
def show(c, r): return "rc=%s、請求 %d 則（含代理 prompt=%s）、stdout=%r、stderr=%r" % (c.rc, len(r), (re.findall(r"QA-SYS-[A-Z]+", r[0]["raw"]) or "沒有") if r else "無請求", one(c.out, 120), one(c.err, 200))
def hit(c, r, who, q): return c.rc == 0 and len(r) == 1 and "QA-SYS-" + who in r[0]["raw"] and q in r[0]["raw"] and c.out.strip() == "REPLY-FROM-QA-SYS-" + who
c = Case("a1"); r = ask(c, "reviewer", Q)
roles = r[0]["roles"] if r else []
check("1", hit(c, r, "REVIEWER", Q), "已載入 reviewer，`agent-prompt reviewer \"%s\"` → %s、提示詞有送到=%s" % (Q, show(c, r), bool(r) and Q in r[0]["raw"]))
r = ask(c, "code-review", "QA-BUILTIN"); d = ask(c, "default", "QA-BUILTIN"); sy = r[0]["raw"] if r else ""; dy = d[0]["raw"] if d else ""
check("1b", "You are a code reviewer" in sy and "You are a code reviewer" not in dy and dy, "對照：內建代理有用到自己的 prompt：code-review 的請求含「You are a code reviewer」=%s、default 的含=%s；請求的訊息角色=%s" % ("You are a code reviewer" in sy, "You are a code reviewer" in dy, roles))
c = Case("a2"); r = ask(c, "nonexistent", "test"); m = re.search(r"not found|不存在|找不到", c.err)
check("2a", c.rc != 0 and not r and m and "nonexistent" in c.err, "`agent-prompt nonexistent \"test\"` → " + show(c, r))
r = ask(c, "reviewer", Q, pre=())
check("2b", c.rc != 0 and not r and "not found" in c.err and "reviewer" in c.err, "對照：沒有載入 reviewer 時 → " + show(c, r))
# 3：主工作階段、memory 都不得出現 agent-prompt 的內容
c = Case("a3"); U = "11111111-2222-4333-8444-555555555555"
c.run("--session-id", U, "-p", "QA-MAIN-FIRST"); c.run("memory", "list"); mem0 = (c.rc, c.out)
def grep(w): return subprocess.run(["grep", "-rl", w, c.home, c.proj], stdout=subprocess.PIPE).stdout.decode().replace(c.d, "").split()
r = ask(c, "reviewer", "QA-ASK-SECRET"); r2 = ask(c, "reviewer", "QA-ASK-SECRET", pre=("--agents", AG, "--session-id", U))
sent = [show(c, x) for x in (r2,)][0]; c.run("memory", "list"); mem1 = (c.rc, c.out); left = grep("QA-ASK-SECRET") + grep("REPLY-FROM-QA-SYS")
n = len(c.reqs); c.run("--resume", U, "-p", "QA-MAIN-SECOND"); h = json.dumps(c.reqs[n]["req"]["messages"], ensure_ascii=False) if len(c.reqs) > n else ""
check("3a", len(r) == 1 and len(r2) == 1 and "QA-MAIN-FIRST" in h and "QA-MAIN-SECOND" in h and "QA-ASK-SECRET" not in h and "REPLY-FROM" not in h,
      "主工作階段先對話、再 agent-prompt 兩次（第二次帶同一個 --session-id：%s），接著 --resume → 請求含原對話=%s、含 agent-prompt 的提示或回應=%s" % (sent, "QA-MAIN-FIRST" in h, "QA-ASK-SECRET" in h or "REPLY-FROM" in h))
check("3b", len(r) == 1 and mem0 == mem1 and mem0[0] == 0 and not left and grep("QA-MAIN-FIRST"), "`ommd memory list` 前後相同=%s（%s）；HOME 與專案內含 agent-prompt 內容的檔案：%s（對照：含主對話的檔案 %d 個）" % (mem0 == mem1, one(mem0[1], 80) or "空", left or "無", len(grep("QA-MAIN-FIRST"))))
c = Case("a4"); r = ask(c, "sec-auditor", "QA-N"); r2ok = hit(c, r, "AUDITOR", "QA-N"); s1 = show(c, r); r = ask(c, "AUDIT", "QA-L"); s2 = show(c, r)
check("4a", r2ok, "以名稱 `agent-prompt sec-auditor` → " + s1)
check("4b", hit(c, r, "AUDITOR", "QA-L"), "以標籤 `agent-prompt AUDIT`（--help 的定義：不分大小寫比對代理名稱的一部分）→ " + s2)
r = ask(c, "vault", "QA-F")
check("4c", c.rc != 0 and not r and "vault" in c.err, "代理定義另給 \"label\":\"vault\"（FR-217-03：label 欄位不參與比對）時，`agent-prompt vault` → " + show(c, r))
# 5：另載入 code-auditor。`audit` 同時符合兩個名稱（部分比對、不分大小寫、非精確）→ 結束碼 1、列出兩個名稱、不送請求；精確名稱 sec-auditor 仍成功
AG5 = json.dumps(json.loads(AG) + [{"name": "code-auditor", "description": "程式安全", "prompt": "You are QA-SYS-CODEAUD."}], ensure_ascii=False)
c = Case("a5"); r = ask(c, "audit", "QA-M", pre=("--agents", AG5))
check("5a", c.rc == 1 and not r and "code-auditor" in c.err and "sec-auditor" in c.err, "已載入 code-auditor 與 sec-auditor，`agent-prompt audit` → " + show(c, r))
r = ask(c, "sec-auditor", "QA-N2", pre=("--agents", AG5))
check("5b", hit(c, r, "AUDITOR", "QA-N2"), "同時載入 code-auditor 時，`agent-prompt sec-auditor` → " + show(c, r))
print("SKIP 5 cargo test --workspace：由 CI 判定，不在本腳本執行", flush=True)
finish()
PY
