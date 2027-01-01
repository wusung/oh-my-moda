#!/usr/bin/env python3
"""D-409 第二批：safeguard 替代、goal 評估、沙箱網路判定、取模型清單失敗、resume 代理已不存在。

同 probe.py 的限制：127.0.0.1 stub、假金鑰、每案獨立 HOME（$PROBE_ROOT，git repo 外）。
用法：python3 -I probe2.py [案例代號...]
"""
import hashlib, json, os, pathlib, subprocess, sys, tempfile, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

BIN = os.path.expanduser("~/.cargo/bin/ommd")
MODE = {"list_status": 200, "safeguard": False, "tool": None}
LOG = []


class Stub(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def send(self, status, body):
        data = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(data)))
        self.send_header("connection", "close")
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if MODE["list_status"] != 200:
            return self.send(MODE["list_status"], {"error": "x"})
        self.send(200, {"data": [{"id": i} for i in ("stub", "m1", "Opus 5.5", "Opus 5")]})

    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length", 0))) or b"{}")
        LOG.append(req.get("model"))
        if MODE["safeguard"] and req.get("model") == "Opus 5.5":
            return self.send(400, {"type": "error", "error": {"type": "invalid_request_error", "message": "cryptanalysis safeguard"}})
        names = [t.get("name") for t in req.get("tools", [])]
        bash = next((n for n in names if n and n.lower() == "bash"), None)
        if MODE["tool"] and bash and len(LOG) == 1:
            block, reason = {"type": "tool_use", "id": "toolu_1", "name": bash, "input": {"command": MODE["tool"]}}, "tool_use"
        else:
            block, reason = {"type": "text", "text": "pong"}, "end_turn"
        self.send(200, {"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": [block],
                        "stop_reason": reason, "usage": {"input_tokens": 1, "output_tokens": 1}})


SERVER = ThreadingHTTPServer(("127.0.0.1", 0), Stub)
threading.Thread(target=SERVER.serve_forever, daemon=True).start()


class Case:
    def __init__(self, root, settings=None, agent_model=None):
        self.dir = pathlib.Path(tempfile.mkdtemp(dir=root))
        for sub in ("home/.ommd", "home/.claude/agents", "proj", "sessions", "memory", "tmp", "interrupts"):
            (self.dir / sub).mkdir(parents=True)
        (self.dir / "home/.ommd/settings.json").write_text(json.dumps(settings or {}))
        self.agent = self.dir / "home/.claude/agents/a1.md"
        if agent_model:
            self.agent.write_text(f"---\nname: a1\ndescription: probe\nmodel: {agent_model}\n---\nprobe agent\n")

    def run(self, denied, args, env=None):
        d = self.dir
        (d / "managed.json").write_text(json.dumps({"deniedModels": [denied]} if denied else {}))
        full = {"PATH": os.environ.get("PATH", ""), "HOME": str(d / "home"), "OMMD_SESSIONS_DIR": str(d / "sessions"),
                "OMMD_MEMORY_DIR": str(d / "memory"), "OMMD_INTERRUPT_DIR": str(d / "interrupts"),
                "OMMD_TMPDIR": str(d / "tmp"), "OMMD_MANAGED_SETTINGS_FILE": str(d / "managed.json"),
                "OMMD_BASE_URL": f"http://127.0.0.1:{SERVER.server_port}", "OMMD_AUTH_TOKEN": "test-fake-token",
                "OMMD_MODEL": "stub", "OMMD_TRUST_WORKSPACE": "1", "NO_PROXY": "127.0.0.1",
                "LC_ALL": "C.UTF-8", "CLAUDE_CODE_MAX_RETRIES": "1"}
        for key, value in (env or {}).items():
            full.pop(key, None) if value is None else full.__setitem__(key, value)
        LOG.clear()
        p = subprocess.run(["timeout", "45", BIN, *args], cwd=d / "proj", env=full, stdin=subprocess.DEVNULL,
                           capture_output=True, text=True, errors="replace")
        lines = (p.stderr + p.stdout).splitlines()[:200]
        return p.returncode, list(LOG), [l[:260] for l in lines if l.strip() and "note: auto permission" not in l][:5]


P = ["-p", "hi"]


def one(root, key, denied):
    MODE.update(list_status=200, safeguard=False, tool=None)
    if key == "safeguard":
        MODE["safeguard"] = True
        return "Opus 5", Case(root).run(denied, [*P, "--model", "Opus 5.5"], {"OMMD_MODEL": None})
    if key == "goal":
        return "m1", Case(root).run(denied, ["-p", "/goal the reply contains the word zebra", "--max-turns", "3"], {"OMMD_DEFAULT_HAIKU_MODEL": "m1"})
    if key == "sandbox-net":
        MODE["tool"] = "curl -s -m 5 http://example.invalid/ > out.txt"
        case = Case(root, {"sandbox": {"enabled": True}})
        return "m1", case.run(denied, [*P, "--permission-mode", "auto", "--allowedTools", "Bash(curl:*)"],
                              {"CLAUDE_CODE_AUTO_MODE_MODEL": "m1"})
    if key == "agent-list-fail":
        MODE["list_status"] = 500
        return "m1", Case(root, agent_model="m1").run(denied, [*P, "--agent", "a1"], {"OMMD_MODEL": None})
    if key == "agent-list-ok":
        return "m1", Case(root, agent_model="m1").run(denied, [*P, "--agent", "a1"], {"OMMD_MODEL": None})
    if key == "resume-gone":
        case = Case(root, agent_model="m1")
        first = case.run(None, [*P, "--agent", "a1"], {"OMMD_MODEL": None})
        print(f"  setup(無 deny) rc={first[0]} 送出={first[1]}")
        case.agent.unlink()
        return "m1", case.run(denied, ["-p", "again", "--continue"], {"OMMD_MODEL": None})
    raise KeyError(key)


def main():
    root = os.environ.get("PROBE_ROOT")
    print("ommd sha256", hashlib.sha256(pathlib.Path(BIN).read_bytes()).hexdigest()[:16])
    for key in sys.argv[1:] or ["safeguard", "goal", "sandbox-net", "agent-list-fail", "resume-gone"]:
        print(f"\n## {key}")
        target = {"safeguard": "Opus 5"}.get(key, "m1")
        for denied in (target, "m2"):
            _, (rc, sent, out) = one(root, key, denied)
            print(f"  deny={denied} rc={rc} 送出={sent}")
            for line in out:
                print(f"    | {line}")


main()
