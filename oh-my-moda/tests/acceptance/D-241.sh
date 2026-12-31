#!/usr/bin/env bash
# 驗收腳本 D-241（條文：docs/requirements/backlog.md 的 D-241 列；docs/usage.md「managed settings 優先於使用者與專案設定」；沒有 REQ）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 30 秒。沙盒不得位於 git repo 內。
# managed 檔以 OMMD_MANAGED_SETTINGS_FILE 指定（主機沒有 /etc/oh-my-moda/managed-settings.json 時才採用）。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
[ -e /etc/oh-my-moda/managed-settings.json ] && { echo "SKIP all 主機有 /etc/oh-my-moda/managed-settings.json"; exit 0; }
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-241 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

# chat-completions（自訂供應商）的假回應
_post = Handler.do_POST
def do_POST(h):
    if not h.path.endswith("/chat/completions"):
        return _post(h)
    req = json.loads(h.rfile.read(int(h.headers.get("content-length") or 0)) or b"{}")
    with LOCK:
        REQS.setdefault(h.path.split("/")[1], []).append({"key": (h.headers.get("authorization") or "").replace("Bearer ", ""), "model": req.get("model"), "req": req, "results": []})
    chunk = lambda d, f: "data: %s\n\n" % json.dumps({"id": "c", "object": "chat.completion.chunk", "model": "m", "choices": [{"index": 0, "delta": d, "finish_reason": f}]})
    if not req.get("stream"):
        return h._json({"id": "c", "object": "chat.completion", "model": "m", "choices": [{"index": 0, "message": {"role": "assistant", "content": "STUB-DONE"}, "finish_reason": "stop"}]})
    h.send_response(200)
    h.send_header("content-type", "text/event-stream")
    h.end_headers()
    h.close_connection = True
    h.wfile.write((chunk({"role": "assistant", "content": "STUB-DONE"}, None) + chunk({}, "stop") + "data: [DONE]\n\n").encode())
Handler.do_POST = do_POST

# ---------- skills ----------
SK = ROOT + "/skilldirs"
for n in ("low", "low2", "org"):
    put("%s/%s/%s-skill/SKILL.md" % (SK, n, n), "---\nname: %s-skill\ndescription: QADESC-%s-%s\n---\nbody\n" % (n, n.upper(), ID))
LOW, ORG = SK + "/low", SK + "/org"


def loaded(tag, args=(), git=False, trust=False, **layers):
    """回傳第一個請求內出現的技能集合（default＝~/.claude/skills，不受 skills 設定影響，作為清單確實有送出的對照）。"""
    c = Case(tag, env={"OMMD_TRUST_WORKSPACE": "1"} if trust else None, **layers)
    put(c.home + "/.claude/skills/def-skill/SKILL.md", "---\nname: def-skill\ndescription: QADESC-DEF-%s\n---\nbody\n" % ID)
    if git:
        subprocess.run(["timeout", "20", "git", "init", "-q", c.proj], check=True, env=c.env)
    c.run("-p", "go", *args)
    body = json.dumps(c.reqs[0]["req"], ensure_ascii=False) if c.reqs else ""
    return {n for n in ("def", "low", "low2", "org") if "QADESC-%s-%s" % (n.upper(), ID) in body}


def sk(i, msg, got, want):
    check(i, got == want, "%s：載入=%s，預期=%s" % (msg, sorted(got), sorted(want)))


off = {"skills": {"auto_load": False, "paths": [LOW]}}
sk("S1", "使用者 auto_load=false＋paths，managed 只寫 paths → 自動載入維持關閉", loaded("s1", user=off, managed={"skills": {"paths": [ORG]}}), {"def"})
sk("S1-對照", "只拿掉使用者的 auto_load=false", loaded("s1k", user={"skills": {"paths": [LOW]}}, managed={"skills": {"paths": [ORG]}}), {"def", "low", "org"})
sk("S2", "managed 只寫 auto_load=true → 下層 paths 保留", loaded("s2", user={"skills": {"paths": [LOW]}}, managed={"skills": {"auto_load": True}}), {"def", "low"})
sk("S3", "paths 取聯集（使用者 low、--settings low2、managed org；重複列出 low）",
   loaded("s3", args=("--settings", json.dumps({"skills": {"paths": [SK + "/low2"]}})), user={"skills": {"paths": [LOW]}}, managed={"skills": {"paths": [ORG, LOW]}}), {"def", "low", "low2", "org"})
