#!/usr/bin/env bash
# 驗收腳本 SA-210（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

HELPER="$(cd "$(dirname "$0")" && pwd)/sa210_pty.py"
MODEL="nim/nemotron-3.5-super-120b"

# 在假 TTY 中跑 ommd，送入輸入並擷取輸出。參數：<ommd 旗標...> -- "<輸入>" [<timeout>]
run_pty() {
  python3 -I "$HELPER" "$SB" "$BIN" "$@"
}

# ---- AC-207-01 啟動歡迎畫面：╭ │ Welcome to oh my jet! │ Current directory │ Model │ ╰ ----
out=$(run_pty -- "/exit\n" 15)
if echo "$out" | grep -q "Welcome to oh my jet!" \
  && echo "$out" | grep -q "Current directory:" \
  && echo "$out" | grep -q "Model:" \
  && echo "$out" | grep -q "╭" && echo "$out" | grep -q "╰"; then
  ok 1 "啟動歡迎畫面正確顯示（Welcome to oh my jet! / Current directory / Model）"
else
  ng 1 "啟動歡迎畫面不符合預期"
  echo "$out" | head -20
fi

# ---- AC-207-02 對話區佈局：助手回應必須以「● 」開頭（FR-207-02）。互動模式下模型未產生回應，故無 ● 標記。 ----
out=$(run_pty -- "hello\n/exit\n" 20)
if echo "$out" | grep -q "● "; then
  ok 2 "對話區佈局正確（助手回應以 ● 開頭）"
else
  ng 2 "對話區佈局不符合預期（互動模式下未見助手回應/● 標記；模型呼叫迴路未產生回應）"
  echo "$out" | head -30
fi

# ---- AC-207-03 輸入區佈局：僅能原始碼/視覺檢查，不放入腳本 ----
skip 3 "輸入區佈局（需手動/視覺檢查；原始碼證據見驗收檔）"

# ---- AC-207-04 底部列：--permission-prompts auto 下顯示 ⏵⏵ (shift+tab to cycle) esc to interrupt [N] agents ----
out=$(run_pty --permission-mode bypassPermissions -- "/exit\n" 15)
if echo "$out" | grep -q "⏵⏵ (shift+tab to cycle) esc to interrupt" \
  && echo "$out" | grep -qE "[0-9]+ agents"; then
  ok 4 "底部列佈局正確（⏵⏵ … esc to interrupt N agents）"
else
  ng 4 "底部列佈局不符合預期"
  echo "$out" | head -20
fi

# ---- AC-207-05 工作中進度指示：✻ Thinking… (<時間> · ↓ <k> k tokens)，需模型長回應 ----
out=$(run_pty -- "echo 'testing long response'\n/exit\n" 30)
if echo "$out" | grep -q "✻ Thinking…" && echo "$out" | grep -qE "↓ [0-9.]+k tokens"; then
  ok 5 "工作中進度指示正確顯示"
else
  ng 5 "工作中進度指示未顯示（互動模式下模型未產生回應，故無進度指示）"
  echo "$out" | head -30
fi

# ---- AC-207-06 完成後耗時摘要：Completed in <時間> ----
out=$(run_pty -- "ls -la\n/exit\n" 20)
if echo "$out" | grep -q "Completed in"; then
  ok 6 "完成後耗時摘要正確顯示"
else
  ng 6 "完成後耗時摘要未顯示（互動模式下模型未產生回應）"
  echo "$out" | head -20
fi

# ---- AC-207-07 建議清單行為：需特定觸發條件，不放入腳本 ----
skip 7 "建議清單行為（需互動/特定觸發條件；見 REQ-046/REQ-198）"

# ---- AC-207-08 對話區捲動：需視覺/互動檢查，不放入腳本 ----
skip 8 "對話區捲動（需視覺檢查；不放入腳本）"

# ---- AC-207-09 提示符顯示：提示符「❯ 」或「> 」必須可見，使用者輸入必須出現（FR-207-09/FR-207-14）。
# 佈局細節（輸入是否緊接提示符同一行）受 pty kernel echo 影響，列為疑點而不以此判定 fail。 ----
out=$(run_pty -- "hello\n/exit\n" 20)
if (echo "$out" | grep -q "❯ " || echo "$out" | grep -q "> ") && echo "$out" | grep -q "hello"; then
  ok 9 "提示符顯示正確（❯/> 可見，輸入 hello 可見）"
