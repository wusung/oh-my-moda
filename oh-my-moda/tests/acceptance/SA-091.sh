#!/usr/bin/env bash
# 驗收腳本 SA-091（REQ：docs/requirements/sa/REQ-071-forward-subagent-text.md，AC-071-01～05）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 5 秒。
# 2026-12-23 改寫：舊版沒有 stub，提示也不會觸發子代理；AC 02 因此在沒有子代理時也會通過，03 只要求錯誤訊息含旗標名或 requires，沒有要求指出 stream-json。
#   改為 127.0.0.1 stub：主代理呼叫 Agent 工具，子代理回 thinking＋text；以 stub 收到的子代理請求證明子代理真的執行。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-091 <<'PY'
import json, sys
sys.path.insert(0, sys.argv[3])
import qa_lib
from qa_lib import *
SUB, TXT, THK = "QA091-SUBTASK", "QA091-SUB-TEXT", "QA091-SUB-THINK"
def issub(r): return text_of(r["req"]["messages"][0].get("content")).strip().startswith(SUB)
def multi(self, blks):
    """一次送出多個內容區塊（qa_lib 的 stub 只支援一個，thinking 需要自己寫 SSE）。"""
    self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
    ev = [("message_start", {"message": {"id": "msg_sub", "type": "message", "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})]
    for i, (st, ds) in enumerate(blks):
        ev += [("content_block_start", {"index": i, "content_block": st})] + [("content_block_delta", {"index": i, "delta": d}) for d in ds] + [("content_block_stop", {"index": i})]
    ev += [("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]
    for e, d in ev: self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode())
class H(qa_lib.Handler):
    def do_POST(self):
        import io
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)); req = json.loads(raw or b"{}")
        r = {"req": req}
        if req.get("messages") and issub(r) and req.get("stream"):
            with LOCK: REQS.setdefault(self.path.split("/")[1], []).append(dict(r, last=SUB, results=[]))
            return multi(self, [({"type": "thinking", "thinking": ""}, [{"type": "thinking_delta", "thinking": THK}, {"type": "signature_delta", "signature": "sig"}]), ({"type": "text", "text": ""}, [{"type": "text_delta", "text": TXT}])])
        self.rfile = io.BytesIO(raw); super().do_POST()
SERVER.RequestHandlerClass = H
def main(r):
    if issub(r): return {"text": TXT}
    if any(b.get("type") == "tool_result" for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict)): return {"text": "QA091-MAIN-DONE"}
    m = re.search(r"TYPE=(\S+)", r["last"])
    return {"tool": "Agent", "input": dict({"description": "qa091", "prompt": SUB + " say hi"}, **({"subagent_type": m.group(1)} if m else {}))}
F = "--forward-subagent-text"; S = ("--output-format", "stream-json"); BY = ("--permission-mode", "bypassPermissions")
def go(tag, *a, answer=main):
    c = Case(tag, answer); c.run(*a); c.ev = []
    for l in c.out.splitlines():
        try: c.ev.append(json.loads(l))
        except ValueError: pass
    c.nsub = sum(issub(r) for r in c.reqs)
    pid = lambda e: e.get("parent_tool_use_id") or (e.get("message") or {}).get("parent_tool_use_id")
    c.fwd = [(pid(e), e) for e in c.ev if e.get("type") in ("assistant", "user") and pid(e)]
    c.ids = {b["id"] for e in c.ev if e.get("type") == "assistant" for b in e["message"].get("content") or [] if isinstance(b, dict) and b.get("type") == "tool_use"}
    return c
def ac12():
    c = go("a1", "-p", *S, *BY, F, "delegate please"); body = [e for _, e in c.fwd if TXT in json.dumps(e)]
    check("1", c.rc == 0 and c.nsub >= 1 and body and all(p in c.ids for p, _ in c.fwd), "rc=%s；子代理請求 %d 次；帶 parent_tool_use_id 的訊息 %d 則，值=%s，流中 tool_use id=%s；內容「%s」" % (c.rc, c.nsub, len(c.fwd), sorted({p for p, _ in c.fwd}), sorted(c.ids), one(json.dumps(body[:1], ensure_ascii=False), 260)))
    info("1-thinking", "子代理回了 thinking「%s」；轉發訊息含 thinking=%s（FR-071-01，AC 沒有明寫）" % (THK, THK in json.dumps([e for _, e in c.fwd])))
    d = go("a2", "-p", *S, *BY, "delegate please"); leak = [e for e in d.ev if e.get("type") == "assistant" and (TXT in json.dumps(e) or THK in json.dumps(e))]
    check("2", d.rc == 0 and d.nsub >= 1 and not d.fwd and not leak and "QA091-MAIN-DONE" in d.out, "rc=%s；子代理請求 %d 次；帶 parent_tool_use_id 的訊息 %d 則；子代理內文外洩 %d 則；主代理有完成=%s" % (d.rc, d.nsub, len(d.fwd), len(leak), "QA091-MAIN-DONE" in d.out))
def types():
    # 各 subagent_type 能不能啟動子代理（D-050；不計入本項 AC）
    r = {t: go("t-" + t, "-p", *S, *BY, F, "delegate TYPE=" + t) for t in ("general-purpose", "explore", "claude")}
    info("types", "；".join("%s：子代理請求 %d、轉發 %d「%s」" % (t, c.nsub, len(c.fwd), one("".join(text_of(b.get("content")) for q in c.reqs for b in q["results"]), 90)) for t, c in r.items()))
def ac3():
    c = go("a3", "-p", "--output-format", "json", *BY, F, "hi"); t = c.out + c.err
    check("3", c.rc != 0 and F in t and "stream-json" in t and "unexpected argument" not in t and not c.reqs, "rc=%s「%s」；送出請求 %d" % (c.rc, one(t), len(c.reqs)))
def ac4():
    c = go("a4", *S, F, "hi"); t = c.out + c.err; k = go("a4k", *S, "hi"); u = k.out + k.err
    # REQ-071 FR-071-03：沒有 --print 時要非零退出並有明確錯誤；AC-071-04：不得 panic。不加旗標的 rc 取決於資料夾信任（D-114），不與它比較
    check("4", "panicked" not in t and c.rc not in (0, 101, 124, 134) and "unexpected argument" not in t and F in t and F not in u, "加旗標 rc=%s「%s」；對照（不加旗標）rc=%s「%s」；panic=%s" % (c.rc, one(t, 160), k.rc, one(u, 160), "panicked" in t))
def ac5():
    ans = lambda r: {"text": "QA091-PLAIN"}
    def norm(c):
        """去掉每次執行都不同的欄位（id、時間、耗時、路徑），保留事件順序與內容。"""
        def f(x):
            if isinstance(x, dict): return {k: "*" if re.search(r"(^|_)(id|uuid|ms|cwd|time|timestamp)$", k) and k != "parent_tool_use_id" else f(v) for k, v in x.items()}
            return [f(v) for v in x] if isinstance(x, list) else x
        return [f(e) for e in c.ev]
    a = go("a5", "-p", *S, *BY, F, "plain", answer=ans); b = go("a5n", "-p", *S, *BY, "plain", answer=ans); x, y = norm(a), norm(b)
    check("5", a.rc == b.rc == 0 and len(x) >= 3 and x == y and "QA091-PLAIN" in a.out and not a.fwd, "rc=%s／%s；事件序列 %s／%s；正規化後相同=%s" % (a.rc, b.rc, [e.get("type") for e in x], [e.get("type") for e in y], x == y))
par([ac12, types, ac3, ac4, ac5], 4)
finish()
PY
