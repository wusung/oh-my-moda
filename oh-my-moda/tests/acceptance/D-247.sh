#!/usr/bin/env bash
# 驗收腳本 D-247（條文：docs/requirements/backlog.md 的 D-247 列；沒有 REQ）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 30 秒。需要 tmux。
# stub 控制回覆串流的停頓點；子代理的 PostToolUse hook 等 proj/go 出現後輸出不能採用的 updatedToolOutput，ommd 因此印一次警告。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-247 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

EV = {}      # (tag, 名稱) → Event
SCEN = {}    # tag → 情境


def ev(tag, name):
    with LOCK:
        return EV.setdefault((tag, name), threading.Event())


def paras(a, b):
    return "".join("第%02d段。\n\n" % i for i in range(a, b))


def reply(h):
    req = json.loads(h.rfile.read(int(h.headers.get("content-length") or 0)) or b"{}")
    tag = h.path.split("/")[1]
    sc = SCEN[tag]
    msgs = req.get("messages") or [{}]
    sub = "QASUB" in text_of(msgs[0].get("content"))
    who = "sub" if sub else "main"
    n = len([1 for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
    with LOCK:
        REQS.setdefault(tag, []).append({"who": who, "n": n, "req": req, "results": []})
    name = lambda w: next(t["name"] for t in req.get("tools") or [] if t["name"].lower() == w)
    bash = lambda: ("tool", name("bash"), {"command": "echo hi", "description": "qa"})
    if sc["kind"] == "bash":
        steps = [bash()] if n == 0 else [("text", "STUB-DONE")]
    elif sub:
        steps = [bash()] if n == 0 else [("text", "SUB-DONE")]
    elif n == 0:
        SCEN[tag]["agent_props"] = sorted(next(t for t in req["tools"] if t["name"] == "Agent")["input_schema"]["properties"])
        steps = [("tool", name("agent"), {"description": "check", "subagent_type": "general-purpose", "prompt": "QASUB run echo hi"})]
    elif sc["kind"] == "stream":
        steps = [("text", paras(0, 6)), ("wait", "e1"), ("text", paras(6, 12)), ("wait", "e2"), ("text", "STUB-DONE")]
    else:
        steps = [("text", "STUB-DONE")]
    base = {"id": "msg_%d" % time.time_ns(), "type": "message", "role": "assistant", "model": "moda", "stop_sequence": None}
    usage = {"input_tokens": 1, "output_tokens": 1}
    tool = steps and steps[-1][0] == "tool"
    stop = "tool_use" if tool else "end_turn"

    def wait(s):
        ev(tag, s[1]).wait(40)
    if not req.get("stream"):
        for s in steps:
            if s[0] == "wait":
                wait(s)
        content = [{"type": "tool_use", "id": "toolu_%d" % time.time_ns(), "name": steps[-1][1], "input": steps[-1][2]}] if tool else [{"type": "text", "text": "".join(s[1] for s in steps if s[0] == "text")}]
        return h._json(dict(base, content=content, stop_reason=stop, usage=usage))
    try:
        h.send_response(200); h.send_header("content-type", "text/event-stream"); h.end_headers(); h.close_connection = True

        def send(e, d):
            h.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); h.wfile.flush()
        send("message_start", {"message": dict(base, content=[], stop_reason=None, usage=usage)})
        if tool:
            send("content_block_start", {"index": 0, "content_block": {"type": "tool_use", "id": "toolu_%d" % time.time_ns(), "name": steps[-1][1], "input": {}}})
            send("content_block_delta", {"index": 0, "delta": {"type": "input_json_delta", "partial_json": json.dumps(steps[-1][2])}})
        else:
            send("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}})
            for s in steps:
                if s[0] == "text":
                    send("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": s[1]}})
                else:
                    wait(s)
        send("content_block_stop", {"index": 0})
        send("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}})
        send("message_stop", {})
    except (BrokenPipeError, ConnectionResetError):
        pass


Handler.do_POST = reply
DRAFT = "草稿文字測試"
flat = lambda s: re.sub(r"\s+", "", s)


def case(tag, kind, warn=True):
    out = {"hookSpecificOutput": {"hookEventName": "PreToolUse" if warn else "PostToolUse", "updatedToolOutput": {"stdout": "x", "stderr": "", "interrupted": False, "isImage": False}}}
    cmd = "for i in $(seq 1 300); do [ -f go ] && break; sleep 0.05; done; echo '%s'; touch hooked" % json.dumps(out)
    c = Case(tag, env={"OMMD_TRUST_WORKSPACE": "1"}, user={"permissions": {"allow": ["Bash(echo hi)"]}, "hooks": {"PostToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": cmd}]}]}})
    SCEN[tag] = {"kind": kind, "proj": c.proj}
    return c


def print_mode(tag, kind, warn=True):
    c = case(tag, kind, warn)
    put(c.proj + "/go", "")
    return c.run("-p", "go", t=90)


# ---------- -p ----------
ref = {}
for key, kind in (("P-子代理", "fg"), ("P-Bash", "bash")):
    c = print_mode("p" + kind, kind)
    w = [l for l in c.err.splitlines() if "is ignored" in l]
    ref[kind] = w[0] if w else "warning-not-seen"
    check(key, c.rc == 0 and len(w) == 1 and "updatedToolOutput" in w[0] and "updatedToolOutput" not in c.out and "is ignored" not in c.out and "STUB-DONE" in c.out,
          "-p：stderr 警告 %d 則「%s」；stdout=%s；rc=%s" % (len(w), w[0] if w else one(c.err), one(c.out, 80), c.rc))
