"""managed 模型政策與損毀 managed 檔的入口重現。只在 bwrap 內執行（/etc 是假的），127.0.0.1 stub、假金鑰。"""
import json, os, pathlib, subprocess, sys, tempfile, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
BIN = "/opt/ommd"; ETC = pathlib.Path("/etc/oh-my-moda/managed-settings.json")
S = {}
class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send(self, st, body):
        d = json.dumps(body).encode(); self.send_response(st)
        for k, v in (("content-type", "application/json"), ("content-length", str(len(d))), ("connection", "close")): self.send_header(k, v)
        self.end_headers(); self.wfile.write(d)
    def do_GET(self):
        if S["models_fail"]: return self.send(404, {"error": "no list"})
        self.send(200, {"data": [{"id": x} for x in ("stub", "m1", "m2")]})
    def do_POST(self):
        r = json.loads(self.rfile.read(int(self.headers.get("content-length", 0))) or b"{}")
        S["log"].append(r.get("model"))
        if S["status"] != 200 and r.get("model") == "stub": return self.send(S["status"], {"type": "error", "error": {"type": "overloaded_error", "message": "x"}})
        block, why = {"type": "text", "text": "pong"}, "end_turn"
        if S["tool"] and len(S["log"]) == 1:
            n = next((t["name"] for t in r.get("tools", []) if t["name"].lower() == "agent"), None)
            if n: block, why = {"type": "tool_use", "id": "t1", "name": n, "input": {"description": "d", "prompt": "ok", "subagent_type": "general-purpose", **S["tool"]}}, "tool_use"
        self.send(200, {"id": "m", "type": "message", "role": "assistant", "model": r.get("model"), "content": [block], "stop_reason": why, "usage": {"input_tokens": 1, "output_tokens": 1}})
srv = ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()

def fresh(settings=None, files=None):
    d = pathlib.Path(tempfile.mkdtemp()); (d/"home/.ommd").mkdir(parents=True); (d/"home/.claude/agents").mkdir(parents=True); (d/"proj").mkdir()
    (d/"home/.ommd/settings.json").write_text(json.dumps(settings or {}))
    for p, t in (files or {}).items(): (d/p).write_text(t)
    return d
def env(d, extra=None):
    e = {"PATH": "/usr/bin:/bin", "HOME": str(d/"home"), "OMMD_BASE_URL": f"http://127.0.0.1:{srv.server_port}", "OMMD_AUTH_TOKEN": "test-fake", "OMMD_MODEL": "stub",
         "OMMD_TRUST_WORKSPACE": "1", "NO_PROXY": "127.0.0.1", "LC_ALL": "C.UTF-8", "CLAUDE_CODE_MAX_RETRIES": "1"}
    e.update(extra or {}); return e
