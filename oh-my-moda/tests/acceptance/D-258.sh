#!/usr/bin/env bash
# 驗收腳本 D-258（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-221-auth-methods.md 的 NFR-221-01；backlog D-258 Notes 的驗收條件）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱、Linux pty（tmux 120x40）。五種入口各 N 次：/login moda（互動）、/login（選擇＋金鑰一次貼上）、ommd auth login --provider moda、ommd auth login（選擇＋金鑰一次貼上）、ommd setup-token。
# 每次：提示出現當下讀 pty 的 ECHO 旗標，立即送金鑰；判定畫面沒有金鑰、憑證正確儲存、金鑰沒有送往模型端點。
# 另測：Ctrl+C 後終端還原（shell 內 stty -a）、無效選擇後丟棄剩下輸入（shell 不執行金鑰）、bracketed paste 控制碼不進入金鑰。
# 不能黑箱的條件（Windows、單元測試的先後順序、d242 測試不放寬）印 SKIP 並附原始碼證據。約 3 分鐘。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-258-home"; mkdir -p "$HOME"
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-258 <<'PY'
import sys, shlex, signal, termios, json
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *

N = 20
ENV = {"OMMD_TRUST_WORKSPACE": "1"}   # D-114
PROMPT_KEY = r"貼上 moda 的 API 金鑰|請貼上 moda 簽發的長效憑證"
CHOICE = r"選擇提供者 \[1\]"
STTY = "printf 'ST[%s]\\n' \"$(stty -a | tr ' ' '\\n' | grep -E '^-?(echo|icanon)$' | tr '\\n' ' ')\""


def ans(r):
    return {"text": "STUB-OTHER"}


def key():
    return "sk-qa-fake-" + os.urandom(6).hex()


def flags(c):
    """pty（tmux pane）的 ECHO／ICANON 旗標；讀不到回 None。"""
    t = c.tm("display", "-p", "-t", c.tag, "#{pane_tty}").strip()
    try:
        fd = os.open(t, os.O_RDONLY | os.O_NOCTTY)
        try:
            lf = termios.tcgetattr(fd)[3]
        finally:
            os.close(fd)
        return (bool(lf & termios.ECHO), bool(lf & termios.ICANON))
    except OSError:
        return None


