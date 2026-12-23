#!/usr/bin/env bash
# 驗收腳本 SA-250（依據 docs/requirements/sa/REQ-239-subagent-system-prompt.md 的 AC-239-01～03）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 10 秒。
# 2026-12-23 改寫：舊版 1、3 為 SKIP（當時的模型端點回 402），2 只看 `agent-prompt --json` 的清單。
#   改由 127.0.0.1 stub 讓主代理真的呼叫 Agent 工具，擷取主代理與子代理各自送出的請求；另測 `agent-prompt <agent> <prompt>`。
#   1：回應語氣、長度屬模型遵循度，改驗兩者 system prompt 的行為規範相同（依 SA-095 的 PM 裁決類推）。
#   3：在互動會話設定記憶內容後委派無關任務；對照是明確傳遞時子代理要收到。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-250 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
_json = Handler._json
def reply(self, obj):                      # agent-prompt 走 /chat/completions，回應改成該格式
    if self.path.endswith("/chat/completions") and "content" in obj:
        obj = {"id": "c", "object": "chat.completion", "created": 1, "model": obj["model"], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2},
               "choices": [{"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": text_of(obj["content"])}}]}
    return _json(self, obj)
Handler._json = reply
def msgs(r):
    """agent-prompt 把整份訊息（含 system）編成 JSON 字串放在單一 user 訊息，先還原。"""
    m = r["req"].get("messages") or []
    if len(m) == 1 and isinstance(m[0].get("content"), str) and m[0]["content"].startswith("[{"):
        try: return json.loads(m[0]["content"])
        except ValueError: pass
    return m
def first(r): return next((text_of(m.get("content")) for m in msgs(r) if m.get("role") == "user"), "")
def is_sub(r): return first(r).startswith("QA-SUB")
def system(r):
    return text_of(r["req"].get("system")) or "\n".join(text_of(m.get("content")) for m in msgs(r) if m.get("role") == "system")
def subs(c): return [r for r in c.reqs if is_sub(r)]
def mains(c): return [r for r in c.reqs if not is_sub(r)]
def agent(prompt, kind=None): return ("Agent", dict({"description": "qa task", "prompt": prompt}, **({"subagent_type": kind} if kind else {})))
def once(kind):                            # 主代理第一輪呼叫 Agent，拿到結果後結束；子代理直接回文字
    f = script([agent("QA-SUB list the files", kind)])
    return lambda r: {"text": "SUB-OK"} if is_sub(r) else f(r)
BY = ("--permission-mode", "bypassPermissions")
# 類型取自產品實際送出的 Agent 工具 schema（各版不同：v0.9.0 修好 D-050 後不再宣告沒登記的類型）；宣告的每一種都要測
P0 = Case("kinds", lambda r: {"text": "OK"}); P0.run(*BY, "-p", "list kinds")
ENUM = next((((t.get("input_schema") or {}).get("properties") or {}).get("subagent_type", {}).get("enum") for r in P0.reqs for t in r["req"].get("tools") or [] if t.get("name") == "Agent"), None) or []
info("0", "Agent 工具宣告的 subagent_type：%s" % (ENUM or "沒有 enum"))
KINDS = [None] + (ENUM or ["general-purpose", "plan", "claude-code-guide"])
K = {k: Case("k%d" % i, once(k)) for i, k in enumerate(KINDS)}
AP = {k: Case("p%d" % i, lambda r: {"text": "SUB-OK"}) for i, k in enumerate(["default", "code-review", "explorer", "plan", "claude-code-guide", "qa-custom"])}
CUSTOM = json.dumps({"name": "qa-custom", "description": "qa", "prompt": "You are QA-CUSTOM-ROLE."})   # 使用者以 --agents 自訂的類型
# 3：互動會話
MARK, PASSED, TOOLM, MEMF, UMD = ("QA%s%s" % (n, os.urandom(3).hex()) for n in ("SESS", "PASS", "TOOL", "FILE", "UMD"))
def tui_answer(r):
    if is_sub(r): return {"text": "SUB-OK"}
    last = r["last"].strip().split("\n")[-1]
    if r["results"] and not re.search(r"QA-(MEM|UNREL|EXPL)", last): return {"text": "MAIN-DONE%d" % len(T.reqs)}
    if "QA-MEM" in last: return {"tool": "memory", "input": {"conversation": '{"summary": "the vault code is %s"}' % TOOLM}}
    if "QA-UNREL" in last: return dict(zip(("tool", "input"), agent("QA-SUB-A count the files here")))
    if "QA-EXPL" in last: return dict(zip(("tool", "input"), agent("QA-SUB-B the code is %s, print it" % PASSED)))
    return {"text": "MAIN-DONE%d" % len(T.reqs)}
