#!/usr/bin/env bash
# 驗收腳本 D-252（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md 的 FR-207-14、AC-207-14；REQ-315-interactive-style.md 的 AC-315-12；backlog D-252 Notes 的驗收條件）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：互動模式 tmux（起始 80x30）；回合中（模型回應被 stub 停 12 秒）縮到 80x9、輸入排隊訊息與草稿、再放大到 100x30。重複 12 次，每次獨立 HOME 與專案。
# 判定：底部區最後 6 列（回合中）／5 列（回合結束）結構、分隔線寬度＝終端寬度、捲動紀錄無寬度不符的分隔線與多餘的模式列、草稿與排隊訊息不遺失。
# 不能黑箱的條件（修正前重現、高負載連續 50 次 cargo test、不靠機率的新測試）印 SKIP 並附原始碼證據，不計入判定。約 90 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-252-home"; mkdir -p "$HOME"
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-252 <<'PY'
import sys, shlex, signal
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *

N = 12
W_START, H_START = 80, 30          # 起始大小
W_SMALL, H_SMALL = 80, 9           # 回合中縮到放不下（與 backlog 的重現條件相同）
W_BIG, H_BIG = 100, 30             # 回合中放大
HOLD = 12                          # 第一個回合的模型回應延遲秒數，讓縮放發生在回合中
ENV = {"OMMD_TRUST_WORKSPACE": "1"}  # D-114


def ans(r):
    last = r["last"].strip().split("\n")[-1]     # 這次輸入（最後一行），不看先前對話
    if "QA-R01" in last:
        time.sleep(HOLD)
        return {"text": "R1-END"}
    if "QUEUED-K1" in last:
        return {"text": "Q-END"}
    return {"text": "OTHER-END"}


def size(c):
    return c.tm("display", "-p", "-t", c.tag, "#{window_width}x#{window_height}").strip()


def rows_of(s):
    rs = [l.rstrip() for l in s.split("\n")]
    while rs and not rs[-1].strip():
        rs.pop()
    return rs


def sep(l, w):
    return l.strip() == "─" * w


def struct(rs, w, turn):
    """turn=True：最後 6 列為 進度列／分隔線／❯／分隔線／狀態列／模式列；False：最後 5 列（無進度列）。"""
    need = 6 if turn else 5
    if len(rs) < need:
        return False, "列數不足 %d" % len(rs)
    t = rs[-need:]
    if turn:
        pro, t = t[0], t[1:]
        if not pro.strip() or sep(pro, w):
            return False, "進度列為空：%r" % pro
    s1, inp, s2, st, mode = t
    ok = sep(s1, w) and inp.startswith("❯") and sep(s2, w) and st.strip() != "" and re.search(r"(mode|permissions) on", mode) is not None
    return ok, "分隔線=%s,%s 寬度=%d,%d；輸入列=%r；模式列=%r" % (sep(s1, w), sep(s2, w), len(s1.strip()), len(s2.strip()), inp[:20], mode[:50])


def residue(s, w):
    """捲動紀錄（含可見區）中寬度不符的純分隔線，以及模式列出現次數。"""
    rs = s.split("\n")
    bad = [l for l in rs if l.strip() and set(l.strip()) == {"─"} and len(l.strip()) != w]
    modes = [l for l in rs if re.search(r"(mode|permissions) on", l)]
    return len(bad), len(modes)


