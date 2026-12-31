#!/usr/bin/env bash
# 驗收腳本 SA-022（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-022-betas.md；
# lead 裁決見交接單 SA-022-swe-20262772 與 docs/usage.md「--betas 與 OMMD_BETAS」）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# 只用本機 stub 與隔離 HOME，檢查 stub 收到的 anthropic-beta 標頭。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/SA-022-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" SA-022 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import qa_lib

HDR = {}   # tag -> [(method, path, [anthropic-beta 值])]


class H(qa_lib.Handler):
    def note(self):
        with LOCK:
            HDR.setdefault(self.path.split("/")[1], []).append((self.command, self.path, self.headers.get_all("anthropic-beta") or []))

    def do_GET(self):
        self.note()
        if "/files/" in self.path:
            b = b"FILE-BODY"
            self.send_response(200)
            self.send_header("content-length", str(len(b)))
            self.end_headers()
            self.wfile.write(b)
            return
        super().do_GET()

    def do_POST(self):
        self.note()
        if "/chat/completions" in self.path or "/mcp" in self.path:
            self.rfile.read(int(self.headers.get("content-length") or 0))
            if "/mcp" in self.path:
                self.send_response(404)
                self.send_header("content-length", "0")
                self.end_headers()
                return
            return self._json({"id": "c", "object": "chat.completion", "model": "m",
                               "choices": [{"index": 0, "message": {"role": "assistant", "content": "STUB-OAI"}, "finish_reason": "stop"}],
                               "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}})
        super().do_POST()


qa_lib.SERVER.RequestHandlerClass = H


def msgs(tag):
    return [v for m, p, v in HDR.get(tag, []) if m == "POST" and "/v1/messages" in p and "count_tokens" not in p]


def every(tag, want):
    l = msgs(tag)
    return bool(l) and all(v == want for v in l)


def go(tag, *a, env=None, answer=None, **kw):
    c = Case(tag, answer=answer, env=env, **kw)
    c.run(*a)
    return c


def show(c):
    return "rc=%s 訊息請求=%d 標頭=%r stderr=%r" % (c.rc, len(msgs(c.tag)), msgs(c.tag)[:4], one(c.err, 300))


def a1():
    c = go("a1", "-p", "test", "--betas", "example-beta")
    check("AC-01", c.rc == 0 and every("a1", ["example-beta"]), show(c))
    n = go("a1n", "-p", "test")
    check("AC-01-對照", n.rc == 0 and every("a1n", []), "沒有 --betas：" + show(n))


def a2():
    c = go("a2", "-p", "test", "--betas", "beta1,beta2")
    check("AC-02", c.rc == 0 and every("a2", ["beta1,beta2"]), "逗號：" + show(c))
    d = go("a2s", "-p", "test", "--betas", "beta1", "beta2")
    check("AC-02-空白", d.rc == 0 and every("a2s", ["beta1,beta2"]), "空白分隔：" + show(d))


def a4():
    log = ROOT + "/a4.log"
    c = go("a4", "-p", "test", "--betas", "b1,b2", "--debug-file", log)
    s = open(log).read() if os.path.exists(log) else ""
    hit = [x for x in s.splitlines() if "anthropic-beta" in x]
    check("AC-04", c.rc == 0 and any("b1,b2" in x for x in hit), "--debug-file 列出啟用清單：%r" % hit[:3])
    log2 = ROOT + "/a4n.log"
    go("a4n", "-p", "test", "--debug-file", log2)
    s2 = open(log2).read() if os.path.exists(log2) else ""
    check("AC-04-對照", s2 != "" and "anthropic-beta" not in s2, "沒有 --betas 時 debug log（%d 字）不含 anthropic-beta" % len(s2))


def a5():
    c = go("a5", "-p", "test", "--betas", "invalid-beta-name!!")
    check("AC-05", c.rc == 0 and every("a5", []) and "invalid-beta-name!!" in c.err and "STUB-DONE" in c.out, show(c))
    d = go("a5m", "-p", "test", "--betas", "bad!!", "ok-1", "a.b_c")
    check("AC-05-混合", d.rc == 0 and every("a5m", ["ok-1,a.b_c"]) and "bad!!" in d.err and "ok-1" not in d.err, show(d))
    e = go("a5ok", "-p", "test", "--betas", "valid-name")
    check("AC-05-對照", e.rc == 0 and every("a5ok", ["valid-name"]) and "invalid" not in e.err.lower(), "合法名稱不警告：" + show(e))


def merge():
    c = go("u1", "-p", "test", "--betas", "b1,b2", env={"OMMD_BETAS": "b2 b3,b1"})
    check("U-合併", c.rc == 0 and every("u1", ["b1,b2,b3"]), "旗標在前、去重複：" + show(c))
    d = go("u2", "-p", "test", env={"OMMD_BETAS": "e1,e2"})
    check("U-環境變數-p", d.rc == 0 and every("u2", ["e1,e2"]), show(d))


def legacy():
    c = go("l1", "-p", "test", env={"ANTHROPIC_BETAS": "old"})
    n = len([x for x in c.err.splitlines() if "舊版環境變數" in x])
    check("U-舊名", c.rc == 0 and every("l1", ["old"]) and n == 1, "棄用警告 %d 行：" % n + show(c))
    d = go("l2", "-p", "test", env={"ANTHROPIC_BETAS": "old", "OMMD_BETAS": "new"})
    n = len([x for x in d.err.splitlines() if "舊版環境變數" in x])
    check("U-新名優先", d.rc == 0 and every("l2", ["new"]) and n <= 1, "棄用警告 %d 行：" % n + show(d))


def custom():
    c = go("h1", "-p", "test", "--betas", "b1", env={"OMMD_CUSTOM_HEADERS": "anthropic-beta: custom"})
    check("U-自訂標頭優先", c.rc == 0 and every("h1", ["custom"]), show(c))
    d = go("h2", "-p", "test", "--betas", "b1", env={"OMMD_CUSTOM_HEADERS": "x-other: 1"})
    check("U-自訂標頭-對照", d.rc == 0 and every("h2", ["b1"]), "自訂標頭是別的名稱：" + show(d))


def sub():
    def f(r):
        first = text_of(r["req"]["messages"][0].get("content"))
        if "CHILD-TASK" in first and "PARENT" not in first:
            return {"text": "CHILD-DONE"}
        if r["results"]:
            return {"text": "STUB-DONE"}
        return {"tool": "Agent", "input": {"description": "qa", "prompt": "CHILD-TASK", "subagent_type": "general-purpose"}}
    c = Case("s1", answer=f)
    c.run("-p", "PARENT run agent", "--betas", "b1", "--permission-mode", "bypassPermissions")
    child = [r for r in c.reqs if "PARENT" not in text_of(r["req"]["messages"][0].get("content"))]
    info("U-子代理", "工具=%r 結果=%r" % (c.reqs[0]["tools"][:12] if c.reqs else None, one(c.results, 200)))
    check("U-子代理", bool(child) and every("s1", ["b1"]), "子代理請求 %d 個；%s" % (len(child), show(c)))


def excluded():
    c = go("x1", "--list-models", env={"OMMD_BETAS": "b1"})
    g = [v for m, p, v in HDR.get("x1", []) if m == "GET"]
    check("U-模型清單不送", c.rc == 0 and g and all(v == [] for v in g), "GET %d 個，標頭=%r" % (len(g), g))
    prov = {"providers": {"oai": {"baseURL": URL + "/x2/v1", "apiKey": "qa-fake", "models": {"m": {}}}}}
    d = go("x2", "-p", "test", "--model", "oai/m", "--betas", "b1", user=prov)
    p = [v for m, p_, v in HDR.get("x2", []) if m == "POST" and "/chat/completions" in p_]
    check("U-OpenAI協定不送", p and all(v == [] for v in p) and "STUB-OAI" in d.out, "chat/completions %d 個，標頭=%r rc=%s out=%r err=%r" % (len(p), p[:3], d.rc, one(d.out, 80), one(d.err, 300)))
    e = go("x3", "-p", "test", "--betas", "b1", "--file", "file_abc:dl.txt")
    f = [(p_, v) for m, p_, v in HDR.get("x3", []) if m == "GET" and "/files/" in p_]
    check("U-檔案下載不送", f and all(v == [] for _, v in f) and every("x3", ["b1"]), "下載=%r；訊息請求=%r rc=%s" % (f, msgs("x3")[:2], e.rc))
    mcp = ROOT + "/mcp.json"
    put(mcp, {"mcpServers": {"qa": {"type": "http", "url": URL + "/x4/mcp"}}})

    def call(r):
        if r["results"]:
            return {"text": "STUB-DONE"}
        return {"tool": "mcp__qa__x", "input": {}}
    g4 = go("x4", "-p", "test", "--betas", "b1", "--mcp-config", mcp, answer=call)
    m4 = [(m, v) for m, p_, v in HDR.get("x4", []) if "/x4/mcp" in p_]
    check("U-MCP不送", m4 and all(v == [] for _, v in m4) and every("x4", ["b1"]), "MCP 請求=%r；訊息請求=%r rc=%s err=%r" % (m4[:4], msgs("x4")[:2], g4.rc, one(g4.err, 200)))


def interactive():
    c = Case("i1", env={"OMMD_TRUST_WORKSPACE": "1"})
    c.tui("--betas", "flagonly")
    ok = c.wait(PROMPT, 30)
    time.sleep(1)
    c.key("hello")
    c.wait("STUB-DONE", 20)
    time.sleep(1)
    s = c.screen()
    check("U-互動-旗標忽略", ok and every("i1", []) and "only applies with -p" in s, "訊息請求=%r（另需至少 1 個） 畫面含警告=%s：%s" % (msgs("i1")[:3], "only applies with -p" in s, one(s, 400)))
    c = Case("i2", env={"OMMD_BETAS": "iv", "OMMD_TRUST_WORKSPACE": "1"})
    c.tui()
    ok = c.wait(PROMPT, 30)
    time.sleep(1)
    c.key("hello " * 200)
    c.wait("STUB-DONE", 20)
    time.sleep(1.5)
    n = len(msgs("i2"))
    s = c.screen()
    check("U-互動-環境變數", ok and every("i2", ["iv"]) and "only applies with -p" not in s, "訊息請求=%r" % msgs("i2")[:3])
    c.key("/compact")
    end = time.time() + 30
    while time.time() < end and len(msgs("i2")) <= n:
        time.sleep(0.3)
    time.sleep(1)
    new = msgs("i2")[n:]
    info("U-壓縮", "畫面末段=%s" % one(c.screen()[-500:], 500))
    check("U-壓縮摘要請求", new and all(v == ["iv"] for v in new), "/compact 後新增訊息請求=%r" % new)


par([a1, a2, a4, a5, merge, legacy, custom, sub, excluded, interactive], 5)
skip_msg = "AC-03 非 API 金鑰驗證模式：lead 裁決 9（送往 Messages 端點的憑證都是 API 金鑰，情況不存在），無法建構情境"
print("SKIP AC-03 " + skip_msg)
finish()
PY
