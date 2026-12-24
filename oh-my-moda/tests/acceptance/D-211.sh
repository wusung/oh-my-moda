#!/usr/bin/env bash
# 驗收腳本 D-211（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md FR-207-14 縮放後必須重繪；條件依 backlog D-211 Notes）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 方法：隔離 HOME、本機 stub 端點（假金鑰）、python pty 互動；每條件起一個獨立 ommd 行程。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-211-home"; mkdir -p "$HOME"
python3 -I - "$SB" "$BIN" <<'PY'
import fcntl, os, pty, re, select, shutil, signal, struct, subprocess, sys, termios, threading, time, json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

SB, BIN = sys.argv[1], sys.argv[2]
HOME = os.environ["HOME"]
BODIES = []  # stub 收到的每個請求 body（驗草稿是否隨送出內容送到模型）


class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        self.send_response(404); self.end_headers()
    do_HEAD = do_GET

    def do_POST(self):
        BODIES.append(self.rfile.read(int(self.headers.get("content-length", 0))))
        self.send_response(200)
        self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = (("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": "moda",
                                             "content": [], "stop_reason": None,
                                             "usage": {"input_tokens": 1, "output_tokens": 1}}}),
              ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}),
              ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": "ANSOK"}}),
              ("content_block_stop", {"index": 0}),
              ("message_delta", {"delta": {"stop_reason": "end_turn"}, "usage": {"output_tokens": 1}}),
              ("message_stop", {}))
        for t, o in ev:
            self.wfile.write(f"event: {t}\ndata: {json.dumps(dict(type=t, **o))}\n\n".encode())


srv = ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
BINPATH = shutil.which(BIN)
BAR_LINE = "────".encode()
PROMPT = "❯".encode()


def bar(b):
    # 底部區：DECSTBM 捲動區 + 分隔線 + 提示符
    return re.search(rb"\x1b\[\d*;\d+r", b) is not None and BAR_LINE in b and PROMPT in b


class S:
    def __init__(self, m, p):
        self.m, self.p, self.buf = m, p, bytearray()

    def pump(self, secs, pred=None, mark=0):
        """讀取輸出；pred 滿足時回傳經過秒數，逾時回傳 None。"""
        t0 = time.monotonic()
        while True:
            if pred is not None and pred(bytes(self.buf[mark:])):
                return time.monotonic() - t0
            left = secs - (time.monotonic() - t0)
            if left <= 0:
                return None
            r, _, _ = select.select([self.m], [], [], min(0.02, left))
            if r:
                try:
                    d = os.read(self.m, 65536)
                except OSError:
                    return None
                if not d:
                    return None
                self.buf += d

    def close(self):
        try:
            self.p.kill(); self.p.wait(timeout=5)
        except Exception:
            pass
        try:
            os.close(self.m)
        except OSError:
            pass


def spawn(name, rows, cols):
    d = os.path.join(HOME, "case-" + name)
    for x in ("home", "proj", "tmp"):
        os.makedirs(os.path.join(d, x), exist_ok=True)
    env = dict(PATH=os.environ["PATH"], HOME=os.path.join(d, "home"), TERM="xterm-256color", LANG="C.UTF-8",
               OMMD_API_KEY="fake", OMMD_BASE_URL=f"http://127.0.0.1:{srv.server_port}", OMMD_MODEL="moda",
               OMMD_TRUST_WORKSPACE="1", OMMD_TMPDIR=os.path.join(d, "tmp"))
    m, s = pty.openpty()
    fcntl.ioctl(m, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
    p = subprocess.Popen([BINPATH], cwd=os.path.join(d, "proj"), env=env, stdin=s, stdout=s, stderr=s,
                         start_new_session=True, preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0))
    os.close(s)
    return S(m, p)


def turn(s):
    mark = len(s.buf)
    os.write(s.m, b"hi\r")
    return s.pump(10, lambda b: b"ANSOK" in b, mark) is not None


def resize(s, rows, cols):
    mark = len(s.buf)
    fcntl.ioctl(s.m, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
    os.killpg(s.p.pid, signal.SIGWINCH)
    return mark


def run_case(name, start, turns, steps, draft=False, width_check=False):
    """start=(rows,cols)；turns=回合數；steps=依序縮放的 (rows,cols)，最後一步為判定對象。"""
    s = spawn(name, *start)
    try:
        s.pump(3)
        base = bar(bytes(s.buf))
        done = sum(turn(s) for _ in range(turns))
        s.pump(1.5)  # 閒置
        for rc in steps[:-1]:
            resize(s, *rc)
            s.pump(1.5)
        if draft:
            os.write(s.m, b"draftXYZ")
            s.pump(0.5)
        final = steps[-1]
        mark = resize(s, *final)
        lat = s.pump(4, bar, mark)
        post = bytes(s.buf[mark:]).decode("utf-8", errors="ignore")
        runs = [len(r) for r in re.findall("─+", post)]
        detail = (f"啟動有底部區={base} 回合={done}/{turns} 最後縮放至{final[0]}x{final[1]} "
                  f"恢復延遲={'逾時' if lat is None else f'{lat:.2f}s'}")
        ok = lat is not None and lat <= 1.0
        if width_check:
            wok = final[1] in runs and max(runs or [0]) <= final[1]
            detail += f" 分隔線最長={max(runs or [0])}欄 等於終端寬度={wok}"
            ok = ok and wok
        if draft:
            mark2 = len(s.buf)
            os.write(s.m, b"\r")
            s.pump(10, lambda b: b"ANSOK" in b, mark2)
            sent = any(b"draftXYZ" in x for x in BODIES)
            detail += f" 草稿隨送出內容到達模型={sent}"
            ok = ok and sent
        return ok, detail
    finally:
        s.close()


results = []


def report(num, desc, res):
    ok, detail = res
    results.append(ok)
    print(f"{'PASS' if ok else 'FAIL'} {num} {desc} ｜ {detail}", flush=True)


if BINPATH is None:
    for n, d in [(1, "1 回合後閒置放大"), (2, "3 回合後閒置放大"), (3, "4 回合後閒置放大"),
                 (4, "先縮小到放不下再放大"), (5, "已輸入草稿不遺失"), (6, "縮放後重繪（FR-207-14）")]:
        print(f"FAIL {n} {d} ｜ 找不到執行檔 {BIN}")
    sys.exit(1)

report(1, "1 回合後閒置放大，1 秒內恢復底部區（D-211 Notes 條件 1）",
       run_case("t1", (6, 100), 1, [(30, 100)]))
report(2, "3 回合後閒置放大，1 秒內恢復底部區（D-211 Notes 條件 3）",
       run_case("t3", (6, 100), 3, [(30, 100)]))
report(3, "4 回合後閒置放大，1 秒內恢復底部區（D-211 Notes 條件 4）",
       run_case("t4", (6, 100), 4, [(30, 100)]))
report(4, "先縮小到放不下（6 列）再閒置放大，1 秒內恢復（3 回合後）",
       run_case("shrink", (30, 100), 3, [(6, 100), (30, 100)]))
report(5, "已輸入草稿（未送出）放大後，底部區 1 秒內恢復且草稿不遺失（3 回合後）",
       run_case("draft", (6, 100), 3, [(30, 100)], draft=True))
report(6, "FR-207-14 縮放後必須重繪：30x100 → 24x80，1 秒內重繪，分隔線寬度等於 80 欄",
       run_case("fr14", (30, 100), 2, [(24, 80)], width_check=True))

sys.exit(0 if all(results) else 1)
PY
exit $?
