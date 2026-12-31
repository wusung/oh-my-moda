#!/usr/bin/env bash
# 驗收腳本 D-232（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-315-interactive-style.md，AC-315-18、FR-315-06「D-232 實測結果」、FR-315-07 中斷列）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 90 秒。
# 127.0.0.1 stub（不呼叫真模型）；ommd 與 Claude Code（CC，若有）各用獨立 HOME 的 tmux 窗格，100 欄與 40 欄各擷取一次。
# 逐項判定只取條文；CC 並排為「以 CC 逐列比對為準」的比對列（C-*）。找不到 claude 時 C-* 列 SKIP。
# 本腳本不刪任何檔案：ommd 的暫存目錄與假 HOME 都在 <沙盒>/acc-d232-*/ 之下，隨沙盒清理。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
ROOT=$(mktemp -d "$(pwd)/acc-d232-XXXXXX") || exit 2
export HOME="$ROOT/home0" OMMD_TMPDIR="$ROOT/tmp0"; mkdir -p "$HOME" "$OMMD_TMPDIR"
echo "受測：$(command -v "$BIN")；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -1)"
CC="$(getent passwd "$(id -u)" | cut -d: -f6)/.local/share/claude/versions/2.1.357"; [ -x "$CC" ] || CC=$(command -v claude 2>/dev/null || true); [ -n "$CC" ] && echo "參照：$(timeout 30 "$CC" --version </dev/null 2>&1 | head -1)"
SHELL=/bin/bash exec timeout 280 python3 -I - "$ROOT" "$(command -v "$BIN")" "${CC:-}" <<'PY'
import http.server, json, os, re, subprocess, sys, threading, time

ROOT, BIN, CC = sys.argv[1:4]
SOCK = "d232-%d" % os.getpid()
FAIL = [0]
LONG = " ".join(["這是", "一段", "慢慢輸出", "的文字", "用來確認", "換列位置"] * 6)
NOSP = "無空白長段中文逐字換列" * 8
MD = "\n".join([
    "起點XS", "", "  兩格開頭段落XA", "", "  ## 兩格開頭標題XB", "", "甲\t乙XC", "", "ab\tcdXC2", "",
    "[example.com](https://example.com) XD", "", "[Example.com](https://example.com) XE", "",
    "[x.org](http://x.org) XD2", "", "[a@b.co](mailto:a@b.co) XD3", "", "![img.com](https://img.com) XD4", "", "[ftp.org](ftp://ftp.org) XD5", "",
    "- 項目一XF", "  > 引用XF", "- 項目二XF", "", "分隔甲", "", "- 項目三XF", "  > 引用二XF", "", "- 項目四XF", "", "分隔乙", "",
    "0. 零XG", "   1. 零子XG", "1. 零次XG", "", "分隔丙", "", "1. 外XH", "   0. 內零XH", "   1. 內一XH", "   2. 內二XH", "2. 外二XH", "", "分隔丁", "", "1. 普XQ", "   1. 子XQ", "", "分隔戊", "",
    "&#+160; XI", "", "| 表XJ |", "|---|", "| \u3000全形開頭 |", "| 中\u3000間 |", "| c\tdXJ |", "",
    "> -\t引用內清單XK", "", "分隔己", "", "- -\t巢狀清單XK2", "", "分隔壬", "", "> -\t父項XT", ">   - 子項XT", "", "分隔庚", "", "<div>", "\thtmlXN", "</div>", "", "```", "ab\tcodeXN", "```", "",
    LONG, "", NOSP, "", "終點XZ"]) + "\n"


class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass

    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)

    def do_GET(self):
        self._json(200, {"data": [{"id": "d232-model", "type": "model", "display_name": "d232-model", "created_at": "2026-01-01T00:00:00Z"}], "has_more": False, "first_id": "d232-model", "last_id": "d232-model"})

    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        if "/v1/messages" not in self.path or "count_tokens" in self.path:
            return self._json(404, {"type": "error", "error": {"type": "not_found_error", "message": "nf"}})
        c = (req.get("messages") or [{}])[-1].get("content")
        texts = [c] if isinstance(c, str) else [b.get("text", "") for b in c or [] if b.get("type") == "text"]
        last = texts[-1] if texts else ""
        main = bool(req.get("tools"))
        stall = main and "STALLME" in last
        text = "部分回覆XP" if stall else ("第二回覆XR" if "SECOND" in last else (MD if main else "ok"))
        try:
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            ev = [("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": req.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                  ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}),
                  ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": text + ("\n\n" if stall else "")}})]
            end = [("content_block_stop", {"index": 0}), ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]
            for e, d in ev + ([] if stall else end):
                self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
            if stall:
                time.sleep(60)
            self.close_connection = True
        except (BrokenPipeError, ConnectionResetError):
            pass


srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); srv.daemon_threads = True
threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]


def tmux(*a):
    return subprocess.run(["tmux", "-u", "-L", SOCK, "-f", "/dev/null", *a], capture_output=True, text=True).stdout


def cap(n):
    return tmux("capture-pane", "-t", n, "-p", "-S", "-")


def wait(n, pred, t=40):
    end = time.time() + t
    while time.time() < end:
        s = cap(n)
        if pred(s):
            return s
        time.sleep(0.4)
    return cap(n)


def send(n, text):
    tmux("send-keys", "-t", n, "-l", text); time.sleep(0.5); tmux("send-keys", "-t", n, "Enter")


def start(n, width, argv, env, cwd):
    cmd = "cd %s && exec env -i %s %s" % (cwd, " ".join("%s=%s" % kv for kv in env.items()), " ".join(argv))
    tmux("new-session", "-d", "-s", n, "-x", str(width), "-y", "200", cmd)


def om(n, width):
    d = "%s/%s" % (ROOT, n); home, proj = d + "/home", d + "/proj"
    os.makedirs(home + "/.ommd"); os.makedirs(proj); os.makedirs(d + "/tmp")
    open(home + "/.ommd/settings.json", "w").write(json.dumps({"permissions": {"defaultMode": "bypassPermissions"}}))
    start(n, width, [BIN], {"PATH": "/usr/bin:/bin", "HOME": home, "TERM": "xterm-256color", "LANG": "C.UTF-8", "SHELL": "/bin/bash", "OMMD_API_KEY": "sk-d232-fake",
                            "OMMD_BASE_URL": BASE + "/" + n, "OMMD_MODEL": "d232-model", "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": d + "/tmp"}, proj)
    wait(n, lambda s: "bypass permissions" in s); time.sleep(2)


def cc(n, width):
    d = "%s/%s" % (ROOT, n); home, proj = d + "/home", d + "/proj"
    os.makedirs(proj); os.makedirs(home)
    key = "sk-d232-fake-" + "x" * 20
    json.dump({"hasCompletedOnboarding": True, "numStartups": 5, "theme": "dark", "customApiKeyResponses": {"approved": [key[-20:]], "rejected": []},
               "projects": {proj: {"hasTrustDialogAccepted": True, "allowedTools": [], "hasCompletedProjectOnboarding": True}}}, open(home + "/.claude.json", "w"))
    start(n, width, [CC, "--model", "d232-model"], {"PATH": "/usr/bin:/bin:" + os.path.dirname(CC), "HOME": home, "CLAUDE_CONFIG_DIR": home, "TERM": "xterm-256color",
          "LANG": "C.UTF-8", "SHELL": "/bin/bash", "ANTHROPIC_BASE_URL": BASE + "/" + n, "ANTHROPIC_API_KEY": key, "DISABLE_TELEMETRY": "1",
          "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1"}, proj)
    wait(n, lambda s: "for shortcuts" in s or "mode on" in s or "bypass permissions" in s); time.sleep(8)


def ask(n, text, marker):
    send(n, text)
    for _ in range(4):   # CC 偶發吃掉按鍵
        s = wait(n, lambda s: marker in s, 15)
        if marker in s:
            return s
        line = next((l for l in s.split("\n") if l.startswith("❯")), "❯")
        if line.strip() == "❯":
            tmux("send-keys", "-t", n, text, "Enter")
        else:
            tmux("send-keys", "-t", n, "Enter")
    return s


def region(s):
    L = s.split("\n")
    a = next((i for i, l in enumerate(L) if "起點XS" in l), None)
    b = next((i for i, l in enumerate(L) if "終點XZ" in l), None)
    if a is None or b is None:
        return None
    out = [x.rstrip() for x in L[a:b + 1]]
    out[0] = "  " + re.sub(r"^\s*[●⏺]\s?", "", out[0])
    return out


