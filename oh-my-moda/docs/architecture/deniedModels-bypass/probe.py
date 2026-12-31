#!/usr/bin/env python3
"""D-409：managed deniedModels 裸名繞過的重現。

只用 127.0.0.1 stub 與假金鑰；每案獨立 HOME（系統暫存目錄或 $PROBE_ROOT，須在 git repo 外）。
managed 設定以 OMMD_MANAGED_SETTINGS_FILE 指向拋棄式檔案（本機沒有系統 managed 檔時才生效）。
用法：python3 -I probe.py [案例代號...]
"""
import hashlib, json, os, pathlib, subprocess, sys, tempfile, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

BIN = os.path.expanduser("~/.cargo/bin/ommd")
MODE = {"moda_status": 200, "subagent": False, "bash": False}


def stub(log, chat):
    class H(BaseHTTPRequestHandler):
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
            self.send(200, {"data": [{"id": "stub"}, {"id": "m1"}, {"id": "ok"}]})

        def do_POST(self):
            raw = self.rfile.read(int(self.headers.get("content-length", 0)))
            req = json.loads(raw or b"{}")
            log.append(req.get("model"))
            if not chat and MODE["moda_status"] != 200:
                return self.send(MODE["moda_status"], {"type": "error", "error": {"type": "overloaded_error", "message": "x"}})
            names = [t.get("name") for t in req.get("tools", [])]
            agent = next((n for n in names if n and n.lower() in ("agent", "task")), None)
            if not chat and MODE["subagent"] and agent and len(log) == 1:
                block = {"type": "tool_use", "id": "toolu_1", "name": agent,
                         "input": {"description": "d", "prompt": "say ok", "subagent_type": "general-purpose"}}
                reason = "tool_use"
            elif not chat and MODE["bash"] and any(n and n.lower() == "bash" for n in names) and len(log) == 1:
                block = {"type": "tool_use", "id": "toolu_1", "name": next(n for n in names if n and n.lower() == "bash"),
                         "input": {"command": "curl -s http://127.0.0.1:1/x > out.txt"}}
                reason = "tool_use"
            else:
                block, reason = {"type": "text", "text": "pong"}, "end_turn"
            if chat:
                return self.send(200, {"id": "c", "object": "chat.completion", "model": "stub",
                                       "usage": {"prompt_tokens": 1, "completion_tokens": 1},
                                       "choices": [{"index": 0, "finish_reason": "stop",
                                                    "message": {"role": "assistant", "content": "pong"}}]})
            self.send(200, {"id": "msg", "type": "message", "role": "assistant", "model": "stub",
                            "content": [block], "stop_reason": reason,
                            "usage": {"input_tokens": 1, "output_tokens": 1}})

    server = ThreadingHTTPServer(("127.0.0.1", 0), H)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


