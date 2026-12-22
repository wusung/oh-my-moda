"""回合進行中輸入一行，觀察回合結束後的行為（SA-102 AC-102-04、SA-105 AC-105-03 共用）。

用法：python3 -I turn_queue_probe.py <執行檔> <要輸入的行> <回合結束後等待秒數>
自帶 127.0.0.1 stub 模型（每次回覆延遲 4 秒，回 TURN-DONE）；HOME 等環境沿用呼叫端。
輸出一行 JSON：during＝送出該行時回合是否仍在進行、sent_to_model＝該行是否被當成 prompt 送給模型、after＝第一個回合結束後的畫面。
"""
import fcntl
import http.server
import json
import os
import pty
import re
import select
import struct
import subprocess
import sys
import termios
import threading
import time

BIN, LINE, WAIT = sys.argv[1], sys.argv[2], float(sys.argv[3])
prompts = []
finished = []


def last_text(req):
    c = (req.get("messages") or [{}])[-1].get("content")
    return c if isinstance(c, str) else " ".join(b.get("text", "") for b in (c or []) if isinstance(b, dict))


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        body = json.dumps({"data": [{"id": "stub-model", "type": "model"}], "has_more": False}).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        prompts.append(last_text(json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")))
        time.sleep(4)
        self.send_response(200)
        self.send_header("content-type", "text/event-stream")
        self.end_headers()
        self.close_connection = True
        msg = {"id": "m", "type": "message", "role": "assistant", "model": "stub-model", "content": [],
               "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}
        for e in ({"type": "message_start", "message": msg},
                  {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}},
                  {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "TURN-DONE"}},
                  {"type": "content_block_stop", "index": 0},
                  {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}},
                  {"type": "message_stop"}):
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e["type"], json.dumps(e))).encode())
            self.wfile.flush()
        finished.append(time.time())


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
env = dict(os.environ, OMMD_BASE_URL="http://127.0.0.1:%d" % server.server_address[1],
           OMMD_AUTH_TOKEN="queue-probe-fake-key", OMMD_MODEL="stub-model", TERM="xterm-256color")
master, slave = pty.openpty()
fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 200, 0, 0))
proc = subprocess.Popen(["timeout", "80", BIN], stdin=slave, stdout=slave, stderr=slave, env=env, start_new_session=True)
os.close(slave)
fcntl.fcntl(master, fcntl.F_SETFL, os.O_NONBLOCK)
screen = ""


def pump(seconds, until=None):
    global screen
    end = time.time() + seconds
    while time.time() < end and proc.poll() is None and not (until and until()):
        if select.select([master], [], [], 0.1)[0]:
            try:
                data = os.read(master, 65536).decode("utf-8", "replace")
            except OSError:
                break
            screen += re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", data).replace("\r", "")


def send(text):
    os.write(master, text.encode())
    pump(0.3)
    os.write(master, b"\r")


pump(3)
send("first prompt")
pump(5, lambda: prompts)
pump(1)
during = bool(prompts) and not finished
send(LINE)
pump(15, lambda: "TURN-DONE" in screen)
pump(WAIT)
after = screen[screen.find("TURN-DONE"):] if "TURN-DONE" in screen else ""
if proc.poll() is None:
    send("/exit")
    pump(3)
if proc.poll() is None:
    proc.terminate()
sent = any(LINE in p for p in prompts)
print(json.dumps({"during": during, "sent_to_model": sent, "after": after[:1500]}, ensure_ascii=False))
