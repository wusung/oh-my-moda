#!/usr/bin/env bash
# 驗收腳本 D-205（對話內容被移除時的提示；部署 ommd @ e88564be6）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 驗證重點（依 handoff/D-205-accept-qa.md Steps 第 1 項）：
#   1. -p 恢復截斷：stderr 有提示並提到 OMMD_HISTORY_BUDGET；stdout 只有模型回覆；rc 0。
#   2. -p 自動壓縮：stderr 提示的則數等於「歷史則數減去請求中保留的則數」（以 stub 收到的請求計算，不寫死）。
#   3. 只移除 1 則時仍有提示，則數為 1。
#   4. 沒有移除時，--print 與 -c -p 兩種模式都沒有提示。
#   5. 互動模式：自動壓縮提示出現在對話區且則數相符；恢復截斷連續兩回合只提示一次；
#      提示後仍可輸入下一則；無移除時不提示。
#   6. 提示不含對話內容（放唯一標記字串，檢查提示中不含該字串）。
set -u
SB=${1:?沙盒}
BIN=${2:-ommd}
HERE="$(cd "$(dirname "$0")" && pwd)"
cd "$SB" || exit 2
ROOT=$(mktemp -d "$SB/acc-D205-XXXXXX") || exit 2
echo "部署 hash：$(jq -r .hash /home/ubuntu/.local/state/oh-my-moda/deployed.json)"
cat > "$ROOT/drive.py" <<'PY'
import os, re, sys, threading, time
sys.path.insert(0, sys.argv[3])
from qa_lib import *

W = {"CLAUDE_CODE_AUTOCOMPACT_WINDOW": "tokens:60"}
BIG = "x" * 1500          # 超過極小視窗，夠把唯一較舊訊息擠出
MARKER = "D205-UNIQUE-MARKER-NOT-IN-HINT"

def autocompact_n(err):
    m = re.search(r"autocompact:\s*(\d+)\s+older message", err or "")
    return int(m.group(1)) if m else None

def compressed_count(messages):
    """stub 收到的請求中「context compressed: N older message(s)」的 N。"""
    for mm in messages:
        t = text_of(mm.get("content") or "")
        m = re.search(r"(\d+)\s+older message\(s\)", t)
        if m:
            return int(m.group(1))
    return None

def make_ans():
    n = [0]
    def f(r):
        n[0] += 1
        return {"text": "ack-%02d" % n[0]}
    return f

# --------------------------------------------------------------- T1：無門檻
c1 = Case("t1")
for i in range(5):
    c1.run("-c" if i else "--print", *(["-p"] if i else []), "m %02d" % i)
check("T1-無門檻",
      c1.rc == 0 and "autocompact:" not in c1.err and "history:" not in c1.err
      and "STUB-DONE" in c1.out,
      "rc=%d stderr提示=%s stdout僅模型回覆=%s" % (c1.rc,
          ("autocompact:" in c1.err) or ("history:" in c1.err), "STUB-DONE" in c1.out))

# --------------------------------------------------------------- T2：自動壓縮，則數與請求比對
c2 = Case("t2", env=dict(W))
for i in range(4):
    c2.run("-c" if i else "--print", *(["-p"] if i else []), "message %02d" % i)
c2.run("-c", "-p", "final two")
N2 = autocompact_n(c2.err)
comp2 = compressed_count(c2.reqs[-1]["req"]["messages"]) if c2.reqs else None
kept2 = len(c2.reqs[-1]["req"]["messages"]) if c2.reqs else None
prev2 = len(c2.reqs[-2]["req"]["messages"]) if len(c2.reqs) >= 2 else 0
# 歷史則數（壓縮前：prev2 筆請求 + 對第 4 輪的助手回覆）減去請求中保留的則數（扣除本輪使用者訊息）
expected2 = (prev2 + 1) - (kept2 - 1) if kept2 else None
check("T2-自動壓縮則數與請求比對",
      c2.rc == 0 and N2 is not None and N2 > 0 and comp2 is not None
      and N2 == comp2 and expected2 is not None and N2 == expected2,
      "stderr移除=%s 請求壓縮標記=%s 歷史-保留=%s (prev=%d kept=%d) stderr=%r"
      % (N2, comp2, expected2, prev2, kept2, c2.err.strip()[:200]))

# ------------------------------------------------------- 只移除 1 則（原缺陷）
cx = Case("tx", env={"CLAUDE_CODE_AUTOCOMPACT_WINDOW": "tokens:10"})
cx.run("--print", "short")
cx.run("-c", "-p", BIG)
Nx = autocompact_n(cx.err)
compx = compressed_count(cx.reqs[-1]["req"]["messages"]) if cx.reqs else None
check("T-只移除1則",
      cx.rc == 0 and Nx == 1 and compx == 1,
      "移除=%s 請求壓縮標記=%s stderr=%r" % (Nx, compx, cx.err.strip()[:200]))