def J(i, cond, desc):
    print("PASS" if cond else "FAIL", i, desc, flush=True)
    if not cond:
        FAIL[0] = 1


def row(L, mark):
    return next((x for x in L if mark in x), "<找不到 %s>" % mark)


def judge(w, L):
    t = "-%d" % w
    J("1a" + t, row(L, "XA") == "    兩格開頭段落XA", "段落行首兩個空白保留：%r" % row(L, "XA"))
    J("1b" + t, row(L, "XB") == "  兩格開頭標題XB", "標題行首空白不保留：%r" % row(L, "XB"))
    J("2a" + t, row(L, "乙XC") == "  甲      乙XC", "段落 Tab 停在 8 的倍數（甲 佔 2 欄）：%r" % row(L, "乙XC"))
    J("2b" + t, row(L, "cdXC2") == "  ab      cdXC2", "段落 Tab 停在 8 的倍數：%r" % row(L, "cdXC2"))
    J("2c" + t, "c       dXJ" in row(L, "dXJ"), "表格儲存格 Tab 停在 8 的倍數：%r" % row(L, "dXJ"))
    J("2d" + t, row(L, "htmlXN").endswith("        htmlXN"), "HTML 區塊行首 Tab 為 8 欄：%r" % row(L, "htmlXN"))
    J("2e" + t, row(L, "codeXN").endswith("ab      codeXN"), "程式碼區塊 Tab 停在 8 的倍數：%r" % row(L, "codeXN"))
    once = lambda m, u: row(L, m).count(u) == 1 and "(" not in row(L, m)
    J("3a" + t, once("XD", "example.com"), "文字＝省略 https:// 的網址只顯示一次：%r" % row(L, "XD"))
    J("3b" + t, row(L, "XE").strip().startswith("Example.com (https://example.com)"), "對照：大小寫不同仍顯示「文字 (網址)」：%r" % row(L, "XE"))
    J("3c" + t, once("XD2", "x.org"), "http:// 只顯示一次：%r" % row(L, "XD2"))
    J("3d" + t, once("XD3", "a@b.co"), "mailto: 只顯示一次：%r" % row(L, "XD3"))
    J("3e" + t, "img.com (https://img.com)" in row(L, "XD4"), "圖片照舊：%r" % row(L, "XD4"))
    J("3f" + t, "ftp.org (ftp://ftp.org)" in row(L, "XD5"), "其他協定照舊：%r" % row(L, "XD5"))
    for i, a, b in (("4a", "引用XF", "項目二XF"), ("4b", "引用二XF", "項目四XF")):
        x = next((k for k, v in enumerate(L) if a in v), None)
        y = next((k for k, v in enumerate(L) if b in v), None)
        J(i + t, x is not None and y == x + 1, "清單項目內引用後接下一項目不空列%s：%r" % ("（原文有空白行）" if i == "4b" else "", L[x:(y or x) + 1] if x is not None else None))
    h = [row(L, m) for m in ("外XH", "內零XH", "內一XH", "內二XH", "外二XH")]
    J("5a" + t, [v.strip() for v in h[1:4]] == ["0. 內零XH", "1. 內一XH", "2. 內二XH"], "第二層由 0 開始的清單每一項都用數字：%r" % h[1:4])
    J("5b" + t, [h[0].strip(), h[4].strip()] == ["1. 外XH", "2. 外二XH"], "外層清單不受影響：%r" % [h[0], h[4]])
    g = [row(L, m) for m in ("零XG", "零子XG", "零次XG")]
    J("5d" + t, [g[0].strip(), g[2].strip()] == ["0. 零XG", "1. 零次XG"], "第一層由 0 開始的清單用數字（內層子清單 %r，以 C 列與 CC 比對）" % g[1].strip())
    J("5c" + t, row(L, "子XQ").strip() == "零子XG" or row(L, "子XQ").strip() == "a. 子XQ" or any(v.strip() == "a. 子XQ" for v in L), "對照：由 1 開始的第二層仍用 a.：%r" % [v for v in L if v.endswith("子XQ")])
    J("6" + t, row(L, "XI").strip() == "&#+160; XI", "&#+160; 原樣顯示：%r" % row(L, "XI"))
    a, b = row(L, "父項XT"), row(L, "子項XT")
    J("7" + t, 0 <= a.find("- ") < b.find("- "), "外層引用後的 Tab 依原文欄位計算：引號後兩格的項目為子項（CommonMark）：%r %r" % (a, b))
    J("8a" + t, re.search(r"│ 全形開頭", row(L, "全形開頭")) is not None, "表格儲存格開頭的全形空白去掉：%r" % row(L, "全形開頭"))
    J("8b" + t, "中\u3000間" in row(L, "間"), "對照：儲存格中間的全形空白保留：%r" % row(L, "間"))
    a = next((k for k, v in enumerate(L) if "這是" in v), None)
    seg = []
    while a is not None and a < len(L) and L[a].strip():
        seg.append(L[a].strip()); a += 1
    toks = [tk for v in seg for tk in v.split()]
    J("10a" + t, bool(seg) and toks == LONG.split(), "含空白的中文長列只在空白處換列、無遺失（%d 列；首列 %r）" % (len(seg), seg[:1]))
    a = next((k for k, v in enumerate(L) if "無空白長段" in v), None)
    seg = []
    while a is not None and a < len(L) and L[a].strip() and "終點" not in L[a]:
        seg.append(L[a].strip()); a += 1
    J("10b" + t, len(seg) > (1 if w == 40 else 1) and "".join(seg) == NOSP, "對照：沒有空白的長段中文逐字換列、無遺失（%d 列）" % len(seg))


