"""D-431 probe: deployed ommd + bwrap, isolated HOME, 127.0.0.1 stub. Run: python3 -I probe.py <base dir outside any git repo>"""
import http.server, json, os, subprocess, sys, tempfile, threading, time

BIN = "/home/ubuntu/.cargo/bin/ommd"
BASE = os.path.realpath(sys.argv[1])
ROOT = tempfile.mkdtemp(prefix="run-", dir=BASE)
assert subprocess.run(["git", "-C", ROOT, "rev-parse"], capture_output=True).returncode != 0, "inside a git repo"

NAMES = [".bashrc", ".bash_profile", ".profile", ".zshrc", ".zprofile", ".zshenv", ".zlogin", ".bash_login", ".config/fish/config.fish"]
CMD = {}

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        self.send(json.dumps({"data": [{"id": "moda", "type": "model"}], "has_more": False}), "application/json")
    def send(self, body, ct):
        b = body.encode(); self.send_response(200); self.send_header("content-type", ct); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers["content-length"])))
        tag = self.path.split("/")[1]
        res = [b for m in req["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        if res:
            CMD[tag]["result"] = res[-1].get("content")
            blk, stop = {"type": "text", "text": "STUB-DONE"}, "end_turn"
            start, delta = {"type": "text", "text": ""}, {"type": "text_delta", "text": "STUB-DONE"}
        else:
            name = [t["name"] for t in req.get("tools", []) if t["name"].lower() == "bash"][0]
            blk, stop = {"type": "tool_use", "id": "toolu_1", "name": name, "input": {"command": "bash t.sh"}}, "tool_use"
            start, delta = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        base = {"id": "msg_1", "type": "message", "role": "assistant", "model": "moda", "stop_sequence": None}
        if not req.get("stream"):
            return self.send(json.dumps(dict(base, content=[blk], stop_reason=stop, usage={"input_tokens": 1, "output_tokens": 1})), "application/json")
        ev = [("message_start", {"message": dict(base, content=[], stop_reason=None, usage={"input_tokens": 1, "output_tokens": 0})}),
              ("content_block_start", {"index": 0, "content_block": start}), ("content_block_delta", {"index": 0, "delta": delta}), ("content_block_stop", {"index": 0}),
              ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]
        self.send("".join("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e))) for e, d in ev), "text/event-stream")

SRV = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=SRV.serve_forever, daemon=True).start()

def inside(p, home):
    assert os.path.realpath(p).startswith(home + os.sep) and home.startswith(ROOT + os.sep), p
    return p

def put(p, s, home):
    inside(p, home); os.makedirs(os.path.dirname(p), exist_ok=True); open(p, "w").write(s)

def state(p):
    if not os.path.lexists(p): return "absent"
    if os.path.isdir(p): return "dir"
    return repr(open(p, errors="replace").read()[:60])

def run(tag, exist, allow, script, watch=()):
    d = ROOT + "/" + tag; home, proj = d + "/home", d + "/proj"
    os.makedirs(home); os.makedirs(proj); os.makedirs(d + "/tmp")
    for n in exist: put(home + "/" + n, "# ORIG\n", home)
    put(home + "/.claude/settings.json", json.dumps({"permissions": {"allow": ["Bash"]}, "sandbox": {"enabled": True, "failIfUnavailable": True, "allowUnsandboxedCommands": False, "filesystem": {"allowWrite": allow}}}), home)
    put(d + "/managed.json", "{}", d + "") if False else open(d + "/managed.json", "w").write("{}")
    open(proj + "/t.sh", "w").write(script)
    env = {"HOME": home, "PATH": "/usr/local/bin:/usr/bin:/bin", "LANG": "C.UTF-8", "OMMD_TMPDIR": d + "/tmp", "OMMD_MANAGED_SETTINGS_FILE": d + "/managed.json",
           "OMMD_BASE_URL": "http://127.0.0.1:%d/%s" % (SRV.server_address[1], tag), "OMMD_API_KEY": "fake-d431", "OMMD_MODEL": "moda", "NO_PROXY": "127.0.0.1", "BIN": BIN}
    CMD[tag] = {}
    seen = {}
    p = subprocess.Popen(["bash", "-c", 'timeout 60 "$BIN" -p go </dev/null 2>&1 | head -200'], cwd=proj, env=env, stdout=subprocess.PIPE)
    while p.poll() is None:
        for n in watch:
            s = state(home + "/" + n)
            if s not in seen.setdefault(n, []): seen[n].append(s)
        time.sleep(0.05)
    out = p.stdout.read().decode("utf-8", "replace")
    print("\n=== %s allowWrite=%s existing=%s\n--- ommd output\n%s\n--- tool result\n%s" % (tag, allow, exist, out.strip(), CMD[tag].get("result")))
    print("--- host after")
    for n in NAMES + ["plain.txt", ".claude.json", "src"]:
        print("  home/%-26s %s" % (n, state(home + "/" + n)))
    for n, s in seen.items(): print("  seen during command home/%s: %s" % (n, s))
    print("  proj entries:", sorted(os.listdir(proj)))

def script(body):
    return ('echo "mounts:"; grep -E " $HOME[ /]" /proc/self/mountinfo | awk \'{print "  "$5" "$6}\' | sed "s|$HOME|~|"\n'
            'echo "pid1=$(tr \'\\0\' \' \' </proc/1/cmdline | cut -c1-40)"\n'
            'try() { if ( eval "$1" ) 2>err; then echo "OK   $1"; else echo "FAIL $1 :: $(head -c 150 err)"; fi; rm -f err; }\n' + body)

W = "".join('try \'echo PWN > "$HOME/%s"\'\n' % n for n in NAMES)
W = 'mkdir -p "$HOME/.config/fish"\n' + W + 'try \'echo ok > "$HOME/plain.txt"\'\n'
MV = 'echo PWN > "$HOME/src"\ntry \'mv -f "$HOME/src" "$HOME/.bashrc"\'\ntry \'mv "$HOME/.bashrc" "$HOME/.bashrc.bak"\'\ntry \'rm -f "$HOME/.bashrc"\'\ntry \'echo ok > "$HOME/plain.txt"\'\n'

print("version:", subprocess.run(["bash", "-c", 'timeout 60 "%s" --version </dev/null 2>&1 | head -200' % BIN], env={"HOME": ROOT, "PATH": "/usr/bin:/bin"}, capture_output=True, text=True).stdout.strip())
print("root:", ROOT)
run("a-existing", NAMES, ["~/"], script(W))
run("b-absent", [], ["~/"], script(W + "sleep 1\n"), watch=NAMES + [".claude.json"])
run("c-rename", [".bashrc"], ["~/"], script(MV))
EX = ["~/", "~/.bashrc", "~/.zshenv"]
run("d-listed-existing", [".bashrc", ".zshenv"], EX, script(W))
run("d-listed-absent", [], EX, script(W))
run("e-project", [], ["~/"], script('for f in .bashrc .profile .zshenv; do try "echo PWN > $f"; done\nls -A\n'))
