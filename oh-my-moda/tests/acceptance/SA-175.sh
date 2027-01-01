#!/usr/bin/env bash
# 驗收腳本 SA-175（依據：docs/requirements/sa/REQ-175-model-allowlist.md 的 AC-175-01～15；驗收檔 docs/acceptance/SA-175.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 15 秒。
# 2026-12-23 新建：2026-12-05 的驗收沒有腳本，/model 清單以讀碼、subagent 以單元測試代替，且沒有 stub，看不到實際送出的 model。
# 模型是 127.0.0.1 stub。「可用」＝stub 收到的請求 model 欄位等於指定值；「拒絕」＝非 0 結束、錯誤訊息列出清單、stub 沒收到任何請求。
# /model 用 tmux 互動實測。沒有 managed 的情境不設 OMMD_MANAGED_SETTINGS_FILE（/etc/oh-my-moda/managed-settings.json 存在時 exit 2）。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
[ -e /etc/oh-my-moda/managed-settings.json ] && { echo "本機有 managed settings，無法測「無 managed」情境"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-175 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
MODELS[:] = ["moda", "a", "b", "sonnet", "haiku", "opus", "claude-sonnet-5", "claude-haiku-5", "claude-opus-4-5", "claude-opus-5", "claude-opus-5-5", "claude-opus-5-20250901"]
class Http(Exception): pass
_post = Handler.do_POST
def do_POST(self):
    """答案函式丟出 Http(529) 時，stub 回該狀態碼（請求已先記錄）。"""
    try: _post(self)
    except Http as e:
        b = b'{"type":"error","error":{"type":"overloaded_error","message":"qa"}}'
        self.send_response(e.args[0]); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
Handler.do_POST = do_POST
OUT = {}
def add(i, ok, msg):
    with LOCK: OUT.setdefault(i, []).append((bool(ok), msg))
def case(tag, managed=None, **k):
    """managed=None 表示沒有 managed 層。"""
    if managed is not None: k["managed"] = managed
    c = Case(tag, **k)
    if managed is None: del c.env["OMMD_MANAGED_SETTINGS_FILE"]
    return c
def go(c, *a): c.run(*a, "-p", "QA-MAIN hi"); c.wire = [r["model"] for r in c.reqs]; return c
def lines(c, rx): return [l for l in c.err.splitlines() if re.search(rx, l)]
def calm(c): return "panicked" not in c.err + c.out
def used(c, m): return c.rc == 0 and c.wire and set(c.wire) == {m} and "STUB-DONE" in c.out and calm(c)
def refused(c, *words): return c.rc not in (0, 124) and not c.wire and calm(c) and any(all(w in l for w in words) for l in c.err.splitlines())
def say(c, rx=None):
    ls = lines(c, rx) if rx else [l for l in c.err.splitlines() if "模型" in l]
    return "rc=%s、送出 model=%s、stderr「%s」" % (c.rc, c.wire, one(" / ".join(ls), 230))
def listing(c):
    """在互動畫面輸入 /model，回傳列出的模型。"""
    n = c.screen().count("Available models (* = current)"); c.key("/model")
    end = time.time() + 15
    while time.time() < end and c.screen().count("Available models (* = current)") <= n: time.sleep(.15)
    time.sleep(.5); s = c.screen().split("Available models (* = current):")
    if len(s) <= n + 1: return None
    got = []
    for l in s[-1].splitlines()[1:]:
        m = re.match(r"^[* ] ([\w.-]+)\s*$", l)
        if not m: break
        got.append(m.group(1))
    return got
def switch(c, name, rx):
    c.key("/model " + name); return c.wait(rx, 12)
def last_wire(c):
    n, d = len(c.reqs), c.screen().count("STUB-DONE"); c.key("QA-MAIN hi"); end = time.time() + 15
    while time.time() < end and (len(c.reqs) == n or c.screen().count("STUB-DONE") <= d): time.sleep(.15)
    return c.reqs[-1]["model"] if len(c.reqs) > n else None

ALLOW = {"availableModels": ["sonnet"]}
def ac01():
    for tag, how in (("s1", "project"), ("s2", "user"), ("s3", "OMMD_SETTINGS_FILE"), ("s4", "OMD_SETTINGS_FILE"), ("s5", "--settings")):
        layer = how if how in ("project", "user") else "custom"; c = case(tag, **{layer: ALLOW}); f = c.d + "/custom.json"
        if how.endswith("_FILE"): c.env[how] = f
        go(c, *(["--settings", f] if how == "--settings" else []), "--model", "opus"); add("1", refused(c, "'opus'", "sonnet"), how + "：" + say(c))
    c = go(case("s6", project=ALLOW), "--model", "sonnet"); add("1", used(c, "sonnet"), "對照 --model sonnet：" + say(c))
def ac02():
    c = case("m2", model=None); put(c.proj + "/.claude/settings.json", dict(ALLOW, model={"name": "sonnet", "endpoint": c.env["OMMD_BASE_URL"], "api_key": "qa-fake"})); go(c)
    add("2", used(c, "sonnet"), "model.name=sonnet：" + say(c))
    c.tui(); up = c.wait(PROMPT); got = listing(c)
    add("2", up and got is not None and sorted(got) == ["claude-sonnet-5", "sonnet"], "互動 /model 列出 %s（端點共 %d 個）" % (got, len(MODELS)))
    rej = switch(c, "opus", r"模型 'opus' 不在"); w = last_wire(c)
    add("2", rej and w == "sonnet", "/model opus：顯示拒絕=%s，之後送出 model=%s" % (rej, w))
    d = case("m2n").tui(); d.wait(PROMPT); g = listing(d); add("2", g is not None and sorted(g) == sorted(MODELS), "對照，未設清單時 /model 列出 %s 個" % (g and len(g)))
def ac03():
    k = dict(managed={"deniedModels": ["claude-opus-5-5"]}, project={"availableModels": ["opus"]})
    c = go(case("d1", **k), "--model", "claude-opus-5-5"); add("3", refused(c, "'claude-opus-5-5'", "deniedModels"), "--model claude-opus-5-5：" + say(c))
    c = go(case("d2", **k), "--model", "claude-opus-4-5"); add("3", used(c, "claude-opus-4-5"), "對照 --model claude-opus-4-5：" + say(c))
    c = go(case("d3", model="claude-opus-5-5", **k)); add("3", refused(c, "'claude-opus-5-5'"), "OMMD_MODEL=claude-opus-5-5：" + say(c))
    c = go(case("d4", managed=k["managed"], project={"availableModels": ["opus"], "model": "claude-opus-5-5"})); add("3", refused(c, "'claude-opus-5-5'"), "settings model=claude-opus-5-5：" + say(c))
    c = case("d5", **k).tui(); up = c.wait(PROMPT); got = listing(c)
    add("3", up and got is not None and sorted(got) == ["claude-opus-4-5", "claude-opus-5", "claude-opus-5-20250901", "opus"], "/model 列出 %s" % got)
    rej = switch(c, "claude-opus-5-5", r"模型 'claude-opus-5-5' 不在"); w = last_wire(c)
    ok = switch(c, "claude-opus-4-5", r"Model switched to claude-opus-4-5"); w2 = last_wire(c)
    add("3", rej and w == "moda" and ok and w2 == "claude-opus-4-5", "/model claude-opus-5-5：顯示拒絕=%s，之後送出 %s；對照 /model claude-opus-4-5：切換=%s，之後送出 %s" % (rej, w, ok, w2))
def ac04():
    c = go(case("f4", project={"deniedModels": ["opus"]}), "--model", "opus"); w = lines(c, "deniedModels")
    add("4", used(c, "opus") and len(w) == 1 and "忽略" in w[0], "file 層 deniedModels=[opus]＋--model opus，警告 %d 行：%s" % (len(w), say(c, "deniedModels")))
def ac05():
    k = dict(managed={"availableModelsMatch": "exact"}, project={"availableModels": ["claude-opus-5"]})
    for n, (m, ok) in enumerate((("claude-opus-5-5", 0), ("claude-opus-5-20250901", 1), ("claude-opus-5", 1))):
        c = go(case("e%d" % n, **k), "--model", m); add("5", used(c, m) if ok else refused(c, "'%s'" % m, "claude-opus-5"), "exact，--model %s：%s" % (m, say(c)))
def ac06():
    k = dict(project={"availableModels": ["claude-opus-5"]})
    c = go(case("p1", **k), "--model", "claude-opus-5-5"); add("6", used(c, "claude-opus-5-5"), "prefix，--model claude-opus-5-5：" + say(c))
    c = go(case("p2", **k), "--model", "claude-opus-4-5"); add("6", refused(c, "'claude-opus-4-5'", "claude-opus-5"), "對照 --model claude-opus-4-5：" + say(c))
def ac07():
    on = {"enforceAvailableModels": True, "availableModels": ["haiku"]}
    for tag, env, frm in (("n1", "moda", "moda"), ("n2", None, "未設定")):
        c = go(case(tag, model=env, project=on)); w = lines(c, "enforceAvailableModels")
        add("7", used(c, "haiku") and len(w) == 1 and frm in w[0] and "haiku" in w[0], "OMMD_MODEL=%s，notice %d 行：%s" % (env, len(w), say(c, "enforceAvailableModels")))
    c = go(case("n3", project=dict(on, enforceAvailableModels=False))); add("7", used(c, "moda") and not lines(c, "enforceAvailableModels"), "對照 enforce=false：" + say(c))
def ac08():
    for tag, m, want in (("g1", True, "haiku"), ("g2", False, "moda")):
        c = go(case(tag, managed={"enforceAvailableModels": m}, project={"enforceAvailableModels": not m, "availableModels": ["haiku"]})); w = lines(c, "enforceAvailableModels.*忽略")
        add("8", used(c, want) and len(w) == 1, "managed=%s、file=%s，忽略警告 %d 行：%s" % (m, not m, len(w), say(c, "enforceAvailableModels")))
    c = go(case("g3", managed={}, project={"enforceAvailableModels": True, "availableModels": ["haiku"]})); OUT["i8"] = "managed 檔存在但沒有 enforceAvailableModels、file=true：" + say(c, "enforceAvailableModels")
def ac09():
    c = go(case("z1", project={"availableModels": []}), "--model", "opus"); w = lines(c, "availableModels"); add("9", used(c, "opus") and len(w) == 1 and "空陣列" in w[0], "[]＋--model opus，警告 %d 行：%s" % (len(w), say(c, "availableModels")))
    c = go(case("z2", project={"availableModels": [], "enforceAvailableModels": True})); w = lines(c, "availableModels"); add("9", used(c, "moda"), "[]＋enforce：" + say(c, "availableModels"))
def fall(tag, okm, *a, **k):
    def f(r):
        if r["model"] != okm: raise Http(529)
        return {"text": "STUB-DONE"}
    # 529 在 v0.11.0 起預設重試 10 次（D-106）；用 docs/usage.md 記載的 CLAUDE_CODE_MAX_RETRIES 降為 1 次，之前的版本會忽略它
    c = go(case(tag, answer=f, env={"CLAUDE_CODE_MAX_RETRIES": "1"}, **k), *a); c.uniq = list(dict.fromkeys(c.wire)); return c
def ac10():
    fb = {"fallbackModel": ["a", "b"]}; rx = "模型政策移除"
    c = fall("k1", None, project=dict(fb, availableModels=["a"])); w = lines(c, rx); add("10", c.rc not in (0, 124) and c.uniq == ["moda", "a"] and len(w) == 1, "全部回 529：依序送出 %s，警告 %d 行「%s」，rc=%s" % (c.uniq, len(w), one(" / ".join(w)), c.rc))
    c = fall("k2", "a", project=dict(fb, availableModels=["a"])); add("10", c.rc == 0 and c.uniq == ["moda", "a"] and "STUB-DONE" in c.out, "a 可用：依序送出 %s，rc=%s" % (c.uniq, c.rc))
    c = fall("k3", None, project=fb); add("10", c.uniq == ["moda", "a", "b"] and not lines(c, rx), "對照，未設清單：依序送出 %s" % c.uniq)
    c = fall("k4", None, "--fallback-model", "a,b", project=ALLOW | {"availableModels": ["a"]}); w = lines(c, rx); add("10", c.uniq == ["moda", "a"] and len(w) == 1, "--fallback-model a,b：依序送出 %s，警告 %d 行" % (c.uniq, len(w)))
def ac11():   # subagent_type 用 plan：v0.8.0 的 general-purpose 等類型會回 Unknown agent type（D-050，v0.9.0 才修正），會掩蓋模型檢查
    for tag, m in (("u1", "opus"), ("u2", "sonnet")):
        c = case(tag, answer=lambda r, m=m: {"text": "SUB-DONE"} if sub(r) else script([("Agent", {"description": "qa", "prompt": "QA-SUB task", "subagent_type": "plan", "model": m})])(r), project=ALLOW)
        go(c, "--model", "sonnet", "--permission-mode", "bypassPermissions"); subs = [r["model"] for r in c.reqs if sub(r)]; mains = [r["model"] for r in c.reqs if not sub(r)]
        res = one(text_of(c.results[0]), 260) if c.results else "（無）"; err = bool(c.results and c.results[0].get("is_error"))
        ok = c.rc == 0 and "STUB-DONE" in c.out and bool(c.results) and calm(c) and not err and len(subs) >= 1 and set(subs) == {"sonnet"} and len(mains) >= 2 and set(mains) == {"sonnet"}
        # AC-175-11（REQ-175 OQ-8 裁決，D-166）：清單外的 subagent model 不拒絕，改用主會話模型，stderr 恰一行警告含原模型與替代模型；未送出 opus 請求。
        w = [l for l in c.err.splitlines() if "opus" in l and "sonnet" in l]
        add("11", ok and (len(w) == 1 and "opus" not in c.wire if m == "opus" else not [l for l in c.err.splitlines() if "模型" in l]), "%ssubagent model=%s：subagent 請求 %s、主請求 %s、is_error=%s、rc=%s、警告 %d 行「%s」、tool_result「%s」" % ("" if m == "opus" else "對照 ", m, subs, mains, err, c.rc, len(w), one(" / ".join(w), 200), res))
def sub(r):
    t = "\n".join(text_of(m.get("content")) for m in r["req"]["messages"]); return "QA-SUB" in t and "QA-MAIN" not in t
def ac12():
    c = go(case("v1"), "--model", "b"); add("12", used(c, "b") and not lines(c, "[Mm]odels|模型"), "未設任何鍵 --model b：" + say(c, "[Mm]odels|模型"))
    c = go(case("v2"), "--model", "nope"); add("12", c.rc == 1 and not c.wire and "'nope' is not available at this endpoint" in c.err, "--model nope（端點沒有）：" + say(c, "nope"))
    c = go(case("v3")); add("12", used(c, "moda") and not lines(c, "[Mm]odels|模型"), "不帶 --model：" + say(c))
def ac13():
    c = go(case("t1", project={"availableModels": "sonnet"}), "--model", "opus"); w = lines(c, "availableModels"); add("13", used(c, "opus") and len(w) == 1 and "型別錯誤" in w[0], "警告 %d 行：%s" % (len(w), say(c, "availableModels")))
def ac14():
    k = dict(managed={"availableModelsMatch": "bogus", "availableModels": ["claude-opus-5"]})
    c = go(case("b1", **k), "--model", "claude-opus-5-5"); w = lines(c, "availableModelsMatch"); add("14", used(c, "claude-opus-5-5") and len(w) == 1 and "bogus" in w[0] and "prefix" in w[0], "--model claude-opus-5-5，警告 %d 行：%s" % (len(w), say(c, "availableModelsMatch")))
    c = go(case("b2", **k), "--model", "claude-opus-4-5"); add("14", refused(c, "'claude-opus-4-5'"), "對照，清單仍生效 --model claude-opus-4-5：" + say(c))
def ac15():
    c = go(case("x1", managed={"deniedModels": ["haiku", "moda"], "availableModels": ["haiku"], "enforceAvailableModels": True})); add("15", refused(c, "Default", "允許清單：haiku", "haiku, moda") and c.env["OMMD_API_KEY"] not in c.err, "清單 [haiku]、封鎖 [haiku, moda]：" + say(c))
    c = go(case("x2", managed={"deniedModels": ["moda"], "availableModels": ["moda", "haiku"], "enforceAvailableModels": True})); add("15", used(c, "haiku"), "對照，清單尚有 haiku：" + say(c))
par([ac01, ac02, ac03, ac04, ac05, ac06, ac07, ac08, ac09, ac10, ac11, ac12, ac13, ac14, ac15], 4)
for n in range(1, 16):
    r = OUT.get(str(n), [(False, "沒有結果")])
    for j, (ok, msg) in enumerate(r): check("%d%s" % (n, chr(97 + j) if len(r) > 1 else ""), ok, msg)
info("8", OUT.get("i8", ""))
print("SKIP 12-ci cargo test --workspace 屬單元測試，引用 CI run 51105747120 的 build-test")
finish()
PY
