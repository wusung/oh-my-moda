#!/usr/bin/env python3
"""D-410：壞掉的 JSON 被寫入指令覆寫的重現。

部署版 ommd、隔離 HOME（$PROBE_ROOT，git repo 外）、127.0.0.1 stub、假金鑰。
每案：目標檔先寫壞 JSON（尾逗號），執行指令，回報結束碼、位元組是否改變、原內容的標記是否還在。
用法：python3 -I probe.py [案例代號...]
"""
import hashlib, json, os, pathlib, re, subprocess, sys, tempfile, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

BIN = os.path.expanduser("~/.cargo/bin/ommd")
BROKEN = '{"permissions":{"deny":["Bash(rm:*)"]},"KEEP":"FAKE-MARK",}\n'
ARRAY = '["KEEP","FAKE-MARK"]\n'


class Stub(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def reply(self, body):
        data = json.dumps(body).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(data)))
        self.send_header("connection", "close")
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        self.reply({"data": [{"id": "stub"}]})

    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length", 0)))
        self.reply({"id": "m", "type": "message", "role": "assistant", "model": "stub", "stop_reason": "end_turn",
                    "content": [{"type": "text", "text": "pong"}], "usage": {"input_tokens": 1, "output_tokens": 1}})


SERVER = ThreadingHTTPServer(("127.0.0.1", 0), Stub)
threading.Thread(target=SERVER.serve_forever, daemon=True).start()


def run(d, args):
    env = {"PATH": os.environ.get("PATH", ""), "HOME": str(d / "home"), "OMMD_SESSIONS_DIR": str(d / "sessions"),
           "OMMD_MEMORY_DIR": str(d / "memory"), "OMMD_TMPDIR": str(d / "tmp"),
           "OMMD_BASE_URL": f"http://127.0.0.1:{SERVER.server_port}", "OMMD_AUTH_TOKEN": "test-fake-token",
           "OMMD_MODEL": "stub", "OMMD_TRUST_WORKSPACE": "1", "NO_PROXY": "127.0.0.1", "LC_ALL": "C.UTF-8"}
    p = subprocess.run(["timeout", "30", BIN, *args], cwd=d / "proj", env=env, stdin=subprocess.DEVNULL,
                       capture_output=True, text=True, errors="replace")
    lines = [l[:220] for l in (p.stderr + p.stdout).splitlines()[:200] if l.strip()]
    return p.returncode, lines


def import_digest(d):
    for line in run(d, ["import", "codex", "--dry-run"])[1]:
        found = re.search(r"Digest[^:]*: ([0-9a-f]{64})", line)
        if found:
            return found.group(1)
    return "none"


# 代號: (目標檔（相對沙盒）, 參數；None 表示 import 需先取 digest)
CASES = {
    "output-style": ("proj/.claude/settings.local.json", ["-p", "/output-style Explanatory"]),
    "import": ("proj/.claude/settings.json", None),
    "accept-program": ("home/.moda/accepted-programs.json", ["accept-program", "/bin/true"]),
    "mcp-logout": ("home/.claude/mcp-credentials.json", ["mcp", "logout", "srv"]),
    "autocompact": ("home/.ommd/settings.json", ["autocompact", "50%"]),
    "recap": ("home/.ommd/settings.json", ["-p", "/recap off"]),
    "mcp-add-project": ("proj/.mcp.json", ["mcp", "add", "-s", "project", "srv", "--", "true"]),
    "mcp-add-user": ("home/.claude.json", ["mcp", "add", "-s", "user", "srv", "--", "true"]),
}


def main():
    root = os.environ.get("PROBE_ROOT")
    print("ommd sha256", hashlib.sha256(pathlib.Path(BIN).read_bytes()).hexdigest()[:16])
    for key in sys.argv[1:] or CASES:
        target, args = CASES[key]
        print(f"\n## {key}: {target}")
        for label, content in (("壞 JSON", BROKEN), ("頂層陣列", ARRAY)):
            d = pathlib.Path(tempfile.mkdtemp(dir=root))
            for sub in ("home/.ommd", "home/.claude", "home/.codex", "home/.moda", "proj/.claude", "sessions", "memory", "tmp"):
                (d / sub).mkdir(parents=True, exist_ok=True)
            (d / "home/.codex/config.toml").write_text('model = "stub"\n')
            path = d / target
            path.write_text(content)
            argv = args or ["import", "codex", f"--yes={import_digest(d)}"]
            rc, lines = run(d, argv)
            after = path.read_text(errors="replace")
            print(f"  [{label}] rc={rc} 改變={after != content} 標記仍在={'FAKE-MARK' in after}")
            if after != content:
                print(f"    寫後: {' '.join(after.split())[:200]}")
            for line in lines[:3]:
                print(f"    | {line.replace(str(d), '<sandbox>')}")


main()