class Case:
    def __init__(self, root, settings=None, agent_model=None):
        self.moda_log, self.acme_log = [], []
        self.moda, self.acme = stub(self.moda_log, False), stub(self.acme_log, True)
        self.dir = pathlib.Path(tempfile.mkdtemp(dir=root))
        for sub in ("home/.ommd", "home/.claude/agents", "proj", "sessions", "memory", "tmp", "interrupts"):
            (self.dir / sub).mkdir(parents=True)
        base = {"providers": {"acme": {"apiKey": "FAKE-ACME", "baseURL": f"http://127.0.0.1:{self.acme.server_port}/v1",
                                   "models": {"m1": {}}}}}
        base.update(settings or {})
        (self.dir / "home/.ommd/settings.json").write_text(json.dumps(base))
        if agent_model:
            (self.dir / "home/.claude/agents/a1.md").write_text(
                f"---\nname: a1\ndescription: probe\nmodel: {agent_model}\n---\nprobe agent\n")

    def run(self, managed, args, env=None):
        (self.dir / "managed.json").write_text(json.dumps(managed))
        d = self.dir
        full = {"PATH": os.environ.get("PATH", ""), "HOME": str(d / "home"), "OMMD_SESSIONS_DIR": str(d / "sessions"),
                "OMMD_MEMORY_DIR": str(d / "memory"), "OMMD_INTERRUPT_DIR": str(d / "interrupts"),
                "OMMD_TMPDIR": str(d / "tmp"), "OMMD_MANAGED_SETTINGS_FILE": str(d / "managed.json"),
                "OMMD_BASE_URL": f"http://127.0.0.1:{self.moda.server_port}", "OMMD_AUTH_TOKEN": "test-fake-token",
                "OMMD_MODEL": "stub", "OMMD_TRUST_WORKSPACE": "1", "NO_PROXY": "127.0.0.1",
                "LC_ALL": "C.UTF-8", "CLAUDE_CODE_MAX_RETRIES": "1"}
        for key, value in (env or {}).items():
            if value is None:
                full.pop(key, None)
            else:
                full[key] = value
        self.moda_log.clear()
        self.acme_log.clear()
        p = subprocess.run(["timeout", "60", BIN, *args], cwd=d / "proj", env=full, stdin=subprocess.DEVNULL,
                           capture_output=True, text=True, errors="replace")
        lines = (p.stderr + p.stdout).splitlines()[:200]
        return {"rc": p.returncode, "moda": list(self.moda_log), "acme": list(self.acme_log),
                "out": [l[:300] for l in lines if l.strip()][:6]}


def deny(name, **extra):
    return {"deniedModels": [name], **extra}


