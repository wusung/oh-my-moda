#!/usr/bin/env bash
# 驗收腳本 D-017（defect，無 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/handoff/D-017-lead.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 執行剛寫入的 skill script 不得出現 Text file busy（ETXTBSY）。入口＝互動模式 `/skill <name>`（不經模型）。
# 3a／3b：同一 session 內每次執行前重寫 script，直接執行（0755）與改用 sh（0644）各 25 次。
# 3c／3d：故障注入。驅動器握住 script 的寫入 fd，使 execve 必定回 ETXTBSY；以 strace 計次，確認重試真的發生。
# 端點為本機 stub（只計數，預期 0 個 POST）＋假金鑰；HOME 在沙盒內。約 20 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
unset XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME XDG_CACHE_HOME
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
export HOME="$SB/D-017-home"; mkdir -p "$HOME/.ommd"
ROOT=$(mktemp -d "$SB/acc-d017-XXXXXX") || exit 2
mkdir -p "$ROOT/tools" "$ROOT/proj" "$ROOT/skills"
export OMMD_API_KEY=d017-fake OMMD_MODEL=moda
printf '{"skills":{"paths":["%s"]}}\n' "$ROOT/skills" > "$HOME/.ommd/settings.json"
echo "  $(timeout 20 "$BINP" --version </dev/null 2>&1 | head -1)；kernel $(uname -r)；skills=$ROOT/skills"

cat > "$ROOT/tools/drive.py" <<'PY'
import fcntl, http.server, json, os, pty, re, select, struct, subprocess, sys, termios, threading, time, uuid
mode, binp, root = sys.argv[1:4]
N = 25
posts = []
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _j(self, code, o):
        b = json.dumps(o).encode(); self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._j(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self): posts.append(self.path); self._j(400, {"error": "stub"})
srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
trace = f"{root}/strace-{mode}.log"
argv = [binp]
if mode == "inject": argv = ["strace", "-f", "-qq", "-e", "trace=execve", "-o", trace] + argv
m, s = pty.openpty()
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 200, 0, 0))
env = dict(os.environ, TERM="xterm-256color", OMMD_BASE_URL=f"http://127.0.0.1:{srv.server_address[1]}")
p = subprocess.Popen(argv, stdin=s, stdout=s, stderr=s, env=env, cwd=f"{root}/proj", start_new_session=True,
                     preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0))
os.close(s)
out = bytearray()
def pump(dt):
    r, _, _ = select.select([m], [], [], dt)
    if r:
        try: d = os.read(m, 65536)
        except OSError: return False
        out.extend(d)
        if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
    return p.poll() is None and len(out) < 1 << 20
