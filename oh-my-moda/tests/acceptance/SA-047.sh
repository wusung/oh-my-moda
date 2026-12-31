#!/usr/bin/env bash
# 驗收腳本 SA-047（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-047-remote-control.md）。
# 用法：bash <本檔> <沙盒路徑（git repo 之外）> <執行檔名，例 ommd>
# 範圍：第 1 部分（AC-047-01～05，PR #782）。AC-047-06～10 屬 SA-395，本腳本不驗。
# 只連 127.0.0.1 的 stub、假 HOME、假金鑰。自己啟動的伺服器在 finally／訊號處理以自己的 PID 關閉。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; SB=$(cd "$SB" && pwd) || exit 2; cd "$SB" || exit 2
export HOME="$SB/SA-047-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
exec python3 -I - "$SB" "$BIN" "$HERE" SA-047 <<'PY'
import json, os, re, signal, socket, subprocess, sys, time
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
import qa_lib as q
from qa_lib import check, info, one, put, Case

# v0.8.0～v0.11.x 為已知限制版本，不適用
m = re.search(r"(\d+)\.(\d+)\.\d+", q.VERSION)
if m and m[1] == "0" and 2 <= int(m[2]) <= 11 and "-main" not in q.VERSION:
    print("SKIP all v0.11.x 以前遠端互動為已知限制（usage.md）")
    q.finish()

END, ERR = "\x04", "\x04error"
SERVERS = []


class Stub(q.Handler):
    """遠端控制走 OpenAI 相容的 POST /chat/completions（stream=false）；本機 -p 走 /v1/messages（交給 qa_lib）。
    boom*＝模型回 400；slow*＝5 秒後才回覆；其餘回 echo()。"""

    def do_POST(self):
        if not self.path.endswith("/chat/completions"):
            return super().do_POST()
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        last = q.text_of((req.get("messages") or [{}])[-1].get("content"))
        tag = self.path.split("/")[1]
        q.REQS.setdefault(tag, []).append({"req": req, "last": last, "tools": req.get("tools") or [], "results": []})
        tok = (re.findall(r"ASK-(\w+)", last) or [""])[-1]
        code, body = 200, None
        if tok.startswith("boom"):
            code, body = 400, {"error": {"type": "invalid_request_error", "message": "STUB-MODEL-ERROR-" + tok}}
        else:
            if tok.startswith("slow"):
                time.sleep(5)
            body = {"id": "c", "object": "chat.completion", "model": "moda", "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2},
                    "choices": [{"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": echo({"last": last})["text"]}}]}
        b = json.dumps(body).encode()
        try:
            self.send_response(code)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(b)))
            self.end_headers()
            self.wfile.write(b)
        except (BrokenPipeError, ConnectionResetError):
            pass


q.SERVER.RequestHandlerClass = Stub


def echo(r):
    tok = re.findall(r"ASK-(\w+)", r["last"])
    tok = tok[-1] if tok else "none"
    if tok.startswith("mark"):
        return {"text": "BEFORE-%s\n\x04\nAFTER-%s" % (tok, tok)}
    return {"text": "REPLY-" + tok}


def free_port():
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    p = s.getsockname()[1]
    s.close()
    return p


class Server:
    def __init__(self, case, *args, name=None, cwd=None, trust=True):
        self.port = free_port()
        self.addr = "127.0.0.1:%d" % self.port
        self.key = "qa-fake-remote-" + os.urandom(6).hex()
        env = dict(case.env, OMMD_REMOTE_KEYS=self.key, OMMD_REMOTE_BIND=self.addr)
        self.log = "%s/server-%d.log" % (case.d, self.port)
        argv = [q.BIN, "--remote-control", *([name] if name else []), *(["--trust-workspace"] if trust else []), *args]
        self.p = subprocess.Popen(argv, cwd=cwd or case.proj, env=env, stdin=subprocess.DEVNULL, stdout=open(self.log, "w"), stderr=subprocess.STDOUT, start_new_session=True)
        SERVERS.append(self.p)

    def text(self):
        return open(self.log, errors="replace").read()

    def ready(self, t=10):
        end = time.time() + t
        while time.time() < end:
            if "listening on " + self.addr in self.text():
                return True
            if self.p.poll() is not None:
                return False
            time.sleep(0.05)
        return False

    def stop(self):
        stop(self.p)


def stop(p):
    if p.poll() is None:
        try:
            os.killpg(p.pid, signal.SIGKILL)   # 本腳本以 start_new_session 啟動的自有行程群組
        except ProcessLookupError:
            pass
        p.wait(timeout=10)


