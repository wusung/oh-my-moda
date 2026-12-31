#!/usr/bin/env bash
# 驗收腳本 D-210（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 的 D-210 列；
# 細節 handoff/D-210-swe-20262774.md「Lead 設計」、docs/usage.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# 只用本機 stub 與隔離 HOME；伺服器網址指向本機 stub，不連外。約 15 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-210-home"; mkdir -p "$HOME"
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-210 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

U = URL + "/mcpsrv/mcp"
MSG = '''MCP server '%s': Invalid configuration: it has a "url" but no "type". Add "type": "http" (or "sse" / "ws").'''


def files(c):
    """HOME 與專案內所有檔案的內容（判斷有沒有寫入任何設定）。"""
    out = {}
    for base in (c.home, c.proj):
        for d, _, fs in os.walk(base):
            for f in fs:
                p = os.path.join(d, f)
                try:
                    out[p] = open(p, errors="replace").read()
                except OSError:
                    pass
    return out


def servers(c):
    """{名稱: 定義}，取自寫出的 JSON 設定檔。"""
    found = {}

    def walk(o):
        if isinstance(o, dict):
            if isinstance(o.get("mcpServers"), dict):
                found.update(o["mcpServers"])
            for v in o.values():
                walk(v)

    for p, s in files(c).items():
        try:
            walk(json.loads(s))
        except ValueError:
            pass
    return found


def add(c, name, obj, *extra, stdin=False):
    if stdin:
        p = subprocess.run(["timeout", "20", BIN, "mcp", "add-json", *extra, name, "-"], cwd=c.proj, env=c.env, input=json.dumps(obj).encode(), capture_output=True)
        c.rc, c.out, c.err = p.returncode, p.stdout.decode(), p.stderr.decode()
    else:
        c.run("mcp", "add-json", *extra, name, json.dumps(obj), t=20)
    print("INFO %s %s rc=%s err=%s" % (c.tag, name, c.rc, one(c.err, 300)), flush=True)
    return c


def rejected():
    for scope in ("local", "user", "project"):
        c = Case("rej-" + scope)
        add(c, "keep", {"type": "http", "url": U}, "-s", scope)
        before = files(c)
        check("1-" + scope + "-ctl", c.rc == 0 and "keep" in servers(c), "對照（%s）：加上 type:http 會寫入" % scope)
        add(c, "bad", {"url": U}, "-s", scope)
        check("1a-" + scope, c.rc == 1 and MSG % "bad" in c.err, "只有 url（%s）：結束碼 1、訊息要求補 type：rc=%s %s" % (scope, c.rc, c.err))
        after = files(c)
        check("1b-" + scope, "bad" not in servers(c) and not any('"bad"' in s for s in after.values()) and "keep" in servers(c),
              "設定檔沒有該伺服器，原有伺服器保留")
        check("1c-" + scope, {p: s for p, s in after.items() if p.endswith((".claude.json", ".mcp.json", ".ommd.json", "settings.json", "settings.local.json"))} ==
              {p: s for p, s in before.items() if p.endswith((".claude.json", ".mcp.json", ".ommd.json", "settings.json", "settings.local.json"))}, "設定檔內容完全不變")


def variants():
    for tag, obj, stdin in (("empty", {"type": "", "url": U}, False), ("blank", {"type": "  ", "url": U}, False), ("stdin", {"url": U}, True),
                            ("hdr", {"url": U, "headers": {"Authorization": "Bearer qa-HDRSECRET-123456"}}, False)):
        c = add(Case("v-" + tag), "bad", obj, stdin=stdin)
        check("1d-" + tag, c.rc == 1 and 'no "type"' in c.err and "bad" not in servers(c) and "HDRSECRET" not in c.out + c.err, "%s：拒絕且不寫入、不印標頭值（rc=%s）" % (tag, c.rc))
    c = add(Case("v-stdin-ok"), "good", {"type": "http", "url": U}, stdin=True)
    check("1d-ctl", c.rc == 0 and servers(c).get("good", {}).get("type") == "http", "對照：stdin 加 type 可註冊")


def accepted():
    for tag, obj, want in (("http", {"type": "http", "url": U}, "http"), ("sse", {"type": "sse", "url": U}, "sse"),
                           ("ws", {"type": "ws", "url": "ws://127.0.0.1:9/x"}, "ws"), ("shttp", {"type": "streamable-http", "url": U}, None),
                           ("cmd", {"command": "true", "args": ["x"]}, "stdio"), ("cmdurl", {"command": "true", "url": U}, "stdio")):
        c = add(Case("a-" + tag), "good", obj)
        got = servers(c).get("good")
        g = Case.run(c, "mcp", "get", "good", t=30).out
        check("2-" + tag, got is not None and (want is None or got.get("type", "stdio") == want), "%s → 照常註冊（寫入 %s）；get：%s" % (tag, got, one(g, 200)))


def unchanged():
    c = Case("cfg")
    put(c.proj + "/.mcp.json", {"mcpServers": {"onlyurl": {"url": U}}})
    put(c.home + "/.claude.json", {"mcpServers": {"useronly": {"url": U}}})
    for n in ("onlyurl", "useronly"):
        g = c.run("mcp", "get", n, t=30)
        out = g.out + g.err
        check("3-" + n, g.rc == 0 and re.search(r"\bhttp\b", out.replace("http://", "")) is not None and 'no "type"' not in out, "既有設定檔只有 url 仍判為 http（D-207 不變）：%s" % one(out, 250))
    n0 = len(REQS.get("mcpsrv", []))
    c2 = Case("flag")
    put(c2.d + "/mcp.json", {"mcpServers": {"flagonly": {"url": U}}})
    c2.run("--mcp-config", c2.d + "/mcp.json", "-p", "go")
    got = [r["req"].get("method") for r in REQS.get("mcpsrv", [])[n0:]]
    check("4", c2.rc == 0 and "initialize" in got and 'no "type"' not in c2.err, "--mcp-config 只有 url 仍以 http 連線（伺服器收到 %s）" % got)


REQS["mcpsrv"] = []
rejected()
variants()
accepted()
unchanged()
finish()
PY