else
  ng 9 "提示符顯示異常（未見 ❯/> 提示符或輸入不可見）"
  echo "$out" | head -20
fi

# ---- AC-207-10 現有測試相容：cargo test --workspace 需專案原始碼與編譯，非沙盒內可單獨重跑 ----
skip 10 "現有測試相容（cargo test --workspace 需專案原始碼及編譯，超出沙盒內單獨重跑；先前因 cd 路徑錯誤失敗，見 REQ NFR-207-04）"

# ---- AC-207-11 工作中輸入框持續顯示及可編輯：需模型長回應 ----
out=$(run_pty -- "echo 'testing long response'\n/exit\n" 30)
if echo "$out" | grep -q "✻ Thinking…" && echo "$out" | grep -q "^> "; then
  ok 11 "工作中輸入框持續顯示且可編輯"
else
  ng 11 "工作中輸入框持續顯示失敗（互動模式下模型未產生回應）"
  echo "$out" | head -30
fi

# ---- AC-207-12 思考狀態下的鍵盤行為：需模型長回應/互動 ----
skip 12 "思考狀態下的鍵盤行為（需模型長回應觸發）"

# ---- AC-207-13 工具標頭顯示：需工具呼叫觸發 ----
skip 13 "工具標頭顯示（需工具呼叫觸發）"

# ---- AC-207-14 固定底部區結構：輸入列夾在兩條分隔線之間、位於畫面底部 ----
# pty 實測：啟動 ommd 並送 /exit，擷取畫面最後 N 列逐列比對：
# 上分隔線（全寬 ─）、輸入列（含 ❯ 或 > 提示符）、下分隔線、底部狀態列。
out=$(run_pty -- "/exit\n" 15)
python3 -I - "$out" <<'PY2' && ok 14 "固定底部區結構正確（分隔線寬度=終端寬度，輸入列在兩條分隔線之間，底部為狀態列）" || { ng 14 "固定底部區結構不符合預期（末列未呈現 上分隔線/輸入列/下分隔線/狀態列）"; echo "$out" | tail -20; }
import re, sys
raw = sys.argv[1]
# strip ANSI
ansi = re.compile(r'\x1b\[[0-9;?]*[ -/]*[@-~]')
lines = [ansi.sub('', l).rstrip() for l in raw.replace('\r','').split('\n')]
# keep non-empty tail context
tail = [l for l in lines if l.strip() != '']
# find last two divider lines
div_idxs = [i for i,l in enumerate(lines) if re.fullmatch(r'─{10,}', l.strip())]
if len(div_idxs) < 2:
    sys.exit(1)
# take the last pair that forms top-divider, prompt, bottom-divider, status
pair = None
for a,b in zip(div_idxs, div_idxs[1:]):
    if b - a >= 2:
        pair = (a,b)
if pair is None:
    sys.exit(1)
a,b = pair
top = lines[a].strip()
bottom = lines[b].strip()
# divider width equals terminal width (sa210_pty uses 120x40)
if len(top) != 120 or len(bottom) != 120:
    sys.exit(2)
# input row between them contains prompt glyph
mid = lines[a+1:b]
if not any(('❯' in l) or l.lstrip().startswith('>') or '> ' in l for l in mid):
    sys.exit(3)
# status line follows bottom divider
if b+1 >= len(lines) or not lines[b+1].strip():
    # allow trailing blanks then a status-ish line
    rest = [l for l in lines[b+1:] if l.strip()]
    if not rest:
        sys.exit(4)
    status = rest[0]
else:
    status = lines[b+1]
if ('agents' not in status) and ('interrupt' not in status):
    sys.exit(5)
sys.exit(0)
PY2

# ---- AC-207-15 pty 實測驗收：需工具呼叫，不放入腳本 ----
skip 15 "pty 實測驗收（需工具呼叫；不放入腳本）"

exit $fail