sk("S4", "managed paths=[] 不清除下層", loaded("s4", user={"skills": {"paths": [LOW]}}, managed={"skills": {"paths": []}}), {"def", "low"})
sk("S5", "managed 明寫預設值 auto_load=true 蓋過使用者 false", loaded("s5", user=off, managed={"skills": {"auto_load": True}}), {"def", "low"})
sk("S5-對照", "managed auto_load=null 不算有寫", loaded("s5k", user=off, managed={"skills": {"auto_load": None}}), {"def"})
sk("S6", "managed auto_load=false 蓋過使用者（未寫＝true）", loaded("s6", user={"skills": {"paths": [LOW]}}, managed={"skills": {"auto_load": False}}), {"def"})
pj = {"skills": {"auto_load": False}}
sk("S7", "下層為專案設定（git repo、已信任）：專案 auto_load=false，managed 只寫 paths", loaded("s7", git=True, trust=True, user={"skills": {"paths": [LOW]}}, project=pj, managed={"skills": {"paths": [ORG]}}), {"def"})
sk("S7-對照", "同上但專案沒有 auto_load=false", loaded("s7k", git=True, trust=True, user={"skills": {"paths": [LOW]}}, managed={"skills": {"paths": [ORG]}}), {"def", "low", "org"})
sk("S8", "下層為 --settings（repo 外）：auto_load=false，managed 只寫 paths", loaded("s8", args=("--settings", json.dumps(pj)), user={"skills": {"paths": [LOW]}}, managed={"skills": {"paths": [ORG]}}), {"def"})


# ---------- context ----------
def window(tag, user, managed):
    c = Case(tag, user=user, managed=managed).run("autocompact")
    return one(c.out, 200), c.rc


def ctx(i, msg, user, managed, has, hasnot=()):
    out, rc = window("c" + i, user, managed)
    check(i, rc == 0 and has in out and not any(x in out for x in hasnot), "%s：`ommd autocompact` rc=%s「%s」" % (msg, rc, out))


# context.autoCompactWindow（字串）：`ommd autocompact` 顯示目前值
u = {"context": {"autoCompactWindow": "150000"}}
ctx("C-基準", "只有使用者 context.autoCompactWindow=150000（沒有 managed）", u, {}, "150000")
for j, m in enumerate(({"preserve_remember": False}, {"summary_length": 100}, {"autocompact": "50%"}), 1):
    # 這個指令直接讀非 managed 的設定檔（見 C-覆寫），以下三條分不出合併前後，只列 INFO
    info("C%d" % j, "managed 只寫 context.%s：%s" % (next(iter(m)), window("c%d" % j, u, {"context": m})))
ctx("C-覆寫", "usage.md：context.autoCompactWindow 以 managed 為準；managed=120000、使用者=150000", u, {"context": {"autoCompactWindow": "120000"}}, "120000", ("150000",))
info("C-頂層", "managed 頂層 autoCompactWindow=120000、使用者頂層 150000：%s" % (window("ctop", {"autoCompactWindow": 150000}, {"autoCompactWindow": 120000}),))
info("C-只有managed", "只有 managed context.autoCompactWindow=120000：%s" % (window("conly", {}, {"context": {"autoCompactWindow": "120000"}}),))


# context.autocompact="0"（關閉自動壓縮）：stub 回報接近上限的用量，看有沒有多送一個摘要請求
def big(h):
    req = json.loads(h.rfile.read(int(h.headers.get("content-length") or 0)) or b"{}")
    tag = h.path.split("/")[1]
    with LOCK:
        REQS.setdefault(tag, []).append({"req": req, "results": [], "n_tools": len(req.get("tools") or [])})
        n = len(REQS[tag])
    usage = {"input_tokens": 127000 if n == 1 else 10, "output_tokens": 1}
    bash = next((t["name"] for t in req.get("tools") or [] if t["name"].lower() == "bash"), None)
    blk = {"type": "tool_use", "id": "toolu_%d" % n, "name": bash, "input": {"command": "true", "description": "qa"}} if n == 1 else {"type": "text", "text": "STUB-DONE"}
    stop = "tool_use" if n == 1 else "end_turn"
    base = {"id": "msg_%d" % n, "type": "message", "role": "assistant", "model": "moda", "stop_sequence": None}
    if not req.get("stream"):
        return h._json(dict(base, content=[blk], stop_reason=stop, usage=usage))
    start, delta = (dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}) if n == 1 else ({"type": "text", "text": ""}, {"type": "text_delta", "text": "STUB-DONE"})
    h.send_response(200)
    h.send_header("content-type", "text/event-stream")
    h.end_headers()
    h.close_connection = True
    for e, d in [("message_start", {"message": dict(base, content=[], stop_reason=None, usage=usage)}), ("content_block_start", {"index": 0, "content_block": start}),
                 ("content_block_delta", {"index": 0, "delta": delta}), ("content_block_stop", {"index": 0}),
                 ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": usage}), ("message_stop", {})]:
        h.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode())


_post2 = Handler.do_POST
Handler.do_POST = lambda h: big(h) if h.path.split("/")[1].startswith("k") else _post2(h)


