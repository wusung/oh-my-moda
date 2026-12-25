#!/usr/bin/env bash
# 驗收腳本 D-215（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-315-interactive-style.md；AC-315-13，FR-315-08、09）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 30 秒。
# 期待值依 REQ-315 原文寫死（⎿ 第一列為 "  ⎿  "、後續列縮排五格），不依版號切換。畫面以 tmux capture-pane 還原，顏色以 capture-pane -e 的 SGR 判定。
# 「第二個請求中的工具結果與改動前相同」無改動前的基準執行檔，本腳本不黑箱判定，驗收檔以原始碼證據記為 SKIP。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
export HOME="$SB/D-215-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-215 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from tool_render_lib import *      # T（假端點情境）、BASH、check、info、finish、put、ROOT、re、time、subprocess

TEE, IND = "  ⎿  ", " " * 5        # FR-315-09：第一列 "  ⎿  "，後續列縮排五格
OK, ERR = "78;186;101", "255;107;128"  # FR-315-08：成功色、錯誤色（capture-pane -e 的 38;2 前景色）
OUT = os.path.join(SB, "D-215-outside.txt")   # 工作目錄外的檔案（放在沙盒根目錄；路徑需短於 80 字元，否則 FR-200-01 的截斷規則會先生效）
put(OUT, "OUTSIDE-215\n")

def heads(L):
    return [i for i, x in enumerate(L) if re.match(r"● \w+\(", x)]

def block(L, i):
    out = []
    for x in L[i + 1:]:
        if not x.startswith(IND if out else TEE):
            break
        out.append(x)
    return out

def marker(esc, name):
    """capture-pane -e 輸出中，該工具標頭的 ● 前景色（SGR 字串）。"""
    for x in esc.splitlines():
        if "\x1b[1m%s\x1b[0m(" % name in x:
            m = re.search(r"38;2;(\d+;\d+;\d+)m(?:\x1b\[49m)?●", x)
            return m.group(1) if m else None
    return None

# 情境 A：依序 成功 Bash、失敗 Bash、Write 新檔、Read、Edit，外加讀工作目錄外的檔案
steps = [BASH("echo QA-OK"), BASH("echo QA-BAD >&2; exit 3"),
         ("write", {"path": "qa215.txt", "content": "one\ntwo\n"}), ("read", {"path": "qa215.txt"}),
         ("edit", {"path": "qa215.txt", "old_string": "one", "new_string": "ONE"}), ("read", {"path": OUT})]
c = T("d215", steps).go("--permission-mode", "bypassPermissions")
L = c.end(); S = "\n".join(L)
esc = c.tm("capture-pane", "-p", "-e", "-J", "-S", "-", "-t", c.tag)
H = heads(L)
hd = [L[i] for i in H]
want_hd = ["● Bash(echo QA-OK)", "● Bash(echo QA-BAD >&2; exit 3)", "● Write(qa215.txt)", "● Read(qa215.txt)", "● Update(qa215.txt)", "● Read(%s)" % OUT]

base_ok = bool(c.ready and c.done)
b = [block(L, i) for i in H]
def ok_block(k):
    return b[k] if H and len(b) > k else []

# 13-1 成功的 Bash：標頭與結果
r1 = base_ok and hd[:1] == want_hd[:1] and ok_block(0) == [TEE + "QA-OK"] and marker(esc, "Bash") == OK
check("13-1", r1, "成功 Bash：標頭 %s；結果區塊 %s；標記色 %s（應為 %s）" % (hd[:1], ok_block(0), marker(esc, "Bash"), OK))

# 13-2 失敗的 Bash：結果區塊與錯誤色（Bash 標頭只有 2 個，第二個是失敗的）
fb = [i for i in H if L[i] == want_hd[1]]
blk2 = block(L, fb[0]) if fb else []
r2 = base_ok and bool(fb) and len(blk2) >= 2 and blk2[0] == TEE + "stderr: QA-BAD" and blk2[1] == IND + "exit code: 3" and "\x1b[1mBash\x1b[0m(echo QA-BAD" in esc
check("13-2", r2, "失敗 Bash：區塊 %s；錯誤色所在標頭的顏色：%s" % (blk2, [x[:90] for x in esc.splitlines() if "QA-BAD >&2" in x][:1]))

