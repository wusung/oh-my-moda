#!/usr/bin/env bash
# 驗收腳本 SA-116（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-097-status-command.md；第 1 段：閒置時的 /status）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。只用本機 stub 模型與隔離 HOME，不需要任何金鑰。約 60 秒。
# 預期取自 REQ-097、handoff/SA-116-swe-20262778.md 與 docs/usage.md 的 /status 一節。
# 不驗：FR-097-03／AC-097-03（回應中立即執行，第 2 段未合入）、AC-097-02 的 background job 兩個值（lead 裁決不適用）。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/SA-116-home"; mkdir -p "$HOME"
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-116 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import qa_lib

qa_lib.MODELS[:] = ["moda", "qa-alt"]
HANG = {"hang"}
AUTH = {}


class H(qa_lib.Handler):
    def do_GET(self):
        tag = self.path.split("/")[1]
        AUTH.setdefault(tag, []).append((self.path, self.headers.get("authorization") or self.headers.get("x-api-key") or ""))
        if tag in HANG and "/models" in self.path:
            time.sleep(45)
            return
        super().do_GET()


qa_lib.SERVER.RequestHandlerClass = H
FIELDS = ("Version", "Session name", "Session ID", "Directory", "Session kind", "Model", "Provider", "Account", "Connection")


def fields(s):
    """畫面上最後一次 /status 的欄位。"""
    d = {}
    for line in s.splitlines():
        m = re.match(r"^\s*(%s):(\s+)(.*?)\s*$" % "|".join(FIELDS), line)
        if m:
            if m[1] == "Version":
                d = {}
            d[m[1]] = m[3]
            d.setdefault("_col", set()).add(line.index(m[3]) - line.index(m[1]) if m[3] else 0)
    return d


def start(c, *a):
    c.tui(*a)
    ready = r"^[>❯]\s*$|^[>❯] (?!No, exit)"
    c.wait("Trust this folder|" + ready, 25)
    if "Trust this folder" in c.screen():      # 新目錄的信任詢問：選 Yes
        c.tm("send-keys", "-t", c.tag, "Down")
        time.sleep(0.3)
        c.tm("send-keys", "-t", c.tag, "Enter")
        time.sleep(1.5)
    if not c.wait(ready, 25):
        info(c.tag, "畫面沒有出現提示字元：" + c.screen())
    time.sleep(0.8)
    return c


def status(c, cmd="/status", t=15, count=1):
    c.key(cmd)
    c.wait(r"(?s)(?:Connection:\s+(?:OK|failed|unknown).*?){%d}" % count, t)
    time.sleep(0.4)
    return fields(c.screen())


def normal():
    c = start(Case("a"), "--name", "qa-status-name")
    d = status(c)
    scr = c.screen()
    info("1", "畫面欄位：%s" % {k: v for k, v in d.items() if k != "_col"})
    check("1a", "Unknown command" not in scr and all(k in d for k in FIELDS), "/status 顯示版本、會話、模型、供應商、帳號、連線各列")
    check("1b", d.get("Version", "").split(" ")[:1] == VERSION.split(" ")[:1], "版本號與 --version 一致：畫面 %r／--version %r" % (d.get("Version"), VERSION))
    check("1b2", d.get("Version") == VERSION, "Version 整列與 --version 輸出相同（usage.md「與 ommd --version 相同」，範例含 (oh my jet)）：畫面 %r／--version %r" % (d.get("Version"), VERSION))
    check("1c", d.get("Session name") == "qa-status-name", "Session name=%r" % d.get("Session name"))
    check("1d", re.fullmatch(r"[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}", d.get("Session ID", "")) is not None, "Session ID 是 UUID：%r" % d.get("Session ID"))
    check("1e", d.get("Directory") == os.path.realpath(c.proj), "Directory 是目前目錄完整路徑：%r" % d.get("Directory"))
    check("2a", d.get("Session kind") == "interactive", "一般會話 Session kind=%r" % d.get("Session kind"))
    check("1f", d.get("Model") == "moda" and d.get("Provider", "").startswith("moda (") and "127.0.0.1" in d.get("Provider", ""), "Model=%r Provider=%r" % (d.get("Model"), d.get("Provider")))
    check("1g", d.get("Account") == "env:OMMD_API_KEY", "Account=%r" % d.get("Account"))
    check("1h", d.get("Connection") == "OK", "端點可用時 Connection=%r" % d.get("Connection"))
    check("1i", len(d.get("_col", ())) == 1, "欄位值左對齊（欄位起點到值的距離）：%s" % d.get("_col"))
    check("1j", len(c.reqs) == 0, "/status 沒有送出對話請求（POST=%d）" % len(c.reqs))
    n_get = len(AUTH.get("a", []))
    c.key("QA-HELLO")
    ok = c.wait("STUB-DONE", 20)
    check("1k", ok and len(c.reqs) >= 1, "對照與復原：/status 之後一般訊息照常送出並顯示回應（POST=%d）" % len(c.reqs))
    time.sleep(0.5)
    d2 = status(c, count=2)
    check("4c", d2.get("Connection") == "OK" and len(AUTH.get("a", [])) > n_get, "每次 /status 重新向端點查詢（GET %d → %d）" % (n_get, len(AUTH.get("a", []))))
    c.key("/model qa-alt")
    time.sleep(2)
    d3 = status(c, count=3)
    check("4a", d3.get("Model") == "qa-alt", "/model qa-alt 之後 Model=%r" % d3.get("Model"))


