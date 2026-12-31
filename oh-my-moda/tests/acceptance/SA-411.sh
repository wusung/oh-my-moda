#!/usr/bin/env bash
# 驗收腳本 SA-411（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-020-interactive.md，AC-020-01、FR-020-03）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型請求只送 127.0.0.1 stub；每個情境獨立假 HOME、假金鑰（qa_lib.py）。互動以私有 socket 的 tmux 120x40。
# 直接執行 ommd（外層不包 timeout：timeout 會轉送 SIGINT，一次 Ctrl+C 變兩次）；結束時 kill-server。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; cd "$SB" || exit 2
export HOME="$SB/SA-411-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" SA-411 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

REPLY = "STUB-REPLY-411"


def start(tag, repo, *args):
    c = Case(tag, lambda r: {"text": REPLY})
    if repo:
        subprocess.run(["git", "-C", c.proj, "init", "-q", "-b", "main"], check=True)
    cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in c.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", BIN, *args])
    with LOCK:
        c.tm("new-session", "-d", "-s", c.tag, "-x", "120", "-y", "40", "-c", c.proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
    return c


def state(c):
    """(是否已結束, 結束碼, 訊號)"""
    d, s, g = (c.tm("display-message", "-p", "-t", c.tag, "#{pane_dead}|#{pane_dead_status}|#{pane_dead_signal}").strip().split("|") + ["", ""])[:3]
    return d == "1", s, g


def ended(c, t=8):
    end = time.time() + t
    while time.time() < end:
        if state(c)[0]:
            break
        time.sleep(0.2)
    return state(c)


def tail(c, n=6):
    return " / ".join([l.rstrip() for l in c.screen().split("\n") if l.strip()][-n:])


def ready(c):
    """等到輸入提示；若先出現資料夾信任詢問就回答同意。回傳 (出現提示, 是否出現過信任詢問)。"""
    trust = False
    end = time.time() + 25
    while time.time() < end:
        s = c.screen()
        if "Yes, I trust this folder" in s and "Welcome" not in s:
            if not trust:      # 選單預設停在「No, exit」：下移一格再 Enter
                trust = True
                put(c.d + "/trust.txt", s)
                c.tm("send-keys", "-t", c.tag, "Down")
                time.sleep(0.5)
                c.tm("send-keys", "-t", c.tag, "Enter")
                time.sleep(1.5)
            time.sleep(0.2)
            continue
        if re.search(PROMPT, s, re.M):
            time.sleep(1)
            return True, trust
        time.sleep(0.2)
    return False, trust


for repo, x, w in ((False, "n", "非 repo"), (True, "g", "repo 內")):
    # AC-020-01 前半：--interactive → 提示符 → exit → 0
    c = start("a" + x, repo, "--interactive")
    ok, trust = ready(c)
    alive = not state(c)[0]
    scr = tail(c)
    c.key("hello-411")
    got = c.wait(REPLY, 20)
    time.sleep(1)
    info("01-" + x, "%s 信任詢問=%s；啟動畫面尾端=『%s』" % (w, trust, one(scr, 300)))
    check("01-prompt-" + x, ok and alive and got and bool(c.reqs), "%s --interactive：進入提示符=%s、程序仍在=%s、輸入 hello-411 後收到回覆=%s、請求數=%d" % (w, ok, alive, got, len(c.reqs)))
    c.key("exit")
    d, s, g = ended(c)
    check("01-exit-" + x, d and s == "0" and len(c.reqs) == 1, "%s 輸入 exit：已結束=%s 結束碼=%s 訊號=%s；exit 沒有送給模型（請求數仍 %d）" % (w, d, s, g or "無", len(c.reqs)))

    # AC-020-01 後半：--interactive 與 --print 併用（同樣在 TTY 內）
    c = start("p" + x, repo, "--interactive", "--print", "test")
    d, s, g = ended(c, 30)
    scr = c.screen()
    body = json.dumps(c.reqs[0]["req"]["messages"]) if c.reqs else ""
    noprompt = not re.search(PROMPT, scr, re.M)
    check("01-print-" + x, d and s == "0" and REPLY in scr and len(c.reqs) == 1 and '"test"' in body and noprompt,
          "%s --interactive --print test：已結束=%s 結束碼=%s 請求數=%d 送出 test=%s 輸出含回覆=%s 無提示符=%s（對照 01-prompt 只少 --print 有提示符）；畫面=『%s』" % (w, d, s, len(c.reqs), '"test"' in body, REPLY in scr, noprompt, one(tail(c), 250)))

    # FR-020-03：Ctrl+C
    c = start("c1" + x, repo, "--interactive")
    ok, _ = ready(c)
    c.tm("send-keys", "-t", c.tag, "C-c")
    d, s, g = ended(c, 5)
    info("03-once-" + x, "%s 閒置按一次 Ctrl+C：提示符先出現=%s；5 秒後已結束=%s 結束碼=%s 訊號=%s；畫面=『%s』" % (w, ok, d, s or "-", g or "無", one(tail(c, 4), 250)))
    for gap, name in ((0.5, "fast"), (1.5, "slow")):
        c = start("c2" + x + name, repo, "--interactive")
        ok, _ = ready(c)
        c.tm("send-keys", "-t", c.tag, "C-c")
        time.sleep(gap)
        c.tm("send-keys", "-t", c.tag, "C-c")
        d, s, g = ended(c, 8)
        check("03-twice-%s-%s" % (name, x), ok and d and s == "0", "%s 閒置按兩次 Ctrl+C（間隔 %.1fs）：已結束=%s 結束碼=%s（預期 0）訊號=%s；畫面=『%s』" % (w, gap, d, s or "-", g or "無", one(tail(c, 4), 250)))
    c = start("c0" + x, repo, "--interactive")
    ok, _ = ready(c)
    d, s, g = ended(c, 8)
    check("03-ctl-" + x, ok and not d, "%s 對照（只少 Ctrl+C）：8 秒後已結束=%s" % (w, d))
finish()
PY