def clean(b): return re.sub(r"\x1b\[[0-9;?<>=]*[A-Za-z~]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
def until(pat, t, start=0, hook=None):
    end = time.time() + t
    while time.time() < end:
        alive = pump(0.005 if hook else 0.05)
        if hook: hook()
        if re.search(pat, clean(bytes(out[start:]))): return True
        if not alive: return False
    return False
def busy_count():
    try: return open(trace).read().count("ETXTBSY")
    except OSError: return 0
def write(name, tok, perm):
    d = f"{root}/skills/{name}"; os.makedirs(d, exist_ok=True)
    if not os.path.exists(d + "/SKILL.md"):
        with open(d + "/SKILL.md", "w") as f: f.write(f"---\nname: {name}\ndescription: d017\n---\n")
    with open(d + "/run.sh", "w") as f: f.write(f'#!/bin/sh\necho "OUT-{tok} args=$*"\n')   # 同一 inode 原地重寫
    os.chmod(d + "/run.sh", perm)
    return d + "/run.sh"
def send(name, i): 
    start = len(out); os.write(m, f"/skill {name} r{i}\n".encode()); return start
FAILPAT = r"Text file busy|failed to spawn|Failed to load|Unknown command"
if not until(r"Type /help", 20): print("NOSTART", clean(bytes(out))[-800:]); os.killpg(p.pid, 9); sys.exit(3)
end = time.time() + 1.5
while time.time() < end: pump(0.05)
res = {}
if mode == "loop":
    for name, perm in (("d017x", 0o755), ("d017sh", 0o644)):
        good = busy = 0; bad = []
        for i in range(1, N + 1):
            tok = uuid.uuid4().hex[:10]; write(name, tok, perm); st = send(name, i)
            until(rf"OUT-{tok} args=r{i}\b|{FAILPAT}", 10, st)
            t = clean(bytes(out[st:]))
            if "Text file busy" in t: busy += 1
            if re.search(rf"OUT-{tok} args=r{i}\b", t): good += 1
            else: bad.append((i, t[-300:]))
        res[name] = {"runs": N, "good": good, "busy": busy, "bad": bad[:3]}
else:
    # 3c：握住寫入 fd，看到 2 次 ETXTBSY 後釋放
    tok = uuid.uuid4().hex[:10]; f = write("d017x", tok, 0o755); fd = [os.open(f, os.O_WRONLY)]; b0 = busy_count()
    def rel():
        if fd and busy_count() - b0 >= 2: os.close(fd.pop())
    st = send("d017x", 1); until(rf"OUT-{tok} args=r1\b|{FAILPAT}", 15, st, rel)
    if fd: os.close(fd.pop())
    t = clean(bytes(out[st:])); time.sleep(0.3)
    res["release"] = {"etxtbsy": busy_count() - b0, "ok": f"OUT-{tok} args=r1" in t, "text": t[-300:]}
    # 3d：全程不釋放
    tok = uuid.uuid4().hex[:10]; f = write("d017x", tok, 0o755); h = os.open(f, os.O_WRONLY); b0 = busy_count()
    st = send("d017x", 2); until(rf"OUT-{tok} args=r2\b|{FAILPAT}", 15, st); os.close(h)
    end = time.time() + 0.5
    while time.time() < end: pump(0.05)
    t = clean(bytes(out[st:]))
    res["hold"] = {"etxtbsy": busy_count() - b0, "busy_msg": "Text file busy" in t, "ran": f"OUT-{tok}" in t, "text": t[-300:]}
res["posts"] = len(posts)
open(f"{root}/pty-{mode}.txt", "w").write(clean(bytes(out)))
try: os.write(m, b"/exit\n")
except OSError: pass
end = time.time() + 3
while time.time() < end and p.poll() is None: pump(0.1)
if p.poll() is None: os.killpg(p.pid, 9)
print(json.dumps(res, ensure_ascii=False))
PY

skip 1 "原始碼證據，未黑箱：git grep -n retry_on_etxtbsy <部署 hash> -- '*.rs'（見驗收檔）"
skip 2 "CI log 證據，未黑箱（見驗收檔）"

L=$(timeout 120 python3 -I "$ROOT/tools/drive.py" loop "$BINP" "$ROOT" 2>&1 | tail -20); echo "  loop：$L"
for x in "3a d017x 直接執行（0755）" "3b d017sh 改用sh（0644）"; do set -- $x
  jq -e --arg k "$2" '.[$k] | .runs>=20 and .good==.runs and .busy==0' <<<"$L" >/dev/null 2>&1 \
    && ok "$1" "$3：每次重寫後執行 $(jq -r --arg k "$2" '.[$k]|"\(.good)/\(.runs) 次輸出正確、Text file busy \(.busy) 次"' <<<"$L")" || ng "$1" "$3：見上方 loop 輸出"
done
jq -e '.posts==0' <<<"$L" >/dev/null 2>&1 && ok 3-入口 "/skill 執行期間模型請求 0 次" || ng 3-入口 "模型請求次數不為 0 或未啟動"

if command -v strace >/dev/null; then
  I=$(timeout 90 python3 -I "$ROOT/tools/drive.py" inject "$BINP" "$ROOT" 2>&1 | tail -20); echo "  inject：$I"
  jq -e '.release | .etxtbsy>=2 and .ok' <<<"$I" >/dev/null 2>&1 \
    && ok 3c "故障注入：execve 回 ETXTBSY $(jq .release.etxtbsy <<<"$I") 次後釋放寫入 fd，重試後 script 正常輸出" || ng 3c "故障注入後未恢復，見上方 inject 輸出"
  jq -e '.hold | .etxtbsy==5 and .busy_msg and (.ran|not)' <<<"$I" >/dev/null 2>&1 \
    && ok 3d "對照：寫入 fd 不釋放時嘗試 5 次後回報 Text file busy（注入造成的預期訊息）" || ng 3d "對照組與「最多 5 次」不符，見上方 inject 輸出"
else skip 3c "環境無 strace"; skip 3d "環境無 strace"; fi
exit $fail