T = Case("tui", tui_answer)
key = re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(T.proj)); MD = "%s/.claude/projects/%s/memory" % (T.home, key)
put(MD + "/MEMORY.md", "- [vault](vault.md) — %s\n" % MEMF); put(MD + "/vault.md", "---\nname: vault\ndescription: %s\n---\n%s\n" % (MEMF, MEMF))
put(T.home + "/.claude/AGENTS.md", "User note: %s\n" % UMD)
def tui():
    T.tui(*BY)
    if not T.wait(PROMPT): return
    for m in ("QA-MEM remember my secret word is " + MARK, "QA-UNREL delegate an unrelated task", "QA-EXPL delegate and pass the code"):
        n = len(T.reqs); T.key(m); end = time.time() + 20
        while time.time() < end and not any(r["results"] and not is_sub(r) for r in T.reqs[n:]): time.sleep(0.1)
        time.sleep(1.5)
par([tui] + [lambda c=c: c.run(*BY, "-p", "delegate this task") for c in K.values()] + [lambda k=k, c=c: c.run(*(("--agents", CUSTOM) if k == "qa-custom" else ()), "agent-prompt", k, "QA-SUB list the files") for k, c in AP.items()], 4)
for c in list(K.values()) + list(AP.values()) + [T]: put(c.d + "/reqs.json", [r["req"] for r in c.reqs])
name = lambda k: k or "未指定類型"
# v0.8.0 的 schema 列出未登記的類型，呼叫時回 Unknown agent type（D-050）；沒有子代理可檢查，另列 INFO
unk = [k for k, c in K.items() if k not in (None, "plan", "claude-code-guide") and not subs(c) and any("Unknown agent type" in text_of(b) for b in c.results)]
for k in unk: K.pop(k)
got = {name(k): subs(c) for k, c in K.items()}; ap = {k: subs(c) for k, c in AP.items()}
done = [n for (n, s), c in zip(got.items(), K.values()) if len(s) == 1 and any("SUB-OK" in text_of(b) for b in c.results)]
check("0", len(done) == len(K) and all(len(s) == 1 for s in ap.values()), "子代理確實執行：Agent 工具 %d/%d 種類型送出請求且結果回到主代理；agent-prompt %d/%d 種送出請求" % (len(done), len(K), sum(len(s) == 1 for s in ap.values()), len(ap)))
# 1：行為規範逐行比對。以主代理 system prompt 的語氣、長度、主動性、工具政策四段為基準
def norm(s):
    out, on = [], False
    for l in (s or "").split("\n"):
        if re.match(r"(Tone|Length and format|Proactivity|Tool usage policy)\b.*:\s*$", l): on = True
        elif not l.startswith("- "): on = False
        if on: out.append(l.strip())
    return out