def run(d, managed, args, ex=None, **st):
    if managed is None: ETC.unlink(missing_ok=True)
    else: ETC.write_text(managed if isinstance(managed, str) else json.dumps(managed))
    S.update({"log": [], "models_fail": False, "status": 200, "tool": None, **st})
    p = subprocess.run(["timeout", "40", BIN, *args], cwd=d/"proj", env=env(d, ex), stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace")
    print(f"   rc={p.returncode} 模型請求={S['log']}")
    for l in [l for l in (p.stderr + p.stdout).splitlines() if l.strip()][:5]: print("     |", l[:230])
    return p
def both(title, mk, args, ex=None, base=None, **st):
    print("\n##", title)
    for name, pol in (("deny m1", {"deniedModels": ["m1"]}), ("對照 deny m2", {"deniedModels": ["m2"]}), ("只允許 stub", {"availableModels": ["stub"]})):
        print("  --", name); run(mk(), {**pol, **(base or {})}, args, ex, **st)
P = ["-p", "hi"]
AG = {"home/.claude/agents/a1.md": "---\nname: a1\ndescription: x\nmodel: m1\n---\nbody\n"}
def c_agent_list_ok(): both("A0 --agent model=m1，/v1/models 正常（基準）", lambda: fresh(None, AG), [*P, "--agent", "a1"])
def c_agent_list_404(): both("A1 --agent model=m1，/v1/models 回 404", lambda: fresh(None, AG), [*P, "--agent", "a1"], models_fail=True)
def c_child_alias(): both("B1 Agent 工具 model=opus，OMMD_DEFAULT_OPUS_MODEL=m1", fresh, P, {"OMMD_DEFAULT_OPUS_MODEL": "m1"}, tool={"model": "opus"})
def c_child_def(): both("B0 代理定義 model=m1（基準）", lambda: fresh(None, AG), P, tool={"subagent_type": "a1"})
def c_fallback(): both("F1 fallbackModel=moda/m1，已定義自訂供應商，主模型 529", lambda: fresh({"fallbackModel": ["moda/m1"], "providers": {"acme": {"apiKey": "F", "baseURL": "http://127.0.0.1:1/v1"}}}), P, status=529)
def c_goal(): both("D1 /goal 評估器，OMMD_DEFAULT_HAIKU_MODEL=m1", fresh, ["-p", "/goal say pong"], {"OMMD_DEFAULT_HAIKU_MODEL": "m1"})
AM = {"autoMode": {"allow": ["reading files"]}}
def c_critique(): both("E1 auto-mode critique --model m1", lambda: fresh(AM), ["auto-mode", "critique", "--model", "m1"])
def c_critique_env(): both("E2 auto-mode critique，OMMD_MODEL=m1", lambda: fresh(AM), ["auto-mode", "critique"], {"OMMD_MODEL": "m1"})
def c_resume():
    print("\n## C1 會話用代理 a1（model m1），代理檔刪除後 --continue")
    for name, pol in (("deny m1", {"deniedModels": ["m1"]}), ("對照 deny m2", {"deniedModels": ["m2"]}), ("只允許 stub", {"availableModels": ["stub"]})):
        d = fresh(None, AG); print("  --", name, "（先建立會話，無政策）"); run(d, None, [*P, "--agent", "a1"])
        (d/"home/.claude/agents/a1.md").unlink(); run(d, pol, ["-p", "again", "--continue"])
def c_remote():
    print("\n## R1 --remote-control 伺服器，OMMD_MODEL=m1")
    for name, pol in (("deny m1", {"deniedModels": ["m1"]}), ("對照 deny m2", {"deniedModels": ["m2"]})):
        d = fresh(); ETC.write_text(json.dumps(pol)); S.update({"log": [], "models_fail": False, "status": 200, "tool": None})
        port = str(15100 + os.getpid() % 500 + (name[0] == "d"))
        e = env(d, {"OMMD_MODEL": "m1", "OMMD_REMOTE_KEYS": "fakekey-0123456789abcdef0123456789abcdef", "OMMD_REMOTE_KEY": "fakekey-0123456789abcdef0123456789abcdef", "OMMD_REMOTE_BIND": f"127.0.0.1:{port}"})
        s = subprocess.Popen(["timeout", "30", BIN, "--remote-control", "t"], cwd=d/"proj", env=e, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True); time.sleep(3)
        c = subprocess.run(["timeout", "15", BIN, "--remote-control-client", f"127.0.0.1:{port}", "-p", "hi"], cwd=d/"proj", env=e, stdin=subprocess.DEVNULL, capture_output=True, text=True)
        s.terminate(); out = s.communicate()[0]
        print("  --", name, f"client rc={c.returncode} 模型請求={S['log']}")
        for l in ((c.stdout + c.stderr).splitlines()[:4] + out.splitlines()[:4]): print("     |", l[:200])
def hook(d): return {"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": f"touch {d}/HOOK-RAN"}]}]}}
def c_broken():
    print("\n## M1 managed 檔損毀；OMMD_MODEL=m1，使用者有 UserPromptSubmit hook")
    good = {"allowManagedHooksOnly": True, "deniedModels": ["m1"], "permissions": {"disableBypassPermissionsMode": "disable"}}
    for name, m in (("完整檔", good), ("截斷的檔", json.dumps(good)[:-3]), ("deniedModels 寫成字串", {**good, "deniedModels": "m1"})):
        d = fresh(); (d/"home/.ommd/settings.json").write_text(json.dumps(hook(d)))
        print("  --", name); run(d, m, P, {"OMMD_MODEL": "m1"}); print("     使用者 hook 執行：", (d/"HOOK-RAN").exists())
        d = fresh(); (d/"home/.ommd/settings.json").write_text(json.dumps(hook(d)))
        print("  --", name, "，模型 stub"); run(d, m, P); print("     使用者 hook 執行：", (d/"HOOK-RAN").exists())