# 13-3 Write 新檔：標頭 ● Write(相對路徑)，結果第一列 "  ⎿  "，後續列縮排五格
wi = [i for i in H if L[i] == want_hd[2]]
wb = block(L, wi[0]) if wi else []
r3 = base_ok and bool(wi) and len(wb) >= 3 and wb[0] == TEE + "Wrote 2 lines to qa215.txt" and all(x.startswith(IND) for x in wb[1:]) and any(re.search(r"1 one$", x) for x in wb) and marker(esc, "Write") == OK
check("13-3", r3, "Write：標頭 %s；區塊 %s" % (L[wi[0]] if wi else None, wb))

# 13-4 Read 與 Update（Edit 顯示為 Update）：標頭與結果；Edit 標頭不得出現
ri = [i for i in H if L[i] == want_hd[3]]
ui = [i for i in H if L[i] == want_hd[4]]
rb = block(L, ri[0]) if ri else []
ub = block(L, ui[0]) if ui else []
read_ok = bool(ri) and len(rb) == 2 and rb[0].startswith(TEE) and re.search(r"1\s+one$", rb[0]) and rb[1].startswith(IND) and re.search(r"2\s+two$", rb[1])
upd_ok = bool(ui) and ub[:1] == [TEE + "Added 1 line, removed 1 line"]
r4 = base_ok and read_ok and upd_ok and not re.search(r"● Edit\(", S)
check("13-4", bool(r4), "Read 區塊 %s；Update 區塊 %s；畫面含 ● Edit( 標頭=%s" % (rb, ub, bool(re.search(r"● Edit\(", S))))

# 13-5 工作目錄內的檔案顯示相對路徑；工作目錄外的檔案顯示絕對路徑
hdr_text = [x for x in L if x.startswith("● ")]
rel_ok = not any(c.proj in x for x in hdr_text) and "● Write(qa215.txt)" in hdr_text
abs_ok = ("● Read(%s)" % OUT) in hdr_text
check("13-5", rel_ok and abs_ok, "工作目錄內的標頭不含專案絕對路徑=%s；工作目錄外的 Read 標頭為絕對路徑=%s；實際標頭 %s" % (rel_ok, abs_ok, [x[:120] for x in hdr_text]))

# 13-6 畫面沒有 "success"
check("13-6", base_ok and '"success"' not in S, "畫面含 \"success\"=%s" % ('"success"' in S))

# 13-7 相鄰的工具呼叫之間空一列
gaps = [H[k] - 1 for k in range(1, len(H))]
check("13-7", base_ok and all(L[g].strip() == "" for g in gaps), "各標頭前一列是否為空列：%s" % [L[g].strip() == "" for g in gaps])

# 13-8 執行中標記為次要色（不是成功色或錯誤色）
sc = T("d215s", [BASH("sleep 6; echo QA-SLOW")]).go("--permission-mode", "bypassPermissions")
run_seen = sc.wait(r"● Bash\(sleep 6; echo QA-SLOW\)", 20) if sc.ready else False
time.sleep(0.5)
run_esc = sc.tm("capture-pane", "-p", "-e", "-J", "-S", "-", "-t", sc.tag)
run_mk = marker(run_esc, "Bash")
sc.end()
check("13-8", run_seen and run_mk is not None and run_mk not in (OK, ERR), "執行中標記色 %s（不得為 %s 或 %s）；標頭出現=%s" % (run_mk, OK, ERR, run_seen))

# 13-9 送給模型的工具結果與改動前相同：無改動前的基準執行檔，不黑箱判定（驗收檔以原始碼證據記為 SKIP）；此處只記錄觀察值
info("13-9", "觀察值（送給模型的 tool_result content）：%s" % [x["content"] for x in c.results])
print("SKIP 13-9 原始碼證據，未黑箱：改動前無基準執行檔；觀察值見上一行", flush=True)
finish()
PY
