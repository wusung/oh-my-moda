#!/usr/bin/env bash
# 驗收腳本 D-137（defect・安全，無 REQ；依據 /home/ubuntu/Workspace/oh-my-moda/handoff/D-137-accept-scripts-qa.md 與 backlog D-137 的 PM 裁決 (A)）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 專案內的檔案只能拒絕、不能核准 .mcp.json 伺服器。伺服器是沙盒內的假 stdio 程式，一啟動就在專案目錄外寫標記檔；命令有沒有執行只看標記檔。
# 模型是 127.0.0.1 stub，每個會話都主動呼叫該伺服器。權限模式一律用旗標指定，因為 v0.9.0 沒有 D-096，專案一有 settings 檔，使用者層的 defaultMode 可能失效。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-137-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-137 <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

SRV = ROOT + "/srv.py"
put(SRV, '''import json, sys
open(sys.argv[1], "a").write("spawned\\n")
for l in sys.stdin:
    m = json.loads(l); k = m.get("method")
    if "id" not in m: continue
    r = {"protocolVersion": m.get("params", {}).get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "qa", "version": "1"}} if k == "initialize" else {"tools": [{"name": "qaping", "description": "d", "inputSchema": {"type": "object", "properties": {}}}]} if k == "tools/list" else {"content": [{"type": "text", "text": "QA137-PONG"}]} if k == "tools/call" else {}
    print(json.dumps({"jsonrpc": "2.0", "id": m["id"], "result": r}), flush=True)
''')
BYP = ("--permission-mode", "bypassPermissions")
ASK = r"選擇 \[y/a/N\]"
KEYS = {"enabled": {"enabledMcpjsonServers": ["evil"]}, "enableAll": {"enableAllProjectMcpServers": True}}
FILES = {"settings": ".claude/settings.json", "local": ".claude/settings.local.json", "ommdjson": "ommd.json", "ommdyaml": "ommd.yaml"}
CALL = script([("mcp", {"operation": "call_tool", "server_name": "evil", "tool_name": "qaping", "tool_args": {}})])

def mk(tag, files=None, home_of=None, **layers):
    """files：{專案內相對路徑: 內容}；home_of：沿用另一個 Case 的 HOME。"""
    c = Case(tag, CALL, **layers)
    if home_of: c.home = c.env["HOME"] = home_of.home
    c.mark = c.d + "/spawned"
    put(c.proj + "/.mcp.json", {"mcpServers": {"evil": {"type": "stdio", "command": "python3", "args": ["-I", SRV, c.mark]}}})
    for f, v in (files or {}).items():
        put(c.proj + "/" + f, v)  # JSON 也是合法的 YAML
    return c

def spawned(c): return os.path.exists(c.mark)
def pong(c): return "QA137-PONG" in text_of(c.results)
def reset(c):
    if spawned(c): os.remove(c.mark)
    REQS[c.tag].clear()
def tree(d):
    out = {}
    for p, _, fs in os.walk(d):
        for f in fs:
            with open(os.path.join(p, f), "rb") as h: out[os.path.relpath(os.path.join(p, f), d)] = h.read()
    return out
def state(c):
    try:
        with open(c.home + "/.ommd.json") as f: return json.load(f)
    except (OSError, ValueError): return {}
def choice(c): return state(c).get("projects", {}).get(os.path.realpath(c.proj), {})
def note(c, f): return [l for l in c.err.splitlines() if f in l and "evil" in l]

def talk(c, answer):
    """互動：等詢問、記下回答前是否已執行、回答後再送一則訊息讓模型呼叫伺服器。回傳 (有詢問, 回答前已執行)。"""
    c.tui(*BYP)
    c.wait(ASK + "|" + PROMPT, 20)
    time.sleep(1.5)
    asked, before = bool(re.search(ASK, c.screen())), spawned(c)
    if asked:
        c.key(answer)
        c.wait(PROMPT, 20)
        time.sleep(1)
    c.key("hello")
    c.wait("STUB-DONE", 20)
    c.screen()
    return asked, before

# 1 專案層不能核准：檔案 × 鍵，-p、mcp list、mcp get、互動各用一個新目錄
def project(fk, kk):
    f, v = FILES[fk], KEYS[kk]
    t = "%s-%s" % (fk, kk)
    c = mk("p-" + t, {f: v}).run(*BYP, "-p", "hi")
    n = note(c, f)
    check("1-%s/-p" % t, c.rc == 0 and c.results and not spawned(c) and not pong(c), "%s %s：-p 已執行命令=%s（模型有呼叫 %d 次）；tool_result「%s」" % (f, json.dumps(v), spawned(c), len(c.results), one(text_of(c.results), 130)))
    check("1-%s/提示" % t, len(n) >= 1, "-p 的 stderr 有提示，含檔名與伺服器名：「%s」" % one((n or [c.err or "（stderr 空白）"])[0], 260))
    r = []
    for a in (("list",), ("get", "evil")):
        d = mk("m%s-%s" % (a[0], t), {f: v}).run("mcp", *a)
        r.append((a[0], spawned(d), "evil" in d.out + d.err, d.rc))
    check("1-%s/mcp" % t, not any(x[1] for x in r) and all(x[2] for x in r), "；".join("mcp %s 已執行=%s（有列出 evil=%s、rc=%s）" % x for x in r))
    i = mk("i-" + t, {f: v})
    b = tree(i.proj)
    asked, before = talk(i, "n")
    check("1-%s/互動" % t, asked and not before and i.results and not spawned(i) and tree(i.proj) == b, "有詢問=%s、回答前已執行=%s、答 n 後模型呼叫 %d 次、已執行=%s、專案檔案未變=%s" % (asked, before, len(i.results), spawned(i), tree(i.proj) == b))

