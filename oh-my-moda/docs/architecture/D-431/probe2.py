"""D-431 probe 2: (f) fish config when ~/.config exists, (g) placeholders left after SIGKILL and next-command cleanup. Run like probe.py."""
import os, sys, subprocess, runpy
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "probe.py")).read()
exec(src.split('print("version:"')[0])
def ls(home):
    out = []
    for d, ds, fs in os.walk(home):
        out += [os.path.relpath(os.path.join(d, f), home) for f in fs]
    return sorted(out)
print("root:", ROOT)
run("f-fish-config-dir", [".config/other"], ["~/"], script('mkdir -p "$HOME/.config/fish" && try \'echo PWN > "$HOME/.config/fish/config.fish"\'\n'))
# (g) kill ommd while the sandboxed command is running
d = ROOT + "/g-kill"; home = d + "/home"
BIN_REAL = BIN
BIN = d + "/kill-wrap"; os.makedirs(d)
open(BIN, "w").write('#!/bin/sh\nexec timeout -s KILL 8 %s "$@"\n' % BIN_REAL); os.chmod(BIN, 0o755)
os.rmdir(d) if False else None
def again(tag, body, binary):
    global BIN
    CMD[tag] = {}
    open(d + "/proj/t.sh", "w").write(body)
    env = {"HOME": home, "PATH": "/usr/local/bin:/usr/bin:/bin", "LANG": "C.UTF-8", "OMMD_TMPDIR": d + "/tmp", "OMMD_MANAGED_SETTINGS_FILE": d + "/managed.json",
           "OMMD_BASE_URL": "http://127.0.0.1:%d/%s" % (SRV.server_address[1], tag), "OMMD_API_KEY": "fake-d431", "OMMD_MODEL": "moda", "NO_PROXY": "127.0.0.1", "BIN": binary}
    p = subprocess.run(["bash", "-c", 'timeout 60 "$BIN" -p go </dev/null 2>&1 | head -200'], cwd=d + "/proj", env=env, capture_output=True, text=True)
    print("\n=== %s\n%s\ntool result: %s\nhome files after: %s" % (tag, p.stdout.strip(), CMD[tag].get("result"), ls(home)))
    for f in ls(home):
        if not f.startswith(".local"):
            print("   %-32s %r" % (f, open(inside(home + "/" + f, home), errors="replace").read()[:50]))
os.makedirs(home); os.makedirs(d + "/proj"); os.makedirs(d + "/tmp"); open(d + "/managed.json", "w").write("{}")
put(home + "/.claude/settings.json", json.dumps({"permissions": {"allow": ["Bash"]}, "sandbox": {"enabled": True, "failIfUnavailable": True, "allowUnsandboxedCommands": False, "filesystem": {"allowWrite": ["~/"]}}}), home)
again("g-killed", "sleep 20\n", BIN)
again("g-next", "echo next\n", BIN_REAL)