def cleanup():
    for p in SERVERS:
        stop(p)
    q._qa_kill_tmux()


def on_signal(num, frame):
    cleanup()
    os._exit(128 + num)


for s in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
    signal.signal(s, on_signal)


class Conn:
    def __init__(self, srv, key=None, t=15):
        self.s = socket.create_connection(("127.0.0.1", srv.port), timeout=t)
        self.f = self.s.makefile("r", encoding="utf-8", newline="\n")
        self.s.sendall(("AUTH %s\n" % (srv.key if key is None else key)).encode())
        self.greet = self.f.readline().rstrip("\n")

    def line(self):
        try:
            return self.f.readline()
        except (socket.timeout, OSError):
            return None

    def send(self, text):
        self.s.sendall((text + "\n").encode())

    def reply(self):
        """回傳 (內容行, 'ok'|'error'|'closed'|'timeout')。"""
        out = []
        while True:
            x = self.line()
            if x is None:
                return out, "timeout"
            if not x:
                return out, "closed"
            x = x.rstrip("\n")
            if x in (END, ERR):
                return out, "ok" if x == END else "error"
            out.append(x)

    def ask(self, text):
        self.send(text)
        return self.reply()

    def quiet(self, t=1.0):
        """回覆結束後沒有多餘資料。"""
        self.s.settimeout(t)
        try:
            d = self.s.recv(100)
        except socket.timeout:
            d = None
        self.s.settimeout(15)
        return d is None

    def close(self):
        self.f.close()
        self.s.close()


def client(c, srv, *a, key=True, t=30, addr=None):
    env = dict(c.env)
    if key:
        c.env["OMMD_REMOTE_KEY"] = srv.key if key is True else key
    else:
        c.env.pop("OMMD_REMOTE_KEY", None)
    c.run("--remote-control-client", addr or srv.addr, *a, t=t)
    c.env = env
    return c


def body(c):
    """client stdout 去掉連線提示列（usage.md 沒有規定 -p 是否印提示列）。"""
    return [x for x in c.out.splitlines() if not x.startswith("Connected to remote control session: ")]


def asked(c, tok):
    return len([r for r in c.reqs if "ASK-" + tok in r["last"]])