def offline():
    import socket
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]
    s.close()
    c = start(Case("off", env={"OMMD_BASE_URL": "http://127.0.0.1:%d" % port}))
    d = status(c, t=20)
    v = d.get("Connection", "")
    check("1l", v.startswith("failed (") and "OK" not in v.split("(")[0] and v != "OK", "端點沒有人監聽：Connection=%r（對照 1h 為 OK）" % v)
    check("1m", "Version" in d and d.get("Model") == "moda", "離線時其他列照常顯示")


def timeout_case():
    c = start(Case("hang"))
    t0 = time.time()
    c.key("/status")
    early = c.wait(r"Session kind:", 4)
    early_at = time.time() - t0
    pending = "Connection:    unknown" not in c.screen()
    got = c.wait(r"Connection:\s+(OK|failed|unknown)", 20)
    el = time.time() - t0
    d = fields(c.screen())
    check("NFR2a", got and d.get("Connection") == "unknown (no response within 5s)", "端點不回應：Connection=%r" % d.get("Connection"))
    check("NFR2b", 4.0 <= el <= 8.0, "逾時結果在 %.1f 秒出現（上限 5 秒，含送鍵約 0.3 秒與畫面取樣）" % el)
    check("NFR2c", early and pending, "其他列先印出（%.1f 秒時已有 Session kind，連線結果尚未出現）" % early_at)
    c.key("/help")
    check("NFR2d", c.wait(r"/status\b.*連線", 15), "逾時後仍可輸入下一則指令（/help 有回應且列出 /status）")


def secrets():
    key = "qa-LEAKKEY-" + os.urandom(12).hex()
    c = Case("leak")
    c.env["OMMD_API_KEY"] = key
    c.env["OMMD_BASE_URL"] = "http://qauser:qaPASSWORD77@127.0.0.1:%d/leak" % PORT
    start(c)
    d = status(c, t=20)
    s = c.screen()
    info("S", "欄位：%s" % {k: v for k, v in d.items() if k in ("Provider", "Account", "Connection")})
    check("S1", "Account" in d and "Provider" in d, "對照：畫面有 Provider 與 Account 列")
    check("S2", key not in s and key[:16] not in s and "LEAKKEY" not in s, "畫面不含金鑰")
    check("S3", "qaPASSWORD77" not in s and "qauser" not in s, "畫面不含端點網址的帳號密碼")
    sent = [a for _, a in AUTH.get("leak", [])]
    info("S", "stub 收到的 GET 是否帶該金鑰：%s；GET 次數 %d" % (any(key in a for a in sent), len(sent)))
    c2 = Case("query")
    c2.env["OMMD_BASE_URL"] = URL + "/query?token=qaQUERYSECRET88"
    start(c2)
    d2 = status(c2, t=20)
    s2 = c2.screen()
    info("S", "查詢字串情境欄位：%s" % {k: v for k, v in d2.items() if k in ("Provider", "Connection")})
    check("S4", "Provider" in d2 and "Connection" in d2 and "qaQUERYSECRET88" not in s2, "畫面不含端點網址的查詢字串（對照：Provider、Connection 列有顯示）")