def compact(tag, user, managed):
    c = Case(tag, user=user, managed=managed).run("-p", "go", "--permission-mode", "bypassPermissions")
    return len(c.reqs), [r["n_tools"] > 0 for r in c.reqs], c.rc


zero = {"context": {"autocompact": "0"}}
a = compact("k0", {}, {})
b = compact("k1", zero, {})
c = compact("k2", zero, {"context": {"preserve_remember": False}})
d = compact("k3", zero, {"context": {"autoCompactWindow": "150000"}})
e = compact("k4", zero, {"context": {"autocompact": "auto"}})
info("K", "（請求數, 各請求是否帶工具, rc）：無設定 %s；使用者 0 %s；＋managed preserve_remember %s；＋managed autoCompactWindow %s；＋managed autocompact=auto %s" % (a, b, c, d, e))
check("K-基準", a[0] > b[0] == 2, "使用者 context.autocompact=0 關閉自動壓縮（相對於無設定少了壓縮請求）：%d → %d" % (a[0], b[0]))
check("K1", c[0] == b[0] and c[2] == 0, "managed 只寫 context.preserve_remember → 使用者的 autocompact=0 保留：請求數 %d" % c[0])
check("K2", d[0] == b[0] and d[2] == 0, "managed 只寫 context.autoCompactWindow → 使用者的 autocompact=0 保留：請求數 %d" % d[0])
check("K-覆寫", e[0] == a[0], "只改 managed 寫同一鍵 autocompact=auto → managed 生效：請求數 %d" % e[0])
f = compact("k5", {}, {"context": {"autocompact": "0"}})
g = compact("k6", {}, {"context": {"autoCompactWindow": "0"}})
check("C-覆寫-執行期", g[0] == f[0], "執行期：managed context.autoCompactWindow=0 應關閉自動壓縮；請求數 %d（對照 managed context.autocompact=0：%d；無設定：%d）" % (g[0], f[0], a[0]))


# ---------- providers ----------
def prov(tag, model, user, managed, args=()):
    c = Case(tag, model=None, endpoint=False, user={"providers": user}, managed={"providers": managed})
    for k in [k for k in REQS if k.startswith(tag + "-")]:
        del REQS[k]
    c.run("-p", "go", "--model", model, *args)
    seen = {k[len(tag) + 1:]: [r["key"] for r in v] for k, v in REQS.items() if k.startswith(tag + "-") and v}
    return c, seen


def P(tag, where, key=None):
    d = {"baseURL": "%s/%s-%s/v1" % (URL, tag, where), "models": {"m": {}}}
    if key:
        d["apiKey"] = key
    return d


def pv(i, msg, c, seen, want):
    check(i, seen == want, "%s：端點收到的金鑰=%s，預期=%s；rc=%s %s" % (msg, seen, want, c.rc, "" if seen == want else one(c.err, 300)))


user = {"b": P("p1", "userB", "QA-USER-B"), }
c, s = prov("p1", "b/m", user, {"a": P("p1", "orgA", "QA-ORG-A")})
pv("P1", "managed 只定義供應商 a，使用者的供應商 b 連同金鑰與端點保留", c, s, {"userB": ["QA-USER-B"]})
c, s = prov("p2", "a/m", {"b": P("p2", "userB", "QA-USER-B")}, {"a": P("p2", "orgA", "QA-ORG-A")})
pv("P2", "同時可用 managed 的供應商 a", c, s, {"orgA": ["QA-ORG-A"]})
c, s = prov("p3", "a/m", {"a": P("p3", "userA", "QA-USER-A")}, {"a": P("p3", "orgA")})
pv("P3", "兩層都有 a、managed 沒寫金鑰：使用者金鑰不得送到 managed 端點", c, s, {"orgA": [""]})
c, s = prov("p3k", "a/m", {"a": P("p3k", "userA", "QA-USER-A")}, {})
pv("P3-對照", "只拿掉 managed 的 a", c, s, {"userA": ["QA-USER-A"]})
c, s = prov("p4", "a/m", {"a": P("p4", "userA")}, {"a": {"apiKey": "QA-ORG-A", "models": {"m": {}}}})
check("P4", not any("QA-ORG-A" in v for v in s.values()), "managed 的 a 只寫金鑰（無端點）：組織金鑰不得送到使用者端點；端點收到=%s；rc=%s「%s」" % (s, c.rc, one(c.err, 300)))
c, s = prov("p5", "a/m", {"a": P("p5", "userA")}, {"a": P("p5", "orgA", "QA-ORG-A")}, ("--settings", json.dumps({"providers": {"a": P("p5", "flagA")}})))
pv("P5", "使用者、--settings、managed 都有 a：整筆取 managed", c, s, {"orgA": ["QA-ORG-A"]})
finish()
PY
