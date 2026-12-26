#!/usr/bin/env bash
# 驗收腳本 D-112（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-004-hooks.md 的 FR-004-06、AC-004-05；backlog D-112 驗收 (a)～(d)）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：127.0.0.1 stub 扮演模型，以 -p 實測已部署執行檔（PreToolUse、既有設定）；Interrupt 以 tmux TUI 送 Escape 實測。
#       判定依客觀證據：hook 子行程是否在逾時前被終止（sleep 行程消失、完成標記檔不存在）、工具是否照常執行、耗時、畫面。
#       (a) 三事件預設逾時（600／600／30）無法黑箱實測（需等 10 分鐘或 30 秒且 Stop 須結束回合），以 SKIP 記錄，原始碼證據寫在驗收檔。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-112-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-112 <<'PY'
import sys, glob
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框

def bash_stub(cmd):
    def f(r):
        if r["results"]:
            return {"text": "STUB-DONE"}
        return {"tool": [t for t in r["tools"] if t.lower() == "bash"][0], "input": {"command": cmd, "description": "qa"}}
    return f

def until(f, t):
    end = time.time() + t
    while True:
        v = f()
        if v or time.time() >= end:
            return v
        time.sleep(0.1)

def pgrep(pat):
    return subprocess.run(["pgrep", "-f", pat], stdout=subprocess.PIPE).stdout.decode().split()

# ---------- (b) PreToolUse timeout:1，hook 執行 sleep 5 ----------
M_B = "%s/%s" % (ROOT, "b-mark")
os.makedirs(M_B)
SLEEP_B = "5.0131"
hook_b = "date +%%s.%%N > %s/pre-start; sleep %s; touch %s/pre-done" % (M_B, SLEEP_B, M_B)
cb = Case("b", bash_stub("echo ran > ran.txt"), user={"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": hook_b, "timeout": 1}]}]}})
t0 = time.time()
cb.run("--permission-mode", "bypassPermissions", "-p", "hi")
el = time.time() - t0
ran_b = os.path.exists(cb.proj + "/ran.txt")
done_b = os.path.exists(M_B + "/pre-done")
started_b = os.path.exists(M_B + "/pre-start")
check("b", started_b and (not done_b) and ran_b and el < 4.5 and cb.rc == 0,
      "PreToolUse timeout:1＋sleep %s：hook 啟動=%s；完成標記=%s（應不存在）；工具照常執行=%s；總耗時 %.2fs（應 <4.5）；rc=%s" % (
          SLEEP_B, started_b, done_b, ran_b, el, cb.rc))

# ---------- (c) Interrupt timeout:1，hook 執行 sleep 5（TUI 送 Escape） ----------
M_C = "%s/%s" % (ROOT, "c-mark")
os.makedirs(M_C)
SLEEP_C = "5.0173"
hook_c = "date +%%s.%%N > %s/int-start; sleep %s; touch %s/int-done" % (M_C, SLEEP_C, M_C)
cc = Case("c", bash_stub("sleep 30"), user={"hooks": {"Interrupt": [{"matcher": "*", "hooks": [{"type": "command", "command": hook_c, "timeout": 1}]}]}, "permissions": {"allow": ["Bash", "bash"]}})
cc.tui()
ready_c = cc.wait(PROMPT, 30)
cc.key("QA-BASH")
until_c = until(lambda: any(r.get("last") and "QA-BASH" in r["last"] for r in cc.reqs), 20)
time.sleep(1.5)
cc.tm("send-keys", "-t", cc.tag, "Escape")
seen_c = cc.wait("Interrupted", 10)
st = until(lambda: os.path.exists(M_C + "/int-start") and os.path.getmtime(M_C + "/int-start"), 10)
gone_at = None
if st:
    end = time.time() + 6
    while time.time() < end:
        if not pgrep("^sleep %s$" % re.escape(SLEEP_C)):
            gone_at = time.time() - os.path.getmtime(M_C + "/int-start")
            break
        time.sleep(0.1)
time.sleep(max(0, 7 - (time.time() - st if st else 0)))
done_c = os.path.exists(M_C + "/int-done")
still_c = bool(pgrep("^sleep %s$" % re.escape(SLEEP_C)))
check("c", ready_c and until_c and seen_c and st and gone_at is not None and gone_at < 2.5 and not done_c and not still_c,
      "Interrupt timeout:1＋sleep %s：TUI 就緒=%s；turn 進行中=%s；畫面 Interrupted=%s；hook 啟動=%s；sleep 子程序消失於 %s 秒後（應 <2.5）；完成標記=%s（應不存在）；仍存在=%s" % (
          SLEEP_C, ready_c, until_c, seen_c, bool(st), ("%.2f" % gone_at) if gone_at is not None else None, done_c, still_c))
cc.tm("kill-server")

# ---------- (d) 既有設定（無 timeout 欄位）照常載入並執行 ----------
M_D = "%s/%s" % (ROOT, "d-mark")
os.makedirs(M_D)
legacy = {"hooks": {
    "PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": "touch %s/pre" % M_D}]}],
    "Stop": [{"matcher": "*", "hooks": [{"type": "command", "command": "touch %s/stop" % M_D}]}]}}
cd_ = Case("d", bash_stub("echo ran > ran.txt"), user=legacy)
cd_.run("--permission-mode", "bypassPermissions", "-p", "hi")
ok_d = cd_.rc == 0 and os.path.exists(cd_.proj + "/ran.txt") and os.path.exists(M_D + "/pre") and os.path.exists(M_D + "/stop")
check("d", ok_d, "既有設定（無 timeout）：rc=%s；工具執行=%s；PreToolUse hook 執行=%s；Stop hook 執行=%s" % (
    cd_.rc, os.path.exists(cd_.proj + "/ran.txt"), os.path.exists(M_D + "/pre"), os.path.exists(M_D + "/stop")))

# ---------- (a) 預設逾時：黑箱不可觀察，SKIP ----------
print("SKIP a 原始碼證據，未黑箱：rg -n 'EVENT_DEFAULTS|TYPE_DEFAULTS|(\"Interrupt\", 30)|(\"command\", 600)' crates/oh-my-moda-hooks/src/hook/timeout.rs（須有單元測試 timeout/tests.rs）", flush=True)

sys.exit(1 if FAIL else 0)
PY
