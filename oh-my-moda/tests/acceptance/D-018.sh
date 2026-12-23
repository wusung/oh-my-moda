#!/usr/bin/env bash
# 驗收腳本 D-018（互動模式打字不回顯；條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-018-echo-fix-swe.md AC-1～5）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-23 改寫：舊版在沙盒跑 cargo test（被 cargo-gate 擋下，也測不到部署的執行檔）。改以 tmux 實跑受測執行檔，模型為 127.0.0.1 stub。約 15 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-018 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
ENV = {"OMMD_TRUST_WORKSPACE": "1"}


def typ(c, s):
    c.tm("send-keys", "-t", c.tag, "-l", s)


def press(c, *k):
    c.tm("send-keys", "-t", c.tag, *k)


def said(c):
    """送給模型的各次輸入：最後一則 user 訊息的最後一行"""
    return [r["last"].strip().splitlines()[-1] for r in c.reqs if r["last"].strip()]


def a1():
    c = Case("Qkey", env=ENV).tui()
    c.wait(PROMPT)
    time.sleep(1)
    grow = []
    for ch in "abcd":          # 逐鍵：每按一鍵，Enter 前畫面就要有目前的內容
        typ(c, ch)
        want = "abcd"[:len(grow) + 1]
        grow.append(c.wait(r"^\s*[>❯] ?%s\s*$" % want, 5))
    press(c, "BSpace")
    press(c, "BSpace")
    back = c.wait(r"^\s*[>❯] ?ab\s*$", 5)
    typ(c, "XY")
    n = len(c.reqs)
    press(c, "Enter")
    c.wait("STUB-DONE")
    check("1a", all(grow) and n == 0, "逐鍵輸入 abcd，Enter 前每一鍵都出現在畫面：%s；此時模型請求 %d 筆" % (grow, n))
    check("1b", back and said(c)[-1:] == ["abXY"], "退格兩次後畫面為 ab=%s；送出的內容=%s（應為 abXY）" % (back, said(c)))


def a2():
    gate = threading.Event()

    def model(r):
        if "FIRST" in r["last"].strip().splitlines()[-1]:
            gate.wait(20)
        return {"text": "STUB-DONE"}
    c = Case("Qpre", model, env=ENV).tui()
    c.wait(PROMPT)
    time.sleep(1)
    c.key("FIRST")
    end = time.time() + 10
    while not c.reqs and time.time() < end:
        time.sleep(.1)
    typ(c, "PRETYPED-9")       # 回合進行中預打，尚未按 Enter
    time.sleep(1)
    gate.set()
    c.wait("STUB-DONE")
    time.sleep(1.5)
    n = c.screen().count("PRETYPED-9")
    press(c, "Enter")
    end = time.time() + 10
    while len(c.reqs) < 2 and time.time() < end:
        time.sleep(.1)
    check("2", n <= 1 and said(c) == ["FIRST", "PRETYPED-9"], "回合中預打：提示出現後畫面有 %d 份（不得重複；舊版在回合結束時清掉），按 Enter 後送出 %s" % (n, said(c)))


def a3():
    c = Case("Qtty", env=ENV)
    put(c.d + "/w.sh", 'stty -a > "%s/before"; "%s"; stty -a > "%s/after"; echo TTY-SAVED; sleep 20\n' % (c.d, BIN, c.d))
    cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in c.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", "timeout", "60", "bash", c.d + "/w.sh"])
    with LOCK:
        c.tm("new-session", "-d", "-s", c.tag, "-x", "120", "-y", "40", "-c", c.proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
    c.wait(PROMPT)
    time.sleep(1)
    c.key("hi")
    c.wait("STUB-DONE")
    c.key("/exit")
    done = c.wait("TTY-SAVED")
    f = [re.findall(r"-?\b(?:echo|icanon|isig|icrnl|opost)\b", open(c.d + "/" + n).read()) if os.path.exists(c.d + "/" + n) else None for n in ("before", "after")]
    check("3", done and f[0] and "echo" in f[0] and f[0] == f[1], "結束後終端設定：前 %s、後 %s（echo 開啟且相同）" % tuple(f))


def a4():
    c = Case("p", env=ENV).run("-p", "hi")
    check("4", c.rc == 0 and c.out == "STUB-DONE\n", "-p（非 tty）：rc=%s，stdout=%r（只有回應，沒有提示符號或控制碼）" % (c.rc, c.out[:200]))


par([a1, a2, a3, a4])
print("SKIP 5 cargo test --workspace 由 CI 的 build-test 執行（含 d018_input_echo、sa154_interactive_rendering）；沙盒內禁止 cargo")
finish()
PY