try:
    for w in (100, 40):
        n = "om%d" % w; om(n, w)
        ro = region(ask(n, "go", "終點XZ"))
        rc = None
        if CC:
            c = "cc%d" % w; cc(c, w); ccraw = ask(c, "go", "終點XZ"); rc = region(ccraw)
            tmux("kill-session", "-t", c)
        if ro is None:
            J("0-%d" % w, False, "ommd 畫面找不到回覆")
        else:
            open("%s/om%d.txt" % (ROOT, w), "w").write("\n".join(ro) + "\n")
            judge(w, ro)
            if not CC:
                print("SKIP C-%d 找不到 claude，無法並排（環境限制）" % w)
            elif rc is None:
                J("C-%d" % w, False, "CC 畫面找不到回覆"); open("%s/cc%d-screen.txt" % (ROOT, w), "w").write(ccraw)
            else:
                open("%s/cc%d.txt" % (ROOT, w), "w").write("\n".join(rc) + "\n")
                import difflib
                def cut(L):   # 「-」後接 Tab：條文排除（PM 判 CC 缺陷），另列不比對
                    i = next((k for k, v in enumerate(L) if "引用內清單XK" in v), 0)
                    j = next((k for k, v in enumerate(L) if "分隔庚" in v), 0)
                    return L[:i] + L[j:], L[i:j]
                (rc, xc), (ro, xo) = cut(rc), cut(ro)
                print("INFO X-%d 不比對列 CC=%r ommd=%r" % (w, [v for v in xc if v.strip()], [v for v in xo if v.strip()]))
                d = [x for x in difflib.unified_diff(rc, ro, "CC", "ommd", n=0, lineterm="")]
                J("C-%d" % w, ro == rc, "%d 欄與 CC 逐列相同（ommd %d 列、CC %d 列）" % (w, len(ro), len(rc)))
                for x in d[:40]:
                    print("      " + repr(x))
        tmux("kill-session", "-t", n)

    for w in (100, 40):
        n = "int%d" % w; om(n, w)
        ask(n, "STALLME", "部分回覆XP"); time.sleep(1)
        tmux("send-keys", "-t", n, "Escape")
        wait(n, lambda s: "Interrupted" in s, 20); time.sleep(1)
        s = ask(n, "SECOND", "第二回覆XR")
        L = [x.rstrip() for x in s.split("\n")]
        k = next((i for i, v in enumerate(L) if "Interrupted" in v), None)
        ok = k is not None and L[k + 1] == "" and L[k + 2].startswith("❯") and "SECOND" in L[k + 2]
        J("9-%d" % w, ok, "中斷列與下一則使用者訊息之間空一列：%r" % (L[k:k + 3] if k is not None else "找不到中斷列"))
        tmux("kill-session", "-t", n)
finally:
    tmux("kill-server")
    srv.shutdown()
print("  產物：" + ROOT)
sys.exit(FAIL[0])
PY