P = ["-p", "hi"]
UNSET = {"OMMD_MODEL": None}
# 代號: (說明, 使用者設定, agent 的 model, 前置呼叫, 參數, env, managed 額外鍵, moda 狀態, 子代理)
CASES = {
    "env": ("OMMD_MODEL=acme/m1", None, None, None, P, {"OMMD_MODEL": "acme/m1"}, {}, 200, False),
    "env-enforce-out": ("OMMD_MODEL＋enforce，清單只有 stub", None, None, None, P, {"OMMD_MODEL": "acme/m1"},
                        {"availableModels": ["stub"], "enforceAvailableModels": True}, 200, False),
    "env-enforce-in": ("OMMD_MODEL＋enforce，清單含 acme/m1", None, None, None, P, {"OMMD_MODEL": "acme/m1"},
                       {"availableModels": ["acme/m1", "stub"], "enforceAvailableModels": True}, 200, False),
    "noenforce-outside": ("未開 enforce，預設 acme/m1 不在清單（deny=m2 應照常執行）", None, None, None, P,
                          {"OMMD_MODEL": "acme/m1"}, {"availableModels": ["stub"]}, 200, False),
    "first-available": ("enforce，預設不在清單，首個條目 acme/m1（改道）", None, None, None, P,
                        {"OMMD_MODEL": "other"}, {"availableModels": ["acme/m1"], "enforceAvailableModels": True}, 200, False),
    "first-available-2": ("enforce，清單 acme/m1、stub：改道應跳過被禁者", None, None, None, P,
                          {"OMMD_MODEL": "other"}, {"availableModels": ["acme/m1", "stub"], "enforceAvailableModels": True}, 200, False),
    "moda-prefix": ("--model moda/m1（已定義自訂供應商）", None, None, None, [*P, "--model", "moda/m1"], UNSET, {}, 200, False),
    "moda-bare": ("--model m1（對照入口）", None, None, None, [*P, "--model", "m1"], UNSET, {}, 200, False),
    "overrides": ("使用者 modelOverrides ok→m1，--model ok", {"modelOverrides": {"ok": "m1"}}, None, None, [*P, "--model", "ok"],
                  UNSET, {}, 200, False),
    "suffix": ("--model m1[1m]", None, None, None, [*P, "--model", "m1[1m]"], UNSET, {}, 200, False),
    "upper": ("--model M1", None, None, None, [*P, "--model", "M1"], UNSET, {}, 200, False),
    "classifier": ("CLAUDE_CODE_AUTO_MODE_MODEL=m1，auto 模式", None, None, None, [*P, "--permission-mode", "auto"],
                   {"CLAUDE_CODE_AUTO_MODE_MODEL": "m1"}, {}, 200, False),
    "settings-model":("使用者 settings model=acme/m1", {"model": "acme/m1"}, None, None, P, UNSET, {}, 200, False),
    "settings-env": ("使用者 settings env.OMMD_MODEL", {"env": {"OMMD_MODEL": "acme/m1"}}, None, None, P, UNSET, {}, 200, False),
    "flag": ("--model acme/m1", None, None, None, [*P, "--model", "acme/m1"], {}, {}, 200, False),
    "alias": ("OMMD_MODEL=opus＋OMMD_DEFAULT_OPUS_MODEL=acme/m1", None, None, None, P,
              {"OMMD_MODEL": "opus", "OMMD_DEFAULT_OPUS_MODEL": "acme/m1"}, {}, 200, False),
    "anthropic-model": ("ANTHROPIC_MODEL=acme/m1", None, None, None, P,
                        {"OMMD_MODEL": None, "ANTHROPIC_MODEL": "acme/m1"}, {}, 200, False),
    "fallback-flag": ("--fallback-model acme/m1（主模型 529）", None, None, None, [*P, "--fallback-model", "acme/m1"],
                      {}, {}, 529, False),
    "fallback-settings": ("settings fallbackModel（主模型 529）", {"fallbackModel": ["acme/m1"]}, None, None, P,
                          {}, {}, 529, False),
    "agent": ("--agent 定義 model=acme/m1", None, "acme/m1", None, [*P, "--agent", "a1"], UNSET, {}, 200, False),
    "agent-env": ("--agent 定義 model=acme/m1（有 OMMD_MODEL）", None, "acme/m1", None, [*P, "--agent", "a1"], {}, {}, 200, False),
    "resume-model": ("--model 建立會話後 --continue", None, None, [*P, "--model", "acme/m1"],
                     ["-p", "again", "--continue"], {}, {}, 200, False),
    "resume-agent": ("--agent 建立會話後 --continue 還原", None, "acme/m1", [*P, "--agent", "a1"],
                     ["-p", "again", "--continue"], UNSET, {}, 200, False),
    "subagent-env": ("CLAUDE_CODE_SUBAGENT_MODEL=acme/m1", None, None, None, P,
                     {"CLAUDE_CODE_SUBAGENT_MODEL": "acme/m1"}, {}, 200, True),
}


def main():
    root = os.environ.get("PROBE_ROOT")
    version = subprocess.run(["timeout", "60", BIN, "--version"], stdin=subprocess.DEVNULL, capture_output=True,
                             text=True, env={"PATH": os.environ.get("PATH", ""), "HOME": tempfile.mkdtemp(dir=root)})
    print("ommd", version.stdout.strip()[:200], "sha256", hashlib.sha256(pathlib.Path(BIN).read_bytes()).hexdigest()[:16])
    print("system managed file exists:", pathlib.Path("/etc/oh-my-moda/managed-settings.json").exists())
    for key in sys.argv[1:] or CASES:
        label, settings, agent_model, setup, args, env, managed, status, sub = CASES[key]
        print(f"\n## {key}: {label}")
        for name in ("m1", "m2"):
            case = Case(root, settings, agent_model)
            if setup:
                MODE.update(moda_status=200, subagent=False, bash=False)
                first = case.run({}, setup, env)
                print(f"  setup(無 deny) rc={first['rc']} moda={first['moda']} acme={first['acme']}")
            MODE.update(moda_status=status, subagent=sub, bash=key == "classifier")
            r = case.run(deny(name, **managed), args, env)
            print(f"  deny={name} rc={r['rc']} moda={r['moda']} acme={r['acme']}")
            for line in r["out"]:
                print(f"    | {line}")


main()