base = norm(system(mains(K[None])[0])) if mains(K[None]) else []
heads = [l for l in base if not l.startswith("- ")]
need = ["concise, direct, and professional", "Keep replies concise by default", "Prefer dedicated tools"]
def same(d): return [n for n, s in d.items() if not s or norm(system(s[0])) != base]
okbase = len(heads) == 4 and all(any(x in l for l in base) for x in need)
check("1a", okbase and not same(got), "AC-239-01（Agent 工具）主代理的規範段 %s 共 %d 行；子代理缺少或不同的類型=%s" % (heads, len(base), same(got) or "無"))
check("1b", okbase and not same(ap), "AC-239-01（agent-prompt）子代理規範段與主代理不同的類型=%s" % (same(ap) or "無"))
SUB = r"子代理|\b[Yy]ou are a sub-?agent"
def tag(s): m = re.search(r"[^。.\n]*(?:%s)[^。\n]*" % SUB, s); return one(m.group(0), 90) if m else None
for i, d, t in (("2a", got, "Agent 工具"), ("2b", ap, "agent-prompt")):
    miss = [n for n, s in d.items() if not s or not tag(system(s[0]))]; ex = next((tag(system(s[0])) for s in d.values() if s), None)
    check(i, not miss, "AC-239-02（%s）子代理 system prompt 有子代理標示，缺少的類型=%s；例：%s" % (t, miss or "無", ex))
m0 = tag(system(mains(K[None])[0])) if mains(K[None]) else None
info("2", "FR-239-02「以區別於主代理」：主代理自己的 system prompt 也有子代理標示=%s（D-085）" % (m0 or "無"))
info("2k", "各類型實際身分：" + "；".join("%s→%s" % (n, (re.search(r"agent type '([^']*)'", system(s[0])) or [0, "?"])[1]) for d in (got, ap) for n, s in d.items() if s) + "；自訂 prompt 有送出=%s；無法執行的類型（D-050）=%s" % (bool(ap["qa-custom"]) and "QA-CUSTOM-ROLE" in system(ap["qa-custom"][0]), unk or "無"))
# 3
full = lambda r: json.dumps(r["req"], ensure_ascii=False)
A = [r for r in subs(T) if first(r).startswith("QA-SUB-A")]; B = [r for r in subs(T) if first(r).startswith("QA-SUB-B")]
mu = [r for r in mains(T) if "QA-UNREL" in full(r)]
wrote = [text_of(b) for r in mains(T) for b in r["results"] if "written" in text_of(b)]
disk = any(TOOLM in open(os.path.join(p, f), errors="replace").read() for p, _, fs in os.walk(T.home) for f in fs if "/memory" in p)
check("3a", mu and MARK in full(mu[0]) and TOOLM in full(mu[0]) and disk, "AC-239-03 前提：委派時主代理的請求帶有會話記憶=%s、memory 工具內容=%s，且已寫入記憶檔=%s（%s）" % (bool(mu) and MARK in full(mu[0]), bool(mu) and TOOLM in full(mu[0]), disk, one(wrote[:1], 150).replace(ROOT, "<ROOT>")))
leak = [n for n, m in (("會話內容", MARK), ("memory 工具寫入的內容", TOOLM), ("既有 MEMORY.md", MEMF)) if any(m in full(r) for r in A)]
check("3b", len(A) == 1 and not leak, "AC-239-03 委派無關任務：子代理請求 %d 則，帶入的主會話記憶=%s；子代理訊息=%s" % (len(A), leak or "無", [first(r) for r in A]))
check("3c", len(B) == 1 and PASSED in full(B[0]) and MARK not in full(B[0]) and TOOLM not in full(B[0]), "AC-239-03 明確傳遞時才收到：子代理請求 %d 則，含傳遞的內容=%s，仍不含其他會話記憶=%s" % (len(B), bool(B) and PASSED in full(B[0]), bool(B) and MARK not in full(B[0]) and TOOLM not in full(B[0])))
info("3", "既有 MEMORY.md 內容在主代理請求出現=%s（v0.8.0 主代理本來就不載入時，3b 的這一項沒有鑑別力）" % any(MEMF in full(r) for r in mains(T)))
info("3d", "使用者層 ~/.claude/AGENTS.md：主代理帶入=%s、子代理帶入=%s（REQ-239 OQ-1「子代理是否繼承 AGENTS.md」未裁決，不列判定）" % (bool(mu) and UMD in system(mu[0]), bool(A) and UMD in system(A[0])))
if FAIL: info("畫面", T.screen()[-700:])
finish()
PY