def main():
    c = Case("main", answer=echo)
    put(c.proj + "/README", "x\n")

    # AC-047-01 啟動並顯示連接資訊
    t0 = time.time()
    srv = Server(c)
    up = srv.ready()
    dt = time.time() - t0
    check("AC01", up, "--remote-control 啟動並顯示：%s" % one(srv.text()))
    info("NFR01", "啟動到顯示 listening 約 %.2f 秒（單次量測，REQ 未定門檻）" % dt)

    # AC-047-02 / PM(5) 名稱出現在 OK；正確與錯誤金鑰
    named = Server(c, name="my-session")
    named.ready()
    for label, s, want in (("未指定名稱", srv, "OK default"), ("my-session", named, "OK my-session")):
        k = Conn(s)
        check("AC02", k.greet == want, "%s：正確金鑰回覆 %r（預期 %r）；伺服器訊息 %s" % (label, k.greet, want, one(s.text(), 100)))
        k.close()

    # AC-047-04 錯誤金鑰被拒；對照＝只換金鑰
    before = len(c.reqs)
    k = Conn(named, key="wrong-key")
    k.send("ASK-intruder")
    rest = k.reply()
    k.close()
    time.sleep(1)
    check("AC04", k.greet == "UNAUTHORIZED" and rest[1] == "closed" and len(c.reqs) == before, "socket 錯誤金鑰：%r，之後送訊息 %r，模型請求增加 %d" % (k.greet, rest, len(c.reqs) - before))
    k = Conn(named)
    r = k.ask("ASK-owner")
    k.close()
    check("AC04", k.greet == "OK my-session" and r == (["REPLY-owner"], "ok") and asked(c, "owner") == 1, "對照（只換正確金鑰）：%r %r，模型請求 %d" % (k.greet, r, asked(c, "owner")))
    client(c, named, "-p", "ASK-badcli", key="wrong-key")
    check("AC04", c.rc != 0 and "authentication failed: server rejected the key" in c.err and asked(c, "badcli") == 0, "client 錯誤金鑰：rc=%s %s；模型請求 %d" % (c.rc, one(c.err), asked(c, "badcli")))
    client(c, named, "-p", "ASK-goodcli")
    check("AC04", c.rc == 0 and "REPLY-goodcli" in c.out and asked(c, "goodcli") == 1, "對照 client 正確金鑰：rc=%s out=%r" % (c.rc, c.out))
    client(c, named, "-p", "ASK-nokey", key=False)
    check("U170", c.rc != 0 and "authentication failed" in c.err and "OMMD_REMOTE_KEY" in c.err and asked(c, "nokey") == 0, "client 未設金鑰：rc=%s %s" % (c.rc, one(c.err)))

    # PM(1) 一般訊息
    client(c, srv, "-p", "ASK-hello")
    check("P1", c.rc == 0 and body(c) == ["REPLY-hello"] and asked(c, "hello") == 1, "client -p：rc=%s stdout=%r stderr=%r 模型請求 %d" % (c.rc, c.out, one(c.err), asked(c, "hello")))

    # PM(2) 連續兩次輸入（socket 同一連線、client 互動）
    k = Conn(srv)
    a = k.ask("ASK-one")
    qa = k.quiet()
    b = k.ask("ASK-two")
    qb = k.quiet()
    check("P2", a == (["REPLY-one"], "ok") and b == (["REPLY-two"], "ok") and qa and qb, "socket 同一連線兩次：%r、%r；各自結束後無多餘資料 %s %s" % (a, b, qa, qb))
    k.close()

    i = Case("tui", answer=echo)
    isrv = Server(i)
    isrv.ready()
    i.env["OMMD_REMOTE_KEY"] = isrv.key
    i.tui("--remote-control-client", isrv.addr)
    time.sleep(2)
    i.key("ASK-first")
    r1 = i.wait(r"REPLY-first", 15)
    s1 = i.screen()
    i.key("ASK-second")
    r2 = i.wait(r"REPLY-second", 15)
    check("P2", r1 and r2 and "REPLY-second" not in s1, "client 互動：第 1 次輸入後顯示 REPLY-first=%s，第 2 次後 REPLY-second=%s；畫面 %s" % (r1, r2, one(i.screen())))

    # PM(3) 模型回錯
    k = Conn(srv)
    e = k.ask("ASK-boom1")
    nxt = k.ask("ASK-after1")
    k.close()
    check("P3", e[1] == "error" and "STUB-MODEL-ERROR-boom1" in "\n".join(e[0]), "socket 模型 400：%r" % (e,))
    check("P3", nxt == (["REPLY-after1"], "ok"), "同一連線錯誤後下一則正常：%r" % (nxt,))
    client(c, srv, "-p", "ASK-boom2")
    check("P3", c.rc == 1 and "STUB-MODEL-ERROR-boom2" in c.out + c.err, "client -p 模型 400：rc=%s stdout=%r stderr=%r" % (c.rc, c.out, one(c.err)))
    i.key("ASK-boom3")
    e3 = i.wait(r"STUB-MODEL-ERROR-boom3", 15)
    i.key("ASK-after3")
    a3 = i.wait(r"REPLY-after3", 15)
    check("P3", e3 and a3, "client 互動：顯示錯誤=%s，下一則仍有回覆=%s；畫面尾段 %s" % (e3, a3, one(i.screen()[-700:])))

    # /help 多行回覆與下一則不串位
    n0 = len(c.reqs)
    k = Conn(srv)
    h = k.ask("/help")
    hq = k.quiet()
    after = k.ask("ASK-posthelp")
    k.close()
    check("HELP", h[1] == "ok" and len(h[0]) > 3 and "/help" in "\n".join(h[0]) and hq and after == (["REPLY-posthelp"], "ok"), "socket /help：%d 行、%s；下一則 %r" % (len(h[0]), h[1], after))
    check("HELP", len(c.reqs) - n0 == 1, "/help 不送模型（/help＋一則訊息只增加 %d 次請求）" % (len(c.reqs) - n0))
    client(c, srv, "-p", "/help")
    check("HELP", c.rc == 0 and "Available slash commands" in c.out and c.out.count("\n") > 3, "client -p /help：rc=%s %d 行" % (c.rc, c.out.count("\n")))
    j = Case("tui2", answer=echo)
    jsrv = Server(j)
    jsrv.ready()
    j.env["OMMD_REMOTE_KEY"] = jsrv.key
    j.tui("--remote-control-client", jsrv.addr)
    time.sleep(2)
    j.key("/help")
    got = j.wait(r"skill-doctor|Available slash commands", 15)
    time.sleep(1)
    hs = j.screen()
    j.key("ASK-next")
    nx = j.wait(r"REPLY-next", 15)
    tail = j.screen().split("ASK-next", 1)[-1]
    check("HELP", got and len(hs.strip().splitlines()) > 5 and nx and "  /exit" not in tail, "client 互動 /help 一次顯示完（%d 行），下一則回覆正確、其後無殘留 help：%s" % (len(hs.strip().splitlines()), one(tail)))

    # 允許清單（usage.md：/help /mcp /debug /skill-doctor /clear /new /reset /exit /quit；其餘拒絕）
    k = Conn(srv)
    acc = {x: k.ask(x)[1] for x in ("/help", "/mcp", "/debug", "/skill-doctor", "/clear", "/new", "/reset")}
    check("CMD", set(acc.values()) == {"ok"}, "清單內：%s" % acc)
    m0 = len(c.reqs)
    mark = c.proj + "/remote-run-marker"
    ref = {x: k.ask(x) for x in ("/run touch " + mark, "/skill x", "/config", "/context")}
    time.sleep(1)
    check("CMD", all(v[1] == "error" and "not available over remote control" in "\n".join(v[0]) for v in ref.values()) and len(c.reqs) == m0, "清單外：%s" % {x.split()[0]: (v[1], one(" ".join(v[0]), 80)) for x, v in ref.items()})
    check("CMD", not os.path.exists(mark), "遠端 /run touch 後標記檔存在=%s" % os.path.exists(mark))
    k.close()
    for x in ("/exit", "/quit"):
        k = Conn(srv)
        v = k.ask(x)
        check("CMD", v[1] == "ok" or v[1] == "closed", "%s：%r" % (x, v))
        k.close()
    lc = Case("local", answer=echo)
    lmark = lc.proj + "/local-run-marker"
    lc.tui("--trust-workspace")
    lc.wait(q.PROMPT, 20)
    time.sleep(0.5)
    lc.key("/run touch " + lmark)
    end = time.time() + 15
    while time.time() < end and not os.path.exists(lmark):
        time.sleep(0.2)
    check("CMD", os.path.exists(lmark), "對照：本機互動 /run touch 建立檔案=%s" % os.path.exists(lmark))
    client(c, srv, "-p", "/run touch " + mark)
    check("U173", c.rc == 1 and "not available" in c.out + c.err and not os.path.exists(mark), "client -p 錯誤回覆 rc=%s %s" % (c.rc, one(c.out + c.err)))

    # PM(4) 回覆途中斷線後重新連線
    k = Conn(srv)
    k.send("ASK-slow1")
    end = time.time() + 10
    while time.time() < end and not asked(c, "slow1"):
        time.sleep(0.05)
    k.s.settimeout(1)
    part = k.line()
    k.s.shutdown(socket.SHUT_RDWR)
    k.close()
    k2 = Conn(srv)
    t0 = time.time()
    r = k2.ask("ASK-again")
    k2.close()
    check("P4", part is None and asked(c, "slow1") == 1 and k2.greet == "OK default" and r == (["REPLY-again"], "ok") and srv.p.poll() is None, "socket：模型已收到請求、回覆未到（讀到 %r）即斷線；立即重連 %r %r（%.1f 秒），伺服器仍在=%s" % (part, k2.greet, r, time.time() - t0, srv.p.poll() is None))
    time.sleep(7)
    r = client(c, srv, "-p", "ASK-again2")
    check("P4", r.rc == 0 and "REPLY-again2" in r.out and srv.p.poll() is None, "原回覆時限過後 client 再連線：rc=%s %r；伺服器訊息尾段 %s" % (r.rc, r.out, one(srv.text()[-300:])))
    # 用戶端行程在回覆途中被終止
    env = dict(c.env, OMMD_REMOTE_KEY=srv.key)
    cp = subprocess.Popen([q.BIN, "--remote-control-client", srv.addr, "-p", "ASK-slow2"], cwd=c.proj, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    SERVERS.append(cp)
    end = time.time() + 10
    while time.time() < end and not asked(c, "slow2"):
        time.sleep(0.1)
    time.sleep(0.5)
    stop(cp)
    r = client(c, srv, "-p", "ASK-again3")
    check("P4", asked(c, "slow2") == 1 and r.rc == 0 and "REPLY-again3" in r.out, "client 行程被終止後，新 client：rc=%s %r" % (r.rc, r.out))
    # 伺服器在回覆完成前終止 → client -p rc=1；對照＝不終止
    for tok, kill in (("slow3", True), ("slow4", False)):
        d = Case(tok, answer=echo)
        ds = Server(d)
        ds.ready()
        env = dict(d.env, OMMD_REMOTE_KEY=ds.key)
        cp = subprocess.Popen([q.BIN, "--remote-control-client", ds.addr, "-p", "ASK-" + tok], cwd=d.proj, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
        SERVERS.append(cp)
        end = time.time() + 10
        while time.time() < end and not asked(d, tok):
            time.sleep(0.1)
        time.sleep(0.5)
        if kill:
            ds.stop()
        out, err = cp.communicate(timeout=30)
        want = 1 if kill else 0
        check("U173", cp.returncode == want, "伺服器%s：client -p rc=%s stdout=%r stderr=%r" % ("中途終止" if kill else "未終止（對照）", cp.returncode, out.decode(), one(err.decode())))

    # usage：多行 prompt 每行一則回覆；結束標示跳脫；ADDR
    client(c, srv, "-p", "ASK-line1\nASK-line2")
    check("U171", c.rc == 0 and body(c) == ["REPLY-line1", "REPLY-line2"], "多行 prompt：rc=%s %r" % (c.rc, c.out))
    k = Conn(srv)
    v = k.ask("ASK-mark1")
    k.close()
    check("U181", v == (["BEFORE-mark1", "\x04\x04", "AFTER-mark1"], "ok"), "內容行以 0x04 開頭時加倍：%r" % (v,))
    client(c, srv, "-p", "ASK-mark2")
    check("U181", c.rc == 0 and body(c) == ["BEFORE-mark2", "\x04", "AFTER-mark2"], "client 還原：%r" % c.out)
    dead = "127.0.0.1:%d" % free_port()
    client(c, srv, "-p", "x", addr=dead)
    check("U170", c.rc != 0 and "Failed to connect to " + dead in c.err, "連不上：rc=%s %s" % (c.rc, one(c.err)))
    for bad in ("127.0.0.1:99999", ":15001"):
        client(c, srv, "-p", "x", addr=bad)
        check("U169", c.rc == 2, "ADDR %r：rc=%s %s" % (bad, c.rc, one(c.err)))

    # AC-047-05 預設無工具；對照＝同一 stub 的本機 -p
    remote = [r for r in c.reqs if r["last"].find("ASK-hello") >= 0]
    loc = Case("tools", answer=echo).run("-p", "ASK-localtools", "--trust-workspace")
    check("AC05", remote and all(not r["tools"] for r in c.reqs) and loc.reqs and loc.reqs[0]["tools"], "遠端 %d 次請求工具數皆 0=%s；本機 -p 工具數 %d" % (len(c.reqs), all(not r["tools"] for r in c.reqs), len(loc.reqs[0]["tools"]) if loc.reqs else -1))

    # 資料夾信任（usage.md：--remote-control 啟動前詢問；無終端機時報錯、結束碼 1）
    for tag, repo in (("trust-plain", False), ("trust-repo", True)):
        t = Case(tag, answer=echo)
        work = t.proj
        if repo:
            subprocess.run(["git", "init", "-q", t.proj], check=True)
            work = t.proj + "/sub"
            os.makedirs(work)
        inrepo = subprocess.run(["git", "-C", work, "rev-parse", "--show-toplevel"], capture_output=True, text=True).stdout.strip()
        u = Server(t, cwd=work, trust=False)
        ok = u.ready(8)
        rc = u.p.poll()
        check("TRUST", not ok and rc == 1, "%s（git 根=%r）未信任、無終端機：listening=%s rc=%s %s" % (tag, inrepo, ok, rc, one(u.text())))
        if not repo:
            u2 = Server(t, cwd=work)
            check("TRUST", u2.ready(), "%s 對照（只加 --trust-workspace）：啟動" % tag)
            u2.stop()
            continue
        port = free_port()
        t.env.update(OMMD_REMOTE_KEYS="k", OMMD_REMOTE_BIND="127.0.0.1:%d" % port)
        t.tui("--remote-control")
        asked_trust = t.wait(r"Yes, I trust this folder", 20)
        t.tm("send-keys", "-t", t.tag, "Down")
        time.sleep(0.3)
        t.tm("send-keys", "-t", t.tag, "Enter")
        up2 = t.wait(r"listening on", 15)
        t.tm("kill-session", "-t", t.tag)
        check("TRUST", asked_trust and up2, "repo 根目錄在終端機詢問=%s，選 Yes 後啟動=%s" % (asked_trust, up2))
        time.sleep(0.5)
        u3 = Server(t, cwd=work, trust=False)
        check("TRUST", u3.ready(), "對照：信任根目錄後，子目錄無終端機、不帶旗標可啟動：%s" % one(u3.text()))
        u3.stop()


try:
    main()
except BaseException as ex:
    import traceback
    traceback.print_exc()
    check("HARNESS", False, "腳本例外：%r" % ex)
finally:
    cleanup()
    print("  自啟行程殘留：%d" % len([p for p in SERVERS if p.poll() is None]))
q.finish()
PY