def unsaved():
    c = start(Case("ns"), "--no-session-persistence")
    d = status(c)
    check("1n", d.get("Session ID") == "not saved", "--no-session-persistence：Session ID=%r" % d.get("Session ID"))
    check("1o", "Version" in d and "Session name" not in d, "沒有會話名稱時省略 Session name 列（對照 1c）：%r" % d.get("Session name"))


def nomodel():
    c = start(Case("nm", model=None))
    d = status(c)
    check("1p", d.get("Model") == "not set", "沒有設定模型：Model=%r（對照 1f）" % d.get("Model"))


def nologin():
    c = Case("nl")
    del c.env["OMMD_API_KEY"]
    start(c)
    d = status(c)
    if "Account" not in d:
        info("1q", "沒有憑證時的畫面：" + c.screen())
    check("1q", d.get("Account") == "not logged in", "沒有憑證：Account=%r（對照 1g）" % d.get("Account"))


def custom(tag, extra, want):
    p = {"baseURL": "%s/%s/v1" % (URL, tag), "models": {"qa-m": {}}}
    p.update(extra)
    c = start(Case(tag, model="qacp/qa-m", user={"providers": {"qacp": p}}))
    d = status(c)
    s = c.screen()
    info("P", "%s 欄位：%s" % (tag, {k: v for k, v in d.items() if k in ("Model", "Provider", "Account", "Connection")}))
    check("P-" + tag, d.get("Provider") == "qacp" and d.get("Account") == want, "自訂供應商：Provider=%r（應只有 id）Account=%r（應 %s）" % (d.get("Provider"), d.get("Account"), want))
    if extra.get("apiKey"):
        check("S5", extra["apiKey"] not in s, "畫面不含自訂供應商的金鑰")


def control():
    name = "qaA\x1b[31mRED\x07qaB"
    c = start(Case("ctl"), "--name", name)
    d = status(c)
    v = d.get("Session name", "")
    raw = c.tm("capture-pane", "-p", "-e", "-J", "-S", "-", "-t", c.tag)
    line = next((l for l in raw.splitlines() if "Session name:" in l), "")
    check("C1", "qaA" in v and "qaB" in v and "\x1b[31m" not in line and "\x07" not in line, "會話名稱中的控制序列不原樣輸出：值=%r 原始列=%r" % (v, line))


def printmode():
    c = Case("p").run("-p", "/status")
    out = (c.out + c.err)
    check("P1", c.rc == 0 and "/status isn't available in this environment." in c.out and len(c.reqs) == 0, "-p /status：rc=%s stdout=%r POST=%d" % (c.rc, c.out.strip(), len(c.reqs)))
    c2 = Case("p2").run("-p", "QA-HELLO")
    check("P2", c2.rc == 0 and len(c2.reqs) >= 1, "對照：-p 一般提示有送出請求（rc=%s POST=%d）" % (c2.rc, len(c2.reqs)))


par([normal, offline, timeout_case, secrets, unsaved, nomodel, nologin,
     lambda: custom("cpnk", {}, "no key"), lambda: custom("cpk", {"apiKey": "qa-CUSTOMKEY-0123456789abcdef"}, "key configured"),
     control, printmode], 4)
skip = lambda i, m: print("SKIP %s %s" % (i, m))
skip("3", "AC-097-03／FR-097-03／NFR-097-01 回應中立即執行：第 2 段未合入，lead 裁決不在本次範圍")
skip("2b", "AC-097-02 background job · attached／unattended：背景會話沒有可輸入 /status 的地方，lead 裁決不適用")
finish()
PY