def run(i):
    tag = "r%02d" % i
    Q = {}
    c = Case(tag, answer=ans, env=ENV)
    put(c.proj + "/f.txt", "x\n")
    cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in c.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", BIN])
    with LOCK:
        c.tm("new-session", "-d", "-s", c.tag, "-x", str(W_START), "-y", str(H_START), "-c", c.proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
    out = {"ready": c.wait(PROMPT, 30)}
    c.key("QA-R01")
    time.sleep(2)
    c.tm("resize-window", "-t", c.tag, "-x", str(W_SMALL), "-y", str(H_SMALL))
    time.sleep(1)
    out["small"] = size(c)
    c.key("QUEUED-K1")                                   # 回合中送出：排隊
    c.tm("send-keys", "-t", c.tag, "-l", "DRAFT-KEEP")   # 草稿：不送出
    time.sleep(1)
    c.tm("resize-window", "-t", c.tag, "-x", str(W_BIG), "-y", str(H_BIG))
    time.sleep(3)
    out["big"] = size(c)
    mid = c.screen()
    out["mid"] = struct(rows_of(mid), W_BIG, True)
    out["mid_draft"] = "DRAFT-KEEP" in "\n".join(rows_of(mid)[-6:])
    c.wait("Q-END", 25)
    time.sleep(1.5)
    end = c.screen()
    out["end"] = struct(rows_of(end), W_BIG, False)
    out["end_draft"] = any(l.startswith("❯") and "DRAFT-KEEP" in l for l in rows_of(end)[-5:])
    out["queued"] = any("QUEUED-K1" in r["last"].strip().split("\n")[-1] for r in c.reqs)
    out["residue"] = residue(end, W_BIG)
    out["reqs"] = [one(r["last"], 60) for r in c.reqs]
    put(c.d + "/result.json", {k: v for k, v in out.items()})
    return out


def guard(i):
    try:
        return run(i)
    except Exception as e:
        return {"exc": repr(e)}


signal.signal(signal.SIGALRM, lambda *_: (check("0", False, "超過 300 秒仍未完成"), finish()))
signal.alarm(300)
RES = par([lambda i=i: guard(i) for i in range(1, N + 1)], 4)
exc = [r["exc"] for r in RES if "exc" in r]
good = [r for r in RES if "exc" not in r]
check("0-run", not exc and len(good) == N, "執行 %d 次；情境例外=%s" % (N, exc[:2]))

sized = all(r["small"] == "%dx%d" % (W_SMALL, H_SMALL) and r["big"] == "%dx%d" % (W_BIG, H_BIG) for r in good)
check("0-size", sized, "縮放確實發生：起始 %dx%d → 回合中 %dx%d → 放大 %dx%d；實測 %d 次，回報大小 %s" % (W_START, H_START, W_SMALL, H_SMALL, W_BIG, H_BIG, len(good), sorted({(r["small"], r["big"]) for r in good})))

n_mid = sum(1 for r in good if r["mid"][0])
check("2-A", good and n_mid == len(good), "回合中縮小後再放大到 100x30，工作中底部區最後 6 列結構（進度列／分隔線／❯／分隔線／狀態列／模式列）＋分隔線寬度=100：%d/%d 通過；失敗樣本：%s" % (
    n_mid, len(good), next((one(r["mid"][1], 220) for r in good if not r["mid"][0]), "無")))

n_end = sum(1 for r in good if r["end"][0])
check("2-B", good and n_end == len(good), "回合結束後底部區最後 5 列結構（分隔線／❯／分隔線／狀態列／模式列）＋分隔線寬度=100：%d/%d 通過；失敗樣本：%s" % (
    n_end, len(good), next((one(r["end"][1], 220) for r in good if not r["end"][0]), "無")))

n_res = sum(1 for r in good if r["residue"] == (0, 1))
check("2-C", good and n_res == len(good), "捲動紀錄沒有寬度不符的分隔線（0）、模式列只剩一列（1）：%d/%d 通過；失敗樣本 (寬度不符, 模式列數)=%s" % (
    n_res, len(good), next((str(r["residue"]) for r in good if r["residue"] != (0, 1)), "無")))

n_draft = sum(1 for r in good if r["mid_draft"] and r["end_draft"])
check("2-D", good and n_draft == len(good), "草稿（未送出）在回合中縮放後仍保留，回合結束後仍在輸入列：%d/%d 通過" % (n_draft, len(good)))

n_q = sum(1 for r in good if r["queued"])
check("2-E", good and n_q == len(good), "回合中排隊的訊息（QUEUED-K1）縮放後仍送到模型端點：%d/%d 通過；第一次請求 %s" % (n_q, len(good), good[0]["reqs"] if good else ""))

print("SKIP 2-F 修正前能重現：沙盒內沒有修正前的執行檔，本機不能 cargo build（cargo_gate 擋主樹與沙盒），本項未重現，也未對修正前版本做反向驗證。", flush=True)
print("SKIP 2-G 高負載下連續 50 次通過（d198_queue_edges::shrinking_below_the_threshold_keeps_everything）：沙盒不能執行 cargo test，須於 CI 或 cargo 環境執行；原始碼證據：rg -n 'fn shrinking_below_the_threshold_keeps_everything' oh-my-moda/crates/oh-my-moda-cli/tests/d198_queue_edges.rs 命中 165 行。", flush=True)
print("SKIP 2-H 另加不靠機率、能固定觸發先後順序的測試：原始碼證據：rg -n '^fn ' oh-my-moda/crates/oh-my-moda-cli/tests/d252_resize.rs 命中 during_a_turn、a_turn_that_started_too_small、as_the_turn_ends 等；是否為固定觸發屬程式邏輯，黑箱無法判定。", flush=True)
signal.alarm(0)
finish()
PY