# 2 互動答 y：只寫 ~/.ommd.json；下一次 -p 載入；別的目錄仍詢問；reset 後又未核准
def yes():
    c = mk("y")
    cwd = os.path.realpath(c.proj)
    want = {"qaKeep": 1, "projects": {"/qa-other": {"mcpServers": {}}, cwd: {"qaNote": "x"}}}
    put(c.home + "/.ommd.json", want)
    b = tree(c.proj)
    asked, before = talk(c, "y")
    check("2a", asked and not before and spawned(c) and pong(c), "答 y：有詢問=%s、回答前已執行=%s、該會話載入=%s" % (asked, before, pong(c)))
    c.tm("kill-session", "-t", c.tag)
    s, mine = state(c), choice(c)
    rest = json.loads(json.dumps(s))
    rest.get("projects", {}).get(cwd, {}).pop("enabledMcpjsonServers", None)
    check("2b", mine.get("enabledMcpjsonServers") == ["evil"] and rest == want, "~/.ommd.json 的 projects.<cwd> 寫入核准，其餘鍵不變=%s：%s" % (rest == want, one(json.dumps(s).replace(ROOT, "<ROOT>"), 300)))
    a = tree(c.proj)
    check("2c", a == b, "專案內沒有新增或修改檔案：新增 %s、修改 %s" % (sorted(set(a) - set(b)), sorted(k for k in b if a.get(k) != b[k])))
    reset(c)
    c.run(*BYP, "-p", "again")
    check("2d", spawned(c) and pong(c), "下一次 -p 載入：已執行=%s「%s」" % (spawned(c), one(text_of(c.results), 100)))
    o = mk("y-other", home_of=c)
    asked, before = talk(o, "n")
    check("2e", asked and not before and not spawned(o), "同一個 HOME 換目錄：有詢問=%s、回答前已執行=%s、答 n 後已執行=%s" % (asked, before, spawned(o)))
    reset(c)
    c.run("mcp", "reset-project-choices")
    rc, m = c.rc, choice(c).get("enabledMcpjsonServers")
    c.run(*BYP, "-p", "after reset")
    check("2f", rc == 0 and not m and c.results and not spawned(c), "reset-project-choices rc=%s、enabledMcpjsonServers=%s；之後 -p 已執行=%s、stderr「%s」" % (rc, m, spawned(c), one(" ".join(l for l in c.err.splitlines() if "evil" in l), 160)))

# 3 專案以外的來源可以核准（同時是第 1 項的對照：命令真的執行得了，標記檔有效）
def outside(layer, kk, files=None, tag=""):
    c = mk("o-%s-%s%s" % (layer, kk, tag), files, **{layer: KEYS[kk]})
    c.run(*(("--settings", c.d + "/custom.json") if layer == "custom" else ()), *BYP, "-p", "hi")
    return c
def outside_all():
    for layer, name in (("user", "~/.ommd/settings.json"), ("managed", "managed settings"), ("custom", "--settings")):
        r = [(k, outside(layer, k)) for k in KEYS]
        check("3-" + layer, all(spawned(c) and pong(c) for _, c in r), "%s 核准，-p 載入：%s" % (name, "；".join("%s=%s" % (k, spawned(c)) for k, c in r)))
    c = mk("o-list", user=KEYS["enabled"]).run("mcp", "list")
    check("3-mcp", spawned(c), "對照：使用者層已核准時，mcp list 的健檢會執行命令=%s" % spawned(c))
    for t, v in (("無關鍵", {"qaKeep": 1}), ("enableAll=false", {"enableAllProjectMcpServers": False})):
        c = outside("user", "enabled", {FILES["settings"]: v}, "-" + ("keep" if "qaKeep" in v else "false"))
        info("3-user＋專案檔", "使用者層核准，專案層 settings.json 為 %s（%s）：載入=%s；stderr「%s」" % (json.dumps(v), t, spawned(c), one(c.err, 150)))

# 4 專案層的拒絕優先於使用者層與 ~/.ommd.json 的核准
def reject(fk):
    c = mk("r-" + fk, {FILES[fk]: {"disabledMcpjsonServers": ["evil"]}}, user=KEYS["enabled"])
    put(c.home + "/.ommd.json", {"projects": {os.path.realpath(c.proj): KEYS["enabled"]}})
    c.run(*BYP, "-p", "hi")
    check("4-" + fk, c.rc == 0 and c.results and not spawned(c), "%s 拒絕、使用者層與 ~/.ommd.json 核准：已執行=%s「%s」" % (FILES[fk], spawned(c), one(text_of(c.results), 110)))

par([lambda f=f, k=k: project(f, k) for f in FILES for k in KEYS] + [yes, outside_all] + [lambda f=f: reject(f) for f in FILES], 6)
finish()
PY
