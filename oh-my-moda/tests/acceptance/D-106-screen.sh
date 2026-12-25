#!/usr/bin/env bash
# 補測 D-106 #28i、#29i（互動模式，整屏判讀；僅補測、不判定）。依 handoff/V0110RC3-D106-accept-qa.md：
#   (1) AC-168-28 互動：429 等待中，整屏同時出現原因、秒數與 attempt x/y
#   (2) AC-168-29 互動：等待中送 Ctrl+C，記錄送出時間點、1 秒內輸入列出現與否、整屏文字
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。HOME 為沙盒假 HOME；模型＝127.0.0.1 stub 一律回 429；金鑰為假值。
# 畫面以 pyte（經 uv venv 安裝於沙盒）還原為 160x40 整屏，不只看位元組。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
command -v uv >/dev/null || { echo "需要 uv"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/D-106-screen-home"; mkdir -p "$HOME" || exit 2
ROOT="$SB/acc-D-106-screen"; rm -rf "$ROOT"; mkdir -p "$ROOT/proj" || exit 2
git -C "$ROOT/proj" init -q -b main
printf '%s\n' '{"permissions":{"defaultMode":"bypassPermissions"}}' > "$ROOT/bypass.json"
uv venv -q "$ROOT/venv" && uv pip install -q --python "$ROOT/venv/bin/python" pyte || { echo "FAIL setup 無法安裝 pyte"; exit 2; }
cat > "$ROOT/drv.py" <<'PY'
import http.server, json, os, pty, re, select, sys, threading, time, fcntl, termios, struct
import pyte
ROOT, BIN = sys.argv[1], sys.argv[2]
T0 = time.time(); REQ = []; LOCK = threading.Lock()
def ts(): return "%.3f" % (time.time() - T0)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        b = json.dumps({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False}).encode()
        self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        with LOCK: REQ.append(ts())
        b = json.dumps({"type": "error", "error": {"type": "rate_limit_error", "message": "D106 screen stub 429"}}).encode()
        self.send_response(429); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
S = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); S.daemon_threads = True
threading.Thread(target=S.serve_forever, daemon=True).start()
URL = "http://127.0.0.1:%d" % S.server_address[1]
H_ROWS, H_COLS = 40, 160
screen = pyte.Screen(H_COLS, H_ROWS); stream = pyte.ByteStream(screen)
buf = bytearray()
env = {"PATH": os.environ["PATH"], "HOME": os.environ["HOME"], "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TERM": "xterm-256color",
       "OMMD_BASE_URL": URL, "OMMD_API_KEY": "qa-d106-" + os.urandom(8).hex(), "OMMD_MODEL": "moda",
       "OMMD_SETTINGS_FILE": ROOT + "/bypass.json", "NO_PROXY": "127.0.0.1", "no_proxy": "127.0.0.1"}
pid, fd = pty.fork()
if pid == 0:
    os.chdir(ROOT + "/proj"); os.execvpe(BIN, [BIN], env)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", H_ROWS, H_COLS, 0, 0))
def pump(sec):
    end = time.time() + sec
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.02)
        if not r: continue
        try: d = os.read(fd, 65536)
        except OSError: return False
        if not d: return False
        buf.extend(d); stream.feed(d)
        if b"\x1b[6n" in d: os.write(fd, b"\x1b[1;1R")
    return True
def lines(): return [l.rstrip() for l in screen.display]
def text(): return "\n".join(lines())
def alive():
    w, _ = os.waitpid(pid, os.WNOHANG); return w == 0
def dump(title):
    print("=== %s（t=%s）===" % (title, ts()), flush=True)
    for i, l in enumerate(lines()): print("%02d|%s" % (i, l), flush=True)
    print("=== /%s ===" % title, flush=True)
print("INFO sha256=" + os.popen("sha256sum $(readlink -f $(command -v %s)) | cut -c1-64" % BIN).read().strip(), flush=True)
pump(4)
for _ in range(60):   # 首次啟動的信任對話框：游標下移到 Yes 後確認（同 D-106.sh 處理）
    if "Trust this folder" in text():
        os.write(fd, b"\x1b[B"); pump(0.5); os.write(fd, b"\r"); pump(3); break
    if not pump(0.2): break
dump("啟動後整屏（送出前）")
os.write(fd, b"hi\r"); t_send = ts()
print("INFO 送出 hi 於 t=%s" % t_send, flush=True)
hit = None; end = time.time() + 40
while time.time() < end:
    pump(0.1)
    full = text()
    m = re.search(r"HTTP 429.*?retrying in (\d+)\s*s.*?attempt (\d+)\s*/\s*(\d+)", full, re.S)
    if m: hit = m; break
dump("(1) 等待中整屏")
print("RESULT1 req_count=%d alive=%s" % (len(REQ), alive()), flush=True)
if hit:
    print("OBS1 整屏同時含：原因=HTTP 429；秒數=%ss；attempt %s/%s（同一畫面快照）" % (hit.group(1), hit.group(2), hit.group(3)), flush=True)
else:
    print("OBS1 整屏未出現「HTTP 429 / retrying in Ns / attempt x/y」同時成立；以上整屏為原始文字", flush=True)
# ---- (2) Ctrl+C ----
pre = text(); pre_req = len(REQ)
t_ctrl = time.time(); os.write(fd, b"\x03")
t_interrupted = None; t_esc_gone = None
end = t_ctrl + 3.0
while time.time() < end:
    pump(0.02)
    now = time.time() - t_ctrl
    full = text()
    if t_interrupted is None and "Interrupted" in full: t_interrupted = now
    if t_esc_gone is None and "esc to interrupt" not in full: t_esc_gone = now
    if now >= 1.0 and t_interrupted is not None and t_esc_gone is not None: break
pump(max(0, 1.0 - (time.time() - t_ctrl)))
dump("(2) Ctrl+C 後 1 秒內整屏（t_ctrl=%s）" % ("+%.3fs" % (time.time() - t_ctrl)))
fmt = lambda v: ("+%.3fs" % v) if v is not None else "3 秒內未出現"
print("OBS2 t_ctrl=%.3f（相對 T0 %s）；「Interrupted」首次出現 %s；狀態列「esc to interrupt」消失 %s；Ctrl+C 前整屏已含輸入列（❯ 行）=%s；Ctrl+C 後 1 秒整屏仍含「retrying in」字樣=%s"
      % (t_ctrl - T0, ts(), fmt(t_interrupted), fmt(t_esc_gone),
         any(re.match(r"^\s*❯", l) for l in pre.split("\n")), "retrying in" in text()), flush=True)
pump(3.0)
print("RESULT2 alive_after_ctrlc=%s req_before=%d req_after=%d" % (alive(), pre_req, len(REQ)), flush=True)
try: os.kill(pid, 9)
except OSError: pass
S.shutdown()
PY
timeout 200 "$ROOT/venv/bin/python" -I "$ROOT/drv.py" "$ROOT" "$BIN" </dev/null; rc=$?
echo "產物：$ROOT（exit=$rc）"
exit $rc