# --------------------------------------------------------------- T3：恢復截斷 / OMMD_HISTORY_BUDGET
c3 = Case("t3", env={"OMMD_HISTORY_BUDGET": "30"})
for i in range(5):
    c3.run("-c" if i else "--print", *(["-p"] if i else []), "msg %02d" % i)
c3.run("-c", "-p", "final three")
check("T3-OMMD_HISTORY_BUDGET",
      c3.rc == 0 and "OMMD_HISTORY_BUDGET" in c3.err and "history:" in c3.err
      and "STUB-DONE" in c3.out,
      "rc=%d 含OMMD_HISTORY_BUDGET=%s 完整stderr=%r" % (c3.rc, "OMMD_HISTORY_BUDGET" in c3.err, c3.err.strip()))
print("  T3 完整 stderr: %r" % c3.err.strip(), flush=True)

# ------------------------------------------------------- T5：無移除，兩模式都不提示
c5 = Case("t5")
c5.run("--print", "solo"); e5a, r5a = c5.err, c5.rc
c5.run("-c", "-p", "solo2"); e5b, r5b = c5.err, c5.rc
check("T5-無移除兩模式不提示",
      r5a == 0 and r5b == 0 and "autocompact:" not in e5a and "history:" not in e5a
      and "autocompact:" not in e5b and "history:" not in e5b,
      "--print rc=%d err=%r | -c -p rc=%d err=%r" % (r5a, e5a.strip(), r5b, e5b.strip()))

# ------------------------------------------------------- T6：提示不含對話內容
c6 = Case("t6", env=dict(W))
for i in range(4):
    c6.run("-c" if i else "--print", *(["-p"] if i else []),
           ("m %02d %s" % (i, MARKER) if i == 0 else "m %02d" % i))
c6.run("-c", "-p", "final six")
N6 = autocompact_n(c6.err)
check("T6-提示不含對話內容",
      c6.rc == 0 and N6 is not None and N6 > 0 and MARKER not in c6.err and MARKER not in c6.out,
      "移除=%s stderr標記=%s stdout標記=%s stderr=%r" % (N6, MARKER in c6.err, MARKER in c6.out, c6.err.strip()[:200]))

# ----------------------------------------------------------- 互動模式（tmux）
# 5a：自動壓縮提示出現在對話區且則數相符；提示後仍可輸入下一則
ct = Case("tui-ac", answer=make_ans(), env=dict(W))
ct.tui("--trust-workspace", "--permission-mode", "bypassPermissions")
ct.wait(PROMPT)
for i in range(8):
    ct.key("m %02d" % i)
    ct.wait("ack-%02d" % (i + 1), 20)
    time.sleep(0.2)
sc = ct.screen()
ac_hint = [l for l in sc.splitlines() if "autocompact:" in l]
ac_comp = compressed_count(ct.reqs[-1]["req"]["messages"]) if ct.reqs else None
check("TUI-自動壓縮提示在對話區且則數相符",
      len(ac_hint) >= 1 and ac_comp is not None and ac_comp > 0,
      "畫面autocompact行=%d 請求壓縮標記=%s" % (len(ac_hint), ac_comp))
ct.key("after-hint")
ct_ok = ct.wait("ack-%02d" % 9, 20)
check("TUI-提示後可輸入下一則", ct_ok, "after-hint ack-09=%s" % ct_ok)

# 5b：恢復截斷連續兩回合只提示一次（第一輪 -c -p 壓縮並提示；第二輪純續談 -c 不新增訊息，不重複提示）
cw = Case("tui-resume", env=dict(W, OMMD_TRUST_WORKSPACE="1"))
cw.run("--print", "m00")
for i in range(1, 6):
    cw.run("-c", "-p", "m %02d" % i)
cw.run("-c", "-p", "roundA"); errA = cw.err; hintA = "autocompact:" in errA
cw.run("-c"); errB = cw.err; hintB = "autocompact:" in errB
check("TUI-恢復截斷兩回合只提示一次",
      hintA and not hintB and cw.rc == 0,
      "roundA提示=%s 純續談roundB提示=%s rc=%d" % (hintA, hintB, cw.rc))

# 5c：無移除時不提示（互動，無預算）
cn = Case("tui-nohint", answer=make_ans())
cn.tui("--trust-workspace", "--permission-mode", "bypassPermissions")
cn.wait(PROMPT)
for i in range(3):
    cn.key("m %02d" % i)
    cn.wait("ack-%02d" % (i + 1), 20)
scn = cn.screen()
check("TUI-無移除不提示",
      "autocompact:" not in scn and "history:" not in scn,
      "無預算互動畫面提示=%s" % ("有" if ("autocompact:" in scn or "history:" in scn) else "無"))

print("  產物：%s" % ROOT, flush=True)
sys.stdout.flush()
finish()
PY
timeout 900 python3 -I "$ROOT/drive.py" "$SB" "$BIN" "$HERE" D-205; rc=$?
echo "  輸出目錄：$ROOT"; exit $rc