def start(c, args, shell=False):
    env = "env -i HOME=%s PATH=%s LANG=C.UTF-8 LC_ALL=C.UTF-8 TERM=xterm-256color OMMD_TRUST_WORKSPACE=1 OMMD_BASE_URL=%s OMMD_API_KEY=%s OMMD_MODEL=moda OMMD_TMPDIR=%s" % (
        shlex.quote(c.home), shlex.quote(os.environ["PATH"]), shlex.quote(c.env["OMMD_BASE_URL"]), shlex.quote(c.env["OMMD_API_KEY"]), shlex.quote(ROOT + "/.ommd-tmp"))
    run = "bash --norc --noprofile -i" if shell else " ".join(shlex.quote(x) for x in [BIN, *args])
    cmd = "%s %s" % (env, run)
    with LOCK:
        c.tm("new-session", "-d", "-s", c.tag, "-x", "120", "-y", "40", "-c", c.proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")


def burst(c, text):
    """一次寫入（同一個 paste buffer），模擬一次貼上。"""
    b = "qa-" + c.tag
    c.tm("set-buffer", "-b", b, "--", text)
    c.tm("paste-buffer", "-r", "-d", "-b", b, "-t", c.tag)


def cred(c):
    """已儲存的金鑰：憑證庫（/login、auth login）或 token.json（setup-token）；沒有檔案回 None。"""
    out = []
    for p, field in ((c.home + "/.ommd/.credentials.json", "credentials"), (c.home + "/.ommd/token.json", "token")):
        if os.path.exists(p):
            try:
                d = json.load(open(p))
            except ValueError:
                out.append("(不是有效 JSON)")
                continue
            if field == "credentials":
                out += [x.get("value") for x in d.get("credentials", [])]
            else:
                out.append(d.get("token"))
    return out


def reqs_with(c, k):
    return [r for r in c.reqs if k in r["req"].__repr__()]


def leaked(c, k):
    return bool(reqs_with(c, k))


# ---- 五種入口：提示出現時的 ECHO、畫面不顯示金鑰、憑證正確、不送往模型端點 ----
def entry_tui(i, mode):
    tag = "%s%02d" % (mode, i)
    k = key()
    c = Case(tag, answer=ans, env=ENV)
    put(c.proj + "/f.txt", "x\n")
    start(c, [])
    ready = c.wait(PROMPT, 30)
    base = flags(c)
    if mode == "tm":        # /login moda
        c.key("/login moda")
        c.wait(PROMPT_KEY, 20)
    else:                   # /login → 選擇與金鑰一次貼上
        c.key("/login")
        c.wait(CHOICE, 20)
        time.sleep(0.2)
    at = flags(c)
    if mode == "tm":
        c.tm("send-keys", "-t", c.tag, "-l", k)
        c.tm("send-keys", "-t", c.tag, "Enter")
    else:
        burst(c, "1\r" + k + "\r")
    time.sleep(2.5)
    scr = c.screen()
    after = flags(c)
    v = cred(c)
    return dict(ready=ready, at=at, base=base, after=after, shown=k in scr, ok=(k in v and len(v) == 1), leak=leaked(c, k), tail=one(scr[-200:], 200))


def entry_cli(i, mode):
    tag = "%s%02d" % (mode, i)
    k = key()
    c = Case(tag, answer=ans, env=ENV)
    if mode == "ap":      # ommd auth login --provider moda
        start(c, ["auth", "login", "--provider", "moda"])
        rx = PROMPT_KEY
    elif mode == "al":    # ommd auth login（選擇與金鑰一次貼上）
        start(c, ["auth", "login"])
        rx = CHOICE
    else:                 # ommd setup-token
        start(c, ["setup-token"])
        rx = PROMPT_KEY
    c.wait(rx, 20)
    at = flags(c)
    if mode == "al":
        time.sleep(0.2)
        burst(c, "1\r" + k + "\r")
    else:
        c.tm("send-keys", "-t", c.tag, "-l", k)
        c.tm("send-keys", "-t", c.tag, "Enter")
    time.sleep(2.5)
    scr = c.screen()
    v = cred(c)
    return dict(at=at, shown=k in scr, ok=(k in v and len(v) == 1), leak=leaked(c, k), tail=one(scr[-200:], 200))


def batch(fn, mode):
    res = par([lambda i=i: guard(fn, i, mode) for i in range(1, N + 1)], 4)
    return res


def guard(fn, i, mode):
    try:
        return fn(i, mode)
    except Exception as e:
        return {"exc": repr(e), "ok": False, "shown": True, "leak": True, "at": None, "tail": ""}


# ---- 單次情境：Ctrl+C、無效選擇後的丟棄、bracketed paste ----
def ctrl_c_shell():
    """ommd auth login 於 bash 內按 Ctrl+C：程式結束、沒有憑證、之後 stty 顯示 echo 與 icanon 已還原。"""
    c = Case("cc", answer=ans, env=ENV)
    start(c, [], shell=True)
    c.wait(r"\$ ", 15)
    c.tm("send-keys", "-t", c.tag, "-l", BIN + " auth login")
    c.tm("send-keys", "-t", c.tag, "Enter")
    c.wait(r"貼上 moda", 20)
    c.tm("send-keys", "-t", c.tag, "C-c")
    time.sleep(2)
    c.tm("send-keys", "-t", c.tag, "-l", STTY)
    c.tm("send-keys", "-t", c.tag, "Enter")
    c.wait(r"ST\[[^%\]]*\]", 15)
    time.sleep(0.5)
    st = re.findall(r"ST\[([^%\]]*)\]", c.screen())
    toks = st[-1].split() if st else None
    return dict(stty=toks, cred=cred(c), ok=toks is not None and set(toks) == {"echo", "icanon"})


def ctrl_c_tui():
    """/login moda 於互動模式按 Ctrl+C：會話仍在、回到提示符、沒有憑證、ECHO 與 ICANON 回到閒置時的值。"""
    c = Case("cct", answer=ans, env=ENV)
    put(c.proj + "/f.txt", "x\n")
    start(c, [])
    c.wait(PROMPT, 30)
    base = flags(c)
    c.key("/login moda")
    c.wait(PROMPT_KEY, 20)
    c.tm("send-keys", "-t", c.tag, "C-c")
    time.sleep(2)
    s = c.screen()
    return dict(base=base, after=flags(c), alive=bool(re.search(PROMPT, s, re.M)), cred=cred(c), tail=one(s[-160:], 160))


def discard_tui():
    """互動 /login：無效選擇、Enter、金鑰、Enter 一次貼上。金鑰不得成為訊息送往端點，也不得儲存。"""
    k = key()
    c = Case("dt", answer=ans, env=ENV)
    put(c.proj + "/f.txt", "x\n")
    start(c, [])
    c.wait(PROMPT, 30)
    c.key("/login")
    c.wait(CHOICE, 20)
    burst(c, "9\r" + k + "\r")
    time.sleep(3)
    s = c.screen()
    return dict(shown=k in s, leak=leaked(c, k), cred=cred(c), msg="登入取消" in s, tail=one(s[-200:], 200))


def discard_shell():
    """bash 內 ommd auth login：無效選擇後剩下的金鑰不得被 shell 執行。"""
    k = key()
    c = Case("ds", answer=ans, env=ENV)
    start(c, [], shell=True)
    c.wait(r"\$ ", 15)
    c.tm("send-keys", "-t", c.tag, "-l", BIN + " auth login")
    c.tm("send-keys", "-t", c.tag, "Enter")
    c.wait(CHOICE, 20)
    burst(c, "9\r" + k + "\r")
    time.sleep(2)
    c.tm("send-keys", "-t", c.tag, "-l", "echo QA''DONE-DS")
    c.tm("send-keys", "-t", c.tag, "Enter")
    c.wait(r"^QADONE-DS\s*$", 15)
    time.sleep(0.5)
    s = c.screen()
    return dict(ran="command not found" in s and k in s, done="QADONE-DS" in s, cred=cred(c), msg="無效的提供者選擇" in s)


def bracketed_tui():
    """互動 /login moda：金鑰以 bracketed paste 標記包住貼上，儲存的金鑰必須與貼上的字串完全相同。"""
    k = key()
    c = Case("bp", answer=ans, env=ENV)
    put(c.proj + "/f.txt", "x\n")
    start(c, [])
    c.wait(PROMPT, 30)
    c.key("/login moda")
    c.wait(PROMPT_KEY, 20)
    burst(c, "\x1b[200~" + k + "\x1b[201~\r")
    time.sleep(2.5)
    v = cred(c)
    return dict(exact=(v == [k]), v=[one(x, 60) for x in v], shown=k in c.screen())


def run_all():
    out = {}
    out["tm"] = batch(entry_tui, "tm")
    out["pc"] = batch(entry_tui, "pc")
    out["ap"] = batch(entry_cli, "ap")
    out["al"] = batch(entry_cli, "al")
    out["st"] = batch(entry_cli, "st")
    return out


signal.signal(signal.SIGALRM, lambda *_: (check("0", False, "超過 540 秒仍未完成"), finish()))
signal.alarm(540)
R = run_all()
single = par([ctrl_c_shell, ctrl_c_tui, discard_tui, discard_shell, bracketed_tui], 3)
signal.alarm(0)

NAMES = {"tm": "/login moda（互動，提示出現後立即送金鑰）", "pc": "/login（選擇＋金鑰一次貼上）", "ap": "ommd auth login --provider moda（提示出現後立即送金鑰）",
         "al": "ommd auth login（選擇＋金鑰一次貼上）", "st": "ommd setup-token（提示出現後立即送金鑰）"}
for key_, nm in NAMES.items():
    rs = R[key_]
    exc = [x["exc"] for x in rs if "exc" in x]
    good = sum(1 for x in rs if x.get("ok") and not x.get("shown") and not x.get("leak"))
    prompt_off = sum(1 for x in rs if x.get("at") and x["at"][0] is False)
    check("1-" + key_, not exc and good == N,
          "%s：不顯示金鑰、憑證正確儲存、未送往模型端點＝%d/%d；提示出現時 ECHO 已關閉＝%d/%d；例外=%s；畫面尾段（失敗樣本）=%s" % (
              nm, good, N, prompt_off, len(rs), exc[:1], next((x.get("tail", "") for x in rs if not (x.get("ok") and not x.get("shown") and not x.get("leak"))), "無")))

tm = R["tm"]
check("3-tui-restore", all(x.get("base") == x.get("after") and x.get("base") is not None for x in tm + R["pc"]),
      "/login 結束後 ECHO／ICANON 與提示前相同（閒置基準）：/login moda %d/%d、/login %d/%d" % (
          sum(1 for x in tm if x.get("base") == x.get("after")), N, sum(1 for x in R["pc"] if x.get("base") == x.get("after")), N))

cc = single[0]
check("4-ctrlc-shell", cc["ok"] and cc["cred"] == [], "ommd auth login 於 bash 內 Ctrl+C：stty 顯示 echo icanon 已還原=%s；憑證=%s" % (cc["stty"], cc["cred"]))
ct = single[1]
check("4-ctrlc-tui", ct["alive"] and ct["after"] == ct["base"] and ct["base"] is not None and ct["cred"] == [],
      "/login moda 按 Ctrl+C：會話仍在=%s；ECHO／ICANON 基準 %s 結束後 %s；憑證=%s；畫面尾段=%s" % (ct["alive"], ct["base"], ct["after"], ct["cred"], ct["tail"]))
dt = single[2]
check("5-discard-tui", not dt["shown"] and not dt["leak"] and dt["cred"] == [] and dt["msg"],
      "/login 無效選擇 9 後一次貼上金鑰：金鑰不顯示=%s；未送往模型端點=%s；未儲存=%s；顯示「登入取消」=%s" % (not dt["shown"], not dt["leak"], dt["cred"] == [], dt["msg"]))
ds = single[3]
check("5-discard-shell", not ds["ran"] and ds["done"] and ds["cred"] == [] and ds["msg"],
      "ommd auth login 無效選擇 9 後一次貼上金鑰：shell 沒有執行金鑰=%s；後續命令有執行=%s；未儲存=%s；顯示「無效的提供者選擇」=%s" % (not ds["ran"], ds["done"], ds["cred"] == [], ds["msg"]))
bp = single[4]
check("6-paste", bp["exact"], "bracketed paste 包住的金鑰儲存值與貼上字串完全相同＝%s；儲存值（截斷）=%s；畫面顯示金鑰=%s" % (bp["exact"], bp["v"], bp["shown"]))

print("SKIP 7-win Windows 未實測：沙盒為 Linux，本項無 Windows 執行環境；交接單已註明未實測。", flush=True)
print("SKIP 7-mac macOS 未實測：沙盒為 Linux。", flush=True)
print("SKIP 8-unit 先後順序的單元測試（修正前必須失敗）：原始碼證據：rg -n 'fn open_fails_unless_echo_is_really_off|fn dropping_discards_everything_unread|fn paste_marks_are_removed' oh-my-moda/crates/oh-my-moda-ui/src/secret_prompt/tests.rs 命中；修正前失敗須 cargo test 執行，沙盒不能執行。", flush=True)
print("SKIP 8-d242 ac25_login_during_a_session_blocks_the_next_request 不得放寬：原始碼證據：rg -n 'fn ac25_login_during_a_session_blocks_the_next_request' oh-my-moda/crates/oh-my-moda-cli/tests/d242_key_endpoint/interactive.rs 命中第 108 行；未放寬須 diff 核對，cargo test 不在沙盒執行。", flush=True)
finish()
PY