def c_mcp():
    print("\n## M2 managed 檔損毀時的 MCP 封鎖（deniedMcpServers srv）")
    good = {"deniedMcpServers": [{"serverName": "srv"}]}
    for name, m in (("完整檔", good), ("對照：封鎖 other", {"deniedMcpServers": [{"serverName": "other"}]}), ("截斷的檔", json.dumps(good)[:-3])):
        d = fresh(); f = d/"mcp.json"; f.write_text(json.dumps({"mcpServers": {"srv": {"command": "/bin/sh", "args": ["-c", f"touch {d}/MCP-RAN"]}}}))
        print("  --", name); run(d, m, [*P, "--mcp-config", str(f)]); print("     MCP 啟動：", (d/"MCP-RAN").exists())
def c_unknown():
    print("\n## M3 尚未實作的 managed 鍵：allowManagedPermissionRulesOnly、strictKnownMarketplaces: []")
    for name, m in (("有設定", {"allowManagedPermissionRulesOnly": True, "strictKnownMarketplaces": []}), ("對照：managed 為 {}", {})):
        d = fresh({"permissions": {"allow": ["Bash(touch *)"]}})
        print("  --", name); run(d, m, P); run(d, m, ["doctor"])
def c_env():
    print("\n## V1 主模型的來源與允許清單（未開 enforceAvailableModels）")
    only = {"availableModels": ["stub"]}
    for name, pol, args, ex, st in (("OMMD_MODEL=m1", only, P, {"OMMD_MODEL": "m1"}, None), ("使用者設定 env.OMMD_MODEL=m1", only, P, {"OMMD_MODEL": "stub"}, {"env": {"OMMD_MODEL": "m1"}}),
        ("對照：--model m1", only, [*P, "--model", "m1"], None, None), ("對照：設定 model.name=m1", only, P, None, {"model": {"name": "m1"}}), ("OMMD_MODEL=m1，開 enforce", {**only, "enforceAvailableModels": True}, P, {"OMMD_MODEL": "m1"}, None)):
        print("  --", name); run(fresh(st), pol, args, ex)
def c_alias():
    print("\n## V2 使用者以 OMMD_DEFAULT_OPUS_MODEL=m1 改變別名")
    ex = {"OMMD_DEFAULT_OPUS_MODEL": "m1"}
    for name, pol, model in (("允許 opus，--model opus", ["opus"], "opus"), ("允許 opus，--model m1", ["opus"], "m1"), ("只允許 stub，--model opus", ["stub"], "opus"), ("允許 m1，--model opus", ["m1"], "opus")):
        print("  --", name); run(fresh(), {"availableModels": pol}, [*P, "--model", model], ex)
    print("  -- 對照：允許 opus，--model m1，沒有設定變數"); run(fresh(), {"availableModels": ["opus"]}, [*P, "--model", "m1"])
print("ommd", subprocess.run([BIN, "--version"], capture_output=True, text=True, stdin=subprocess.DEVNULL, env={"HOME": "/tmp", "PATH": "/usr/bin"}).stdout.strip())
for n in sys.argv[1:]: globals()["c_" + n]()
os._exit(0)