k = print_mode("pk", "fg", warn=False)
info("前提", "Agent 工具的參數（沒有 run_in_background，模型無法啟動背景子代理）：%s" % SCEN["pk"].get("agent_props"))
check("P-對照", "is ignored" not in k.err + k.out and "STUB-DONE" in k.out, "只把 hookEventName 改為 PostToolUse：沒有警告")


# ---------- 互動 ----------
def is_div(l):
    return len(l.strip()) > 20 and set(l.strip()) <= set("─")


def bottom(c):
    """可見畫面的底部區：(分隔線數, 輸入列, 最後幾列)。"""
    ls = c.tm("capture-pane", "-p", "-J", "-t", c.tag).rstrip("\n").split("\n")
    inp = [l for l in ls if re.match(r"\s*❯", l)]
    return sum(map(is_div, ls)), inp[-1] if inp else "", [l for l in ls if l.strip()][-4:]


def analyse(c, kind, segs):
    s = c.screen()
    lines = s.split("\n")
    # 完整性：與 -p 的同一則訊息比較（hook 名稱部分相同）
    warning = flat(ref[kind])
    full = flat(s).count(warning)
    heads = [l for l in lines if "warning:" in l]
    own = len(heads) == 1 and heads[0].startswith("warning: PostToolUse hook")
    pos = [[m.start() for m in re.finditer("第%02d段。" % i, s)] for i in range(segs)]
    reply_ok = all(len(p) == 1 for p in pos) and [p[0] for p in pos] == sorted(p[0] for p in pos)
    clean_para = all(re.match(r"^\s*(● )?第\d\d段。\s*$", l) for l in lines if re.search(r"第\d\d段。", l))
    return {"full": full, "own": own, "heads": heads, "reply": reply_ok and clean_para, "counts": [len(p) for p in pos], "bottom": bottom(c)}


def start(tag, kind, warn=True):
    c = case(tag, kind, warn)
    c.tui()
    assert c.wait(r"^❯", 30), "沒有輸入列\n" + c.screen()
    c.key("go")
    return c


def judge(i, msg, a, warn=True):
    d, inp, last = a["bottom"]
    ok = d == 2 and DRAFT in inp and a["reply"] and (a["full"] == 1 and a["own"] if warn else a["full"] == 0 and not a["heads"])
    check(i, ok, "%s：完整警告 %d 次、警告行 %s；回覆段落次數 %s；分隔線 %d；輸入列「%s」；底部 %s" % (msg, a["full"], [h[:90] for h in a["heads"]], a["counts"], d, inp, [l.strip()[:60] for l in last]))


def stream(tag, warn=True):
    """子代理（前景）觸發警告後，主回覆分段串流；草稿在警告之前輸入。"""
    c = start(tag, "stream", warn)
    ok = c.wait(r"Agent \(\d+s\)", 30)
    c.tm("send-keys", "-t", c.tag, "-l", DRAFT)
    ok &= c.wait(DRAFT, 10)
    put(c.proj + "/go", "")
    ok &= c.wait("第05段", 30)
    time.sleep(0.7)
    mid = analyse(c, "fg", 6)
    ev(tag, "e1").set()
    ok &= c.wait("第11段", 20)
    time.sleep(0.7)
    mid2 = analyse(c, "fg", 12)
    ev(tag, "e2").set()
    ok &= c.wait("STUB-DONE", 20)
    time.sleep(1.5)
    return ok, mid, mid2, analyse(c, "fg", 12)


ok, mid, mid2, end = stream("st")
check("I-串流-流程", ok, "子代理警告之後主回覆分段串流，各步驟都出現")
judge("I-串流-中段", "回覆停在第 05 段（串流中）", mid)
judge("I-串流-後段", "回覆停在第 11 段（串流中）", mid2)
judge("I-串流-完成後", "回合完成後", end)
ok, mid, mid2, end = stream("stk", warn=False)
check("I-串流-對照-流程", ok, "對照：同樣步驟但 hook 輸出合法")
judge("I-串流-對照", "只把 hookEventName 改為 PostToolUse：沒有警告，其他相同", end, warn=False)
skip_msg = "串流回覆進行中由「背景」子代理觸發警告：Agent 工具沒有 run_in_background，代理定義的 background 尚未支援（usage.md），無法製造此時序"
print("SKIP I-背景串流 " + skip_msg, flush=True)


def progress(tag, kind, rx, label):
    c = start(tag, kind)
    ok = c.wait(rx, 30)
    c.tm("send-keys", "-t", c.tag, "-l", DRAFT)
    ok &= c.wait(DRAFT, 10)
    put(c.d + "/before.txt", c.screen())
    put(c.proj + "/go", "")
    ok &= c.wait("is ignored|updatedToolOutput", 20)
    ok &= c.wait("STUB-DONE", 30)
    time.sleep(1.5)
    a = analyse(c, kind, 0)
    check(label + "-流程", ok, "進度列顯示中觸發警告")
    judge(label, "進度列顯示中印出警告，完成後", a)
    stale = [l.strip() for l in c.screen().split("\n") if re.search(r"\(\d+s\)", l)]
    check(label + "-進度列", not any("warning" in l for l in stale) and not stale, "完成後畫面上的進度列殘影或與警告同列：%s" % stale)


progress("fg", "fg", r"Agent \(\d+s\)", "I-前景子代理")
progress("sh", "bash", r"⎿\s+hi", "I-主會話Bash")
finish()
PY
