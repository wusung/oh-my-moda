#!/usr/bin/env python3
"""sa210_screen.py：以 tmux 擷取 ommd 的「畫面內容」，核對固定底部區（AC-207-11、AC-207-14）。

供 `tests/acceptance/SA-210.sh` 呼叫。模型是 127.0.0.1 stub：第一則回覆是 60 列文字加一個
工具呼叫，第二則扣住不回，藉此擷取「工作中」的畫面。HOME 與工作目錄都在沙盒內。

用法：python3 -I sa210_screen.py <沙盒> <執行檔>
輸出：各次擷取的最後 6 列原文，以及 `RESULT <11|14> <PASS|FAIL> <說明>`。
缺 tmux 時輸出 `RESULT <n> SKIP <原因>`。
"""
import http.server
import json
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
import time

COLS, ROWS = 120, 40
MODE = "(shift+tab to cycle) esc to interrupt"
release = threading.Event()
posts = []


class Stub(http.server.BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def reply(self, code, body):
        data = json.dumps(body).encode()
        self.send_response(code)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        self.reply(404, {})

    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length", 0)))
        posts.append(1)
        if len(posts) == 1:
            content = [
                {"type": "text", "text": "\n".join(f"LONG-{i}" for i in range(1, 61))},
                {"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": "echo TOOL_$((40+2))"}},
            ]
        else:
            release.wait(30)
            content = [{"type": "text", "text": "FINAL_ANSWER"}]
        self.reply(200, {
            "id": "msg", "type": "message", "role": "assistant", "model": "moda", "content": content,
            "stop_reason": "tool_use" if len(posts) == 1 else "end_turn",
            "usage": {"input_tokens": 10, "output_tokens": 2100},
        })


class Screen:
    def __init__(self, tmux, sandbox, binary, port):
        self.base = [tmux, "-L", f"sa210-acc-{os.getpid()}"]
        home = tempfile.mkdtemp(prefix="sa210-home-", dir=sandbox)
        conf = os.path.join(home, "tmux.conf")
        with open(conf, "w", encoding="utf-8") as f:
            f.write("set -g status off\n")
        env = {
            "PATH": os.environ.get("PATH", ""), "HOME": home, "TERM": "screen", "LC_ALL": "C.UTF-8",
            "OMMD_SESSIONS_DIR": os.path.join(home, "sessions"), "OMMD_AUTH_TOKEN": "test-fake-token",
            "OMMD_BASE_URL": f"http://127.0.0.1:{port}", "OMMD_MODEL": "moda",
        }
        cmd = ["timeout", "--foreground", "60", "env", "-i", *(f"{k}={v}" for k, v in env.items()),
               binary, "--interactive", "--permission-mode", "acceptEdits", "--allowed-tools", "Bash"]
        self.run("-u", "-f", conf, "new-session", "-d", "-x", str(COLS), "-y", str(ROWS), "-c", home, shlex.join(cmd))

    def run(self, *args):
        done = subprocess.run([*self.base, *args], capture_output=True, text=True, timeout=10)
        return done.stdout

    def rows(self):
        return [r.rstrip() for r in self.run("capture-pane", "-p").split("\n")[:ROWS]]

    def wait(self, check, timeout=15):
        """等到 check(rows) 為空字串；逾時回傳最後一次的畫面與錯誤。"""
        end = time.time() + timeout
        while True:
            rows = self.rows()
            error = check(rows)
            if not error or time.time() > end:
                return rows, error
            time.sleep(0.1)


def bar_error(rows, text="", busy=False):
    """逐列核對最後 6 列；符合時回傳空字串。"""
    if len(rows) != ROWS:
        return f"畫面 {len(rows)} 列，應為 {ROWS} 列"
    progress, top, line, bottom, status, mode = rows[-6:]
    divider = "─" * COLS
    checks = [
        (not busy or progress.startswith("✻ Thinking…"), f"進度列：{progress!r}"),
        (top == divider and bottom == divider, "分隔線不是全寬 ─"),
        (line == f"❯ {text}".rstrip(), f"輸入列：{line!r}"),
        (bool(status), "狀態列空白"),
        (MODE in mode, f"模式列：{mode!r}"),
        (not any(MODE in r or divider in r for r in rows[:-6]), "底部區殘留在對話區"),
    ]
    return next((message for ok, message in checks if not ok), "")


def show(title, rows):
    print(f"--- {title}：最後 6 列 ---")
    print("\n".join(rows[-6:]))


def verify(screen):
    idle, idle_error = screen.wait(bar_error)
    show("閒置", idle)
    screen.run("send-keys", "go", "Enter")

    def working(rows):
        if not any("TOOL_42" in r for r in rows) or len(posts) < 2:
            return "工具尚未執行或尚未等待模型"
        return bar_error(rows, busy=True)

    busy, busy_error = screen.wait(working)
    show("工作中", busy)
    error = (f"閒置：{idle_error}" if idle_error else "") or (f"工作中：{busy_error}" if busy_error else "")
    print(f"RESULT 14 {'FAIL ' + error if error else 'PASS 閒置與工作中最後 6 列結構正確'}")

    screen.run("send-keys", "-l", "abc")
    typed, typed_error = screen.wait(lambda rows: bar_error(rows, "abc", busy=True))
    show("工作中輸入 abc", typed)
    release.set()

    def finished(rows):
        if not any("FINAL_ANSWER" in r for r in rows) or "Thinking" in rows[-6]:
            return "回合未結束"
        return bar_error(rows, "abc")

    _, end_error = screen.wait(finished)
    error = (f"工作中：{typed_error}" if typed_error else "") or (f"結束後：{end_error}" if end_error else "")
    print(f"RESULT 11 {'FAIL ' + error if error else 'PASS 工作中可輸入，結束後文字仍在'}")


def main():
    sandbox, binary = sys.argv[1:3]
    tmux, path = shutil.which("tmux"), shutil.which(binary)
    if not tmux:
        print("RESULT 14 SKIP 沒有 tmux，無法擷取畫面\nRESULT 11 SKIP 沒有 tmux，無法擷取畫面")
        return
    if not path:
        print(f"RESULT 14 FAIL 找不到執行檔 {binary}\nRESULT 11 FAIL 找不到執行檔 {binary}")
        return
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Stub)
    server.daemon_threads = True
    threading.Thread(target=server.serve_forever, daemon=True).start()
    screen = Screen(tmux, os.path.abspath(sandbox), os.path.abspath(path), server.server_port)
    try:
        verify(screen)
    finally:
        release.set()
        screen.run("kill-server")


if __name__ == "__main__":
    main()
