#!/usr/bin/env python3
"""workflow 現況 dashboard：本機 HTTP＋SSE 推送（使用者 2026-12-06：「用 local html」「用 sse 推資料」）。

GET /        → scripts/dashboard.html.tmpl（頁面以 EventSource 連 /events）
GET /mermaid.min.js → 流程圖用的 Mermaid（本機副本，不連外）
GET /req?id=<TaskID> → 需求明細 JSON（backlog 列＋REQ 檔原文）
GET /changelog?v=<版號> → 該版號的 changelog 段落 JSON（docs/changelog.md；vX.Y.Z 含其各 rc，all 為全部）
GET /events  → text/event-stream；連上先送目前資料，之後內容有變才送 `event: data`，每 15 秒送註解行保持連線
收集：scripts/dashboard-data.sh（唯讀：herdr 狀態、git、handoff、backlog、patrol.log）。
  patrol.log／handoff／git refs／deployed.json 有變動 → 立即收集；否則每 REFRESH 秒收集一次（herdr 狀態沒有檔案事件）。
預設聽 0.0.0.0（使用者 2026-12-06：「用 0.0.0.0」；內容只有流程狀態，不含憑證），--host 127.0.0.1 可限本機。只用標準函式庫。
用法：uv run --no-project python scripts/dashboard-server.py [--host 0.0.0.0] [--port 8765] [--refresh 10]
"""
import argparse, hashlib, json, os, queue, subprocess, tempfile, threading, time
from datetime import datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
MERMAID = os.path.expanduser("~/.local/share/oh-my-moda/mermaid.min.js")
NAMES = ["roles", "pipeline", "merges", "backlog", "events", "backlog_items", "dev_commits", "batch_tasks", "integrations", "versions", "workaudit"]
WATCH = [os.path.join(ROOT, p) for p in ("docs/coordination/patrol.log", "handoff", ".git/refs/heads", ".git/packed-refs")] \
    + [os.path.expanduser("~/.local/state/oh-my-moda/deployed.json")]

state = {"payload": None, "digest": None}
clients: set[queue.Queue] = set()
lock = threading.Lock()


def collect() -> dict:
    with tempfile.TemporaryDirectory(prefix="ommd-dash-") as d:
        subprocess.run(["bash", os.path.join(HERE, "dashboard-data.sh"), d], cwd=ROOT,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=120)
        out = {}
        for n in NAMES:
            try:
                with open(os.path.join(d, n + ".json"), encoding="utf-8") as f:
                    out[n] = json.load(f)
            except (OSError, ValueError):
                out[n] = []
    return out


def publish(data: dict) -> None:
    digest = hashlib.sha256(json.dumps(data, sort_keys=True, ensure_ascii=False).encode()).hexdigest()
    if digest == state["digest"]:
        return
    data["generated"] = datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    payload = json.dumps(data, ensure_ascii=False)
    with lock:
        state["payload"], state["digest"] = payload, digest
        for q in list(clients):
            q.put(payload)


def mtimes() -> tuple:
    r = []
    for p in WATCH:
        try:
            r.append(os.stat(p).st_mtime_ns)
        except OSError:
            r.append(0)
    return tuple(r)


def collector(refresh: int) -> None:
    last_m, last_t = None, 0.0
    while True:
        m = mtimes()
        if m != last_m or time.time() - last_t >= refresh:
            last_m, last_t = m, time.time()
            try:
                publish(collect())
            except Exception as e:  # 收集失敗不中斷伺服器，下一輪再試
                print(f"{datetime.now():%F %T} collect error: {e}", flush=True)
        time.sleep(1)


ID_RE = __import__("re").compile(r"^[A-Za-z]+-[0-9A-Za-z]+(?:-[0-9A-Za-z]+)?$")
BACKLOG = os.path.join(ROOT, "oh-my-moda/docs/requirements/backlog.md")
REQ_DIR = os.path.join(ROOT, "oh-my-moda/docs/requirements/sa")
CHANGELOG = os.path.join(ROOT, "docs/changelog.md")
VER_RE = __import__("re").compile(r"^v\d+\.\d+\.\d+(?:-rc\.\d+)?$")


def changelog(v: str) -> dict | None:
    """版號的 changelog（使用者 2026-12-08：「點了版號要可以看 changelog」）。只讀 docs/changelog.md（PM 維護的正本）。
    vX.Y.Z-rc.N → 該 rc 的段落；vX.Y.Z → 正式版與其各 rc；all → 全部段落。依檔案順序（新的在前）。"""
    if v != "all" and not VER_RE.match(v):
        return None
    secs, cur = [], None
    with open(CHANGELOG, encoding="utf-8") as f:
        for line in f:
            if line.startswith("## "):
                cur = {"title": line[3:].strip(), "md": ""}
                secs.append(cur)
            elif cur is not None:
                cur["md"] += line
    if v != "all":
        def hit(title: str) -> bool:
            head = title.split("（", 1)[0].strip().removeprefix("oh my jet ")   # 新標題 `oh my jet v…`（2026-12-20）
            return head == v or ("-rc." not in v and head.startswith(v + "-rc."))
        secs = [x for x in secs if hit(x["title"])]
    return {"version": v, "file": "docs/changelog.md", "sections": [{**x, "md": x["md"].strip()} for x in secs]}


def req_detail(tid: str) -> dict | None:
    """需求明細（使用者 2026-12-06：「html 要加上需求的原始說明」）：backlog 該列＋REQ 檔原文。只讀 backlog.md 與 docs/requirements/sa/REQ-*.md。"""
    import re
    if not ID_RE.match(tid):
        return None
    row = None
    with open(BACKLOG, encoding="utf-8") as f:
        for line in f:
            c = [x.strip() for x in line.strip().strip("|").split("|")]
            if c and c[0] == tid and len(c) >= 7:
                row = {"id": c[0], "source": c[1], "item": c[2], "status": c[3], "priority": c[4], "stream": c[5], "notes": " | ".join(c[6:])}
                break
    if row is None:
        return None
    req_md, req_file = "", ""
    # 對應 REQ：SA-NNN 先找同號 REQ-NNN（backlog 列內常引用其他 REQ，如 SA-209 列提到 REQ-161）；找不到再用列內第一個 REQ-NNN
    cands = [m.group(1) for m in [re.match(r"SA-(\d+)$", tid)] if m] + re.findall(r"REQ-(\d+)", row["item"] + " " + row["notes"])
    files = sorted(os.listdir(REQ_DIR))
    for n in cands:
        fn = next((f for f in files if f.startswith(f"REQ-{n.zfill(3)}-") and f.endswith(".md")), None)
        if fn:
            req_file = "oh-my-moda/docs/requirements/sa/" + fn
            with open(os.path.join(REQ_DIR, fn), encoding="utf-8") as f:
                req_md = f.read(200_000)
            break
    return {**row, "req_file": req_file, "req_md": req_md}


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        if self.path in ("/", "/index.html"):
            with open(os.path.join(HERE, "dashboard.html.tmpl"), "rb") as f:
                body = f.read()
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Cache-Control", "no-store")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        elif self.path == "/mermaid.min.js":   # 本機副本 ~/.local/share/oh-my-moda/mermaid.min.js（不連外）
            try:
                with open(MERMAID, "rb") as f:
                    body = f.read()
            except OSError:
                self.send_error(404, "缺 " + MERMAID)
                return
            self.send_response(200)
            self.send_header("Content-Type", "text/javascript; charset=utf-8")
            self.send_header("Cache-Control", "max-age=86400")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        elif self.path.startswith("/req?id="):
            from urllib.parse import unquote
            d = req_detail(unquote(self.path[len("/req?id="):]))
            body = json.dumps(d, ensure_ascii=False).encode() if d else b"null"
            self.send_response(200 if d else 404)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Cache-Control", "no-store")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        elif self.path.startswith("/changelog?v="):
            from urllib.parse import unquote
            try:
                d = changelog(unquote(self.path[len("/changelog?v="):]))
            except OSError:
                d = None
            body = json.dumps(d, ensure_ascii=False).encode() if d else b"null"
            self.send_response(200 if d else 404)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Cache-Control", "no-store")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        elif self.path == "/events":
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream; charset=utf-8")
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            q: queue.Queue = queue.Queue()
            with lock:
                clients.add(q)
                if state["payload"]:
                    q.put(state["payload"])
            try:
                self.wfile.write(b"retry: 3000\n\n")
                while True:
                    try:
                        msg = q.get(timeout=15)
                        self.wfile.write(b"event: data\ndata: " + msg.encode() + b"\n\n")
                    except queue.Empty:
                        self.wfile.write(b": ping\n\n")
                    self.wfile.flush()
            except (BrokenPipeError, ConnectionResetError, OSError):
                pass
            finally:
                with lock:
                    clients.discard(q)
        else:
            self.send_error(404)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--host", default="0.0.0.0")
    ap.add_argument("--port", type=int, default=8765)
    ap.add_argument("--refresh", type=int, default=10)
    a = ap.parse_args()
    threading.Thread(target=collector, args=(a.refresh,), daemon=True).start()
    srv = ThreadingHTTPServer((a.host, a.port), Handler)
    srv.daemon_threads = True
    print(f"dashboard http://{a.host}:{a.port}/", flush=True)
    srv.serve_forever()


if __name__ == "__main__":
    main()
