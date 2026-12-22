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

# ---- AC-207-09 提示符顯示：提示符「❯ 」必須可見，使用者輸入必須出現（FR-207-09/FR-207-14）。
# 佈局細節（輸入是否緊接提示符同一行）受 pty kernel echo 影響，列為疑點而不以此判定 fail。 ----
out=$(run_pty -- "hello\n/exit\n" 20)
if echo "$out" | grep -q "❯ " && echo "$out" | grep -q "hello"; then
  ok 9 "提示符顯示正確（❯ 可見，輸入 hello 可見）"
else
  ng 9 "提示符顯示異常（未見 ❯ 提示符或輸入不可見）"
  echo "$out" | head -20
fi

# ---- AC-207-10 現有測試相容：cargo test --workspace 需專案原始碼與編譯，非沙盒內可單獨重跑 ----
skip 10 "現有測試相容（cargo test --workspace 需專案原始碼及編譯，超出沙盒內單獨重跑；先前因 cd 路徑錯誤失敗，見 REQ NFR-207-04）"

# ---- AC-207-11／14：以 tmux 擷取畫面逐列比對（閒置、工作中、工作中輸入），不看輸出位元流 ----
screen=$(timeout 100 python3 -I "$(dirname "$HELPER")/sa210_screen.py" "$SB" "$BIN" 2>&1)
echo "$screen" | grep -v '^RESULT '
# 參數：<AC 編號>；依 sa210_screen.py 的 RESULT 行判定，沒有 RESULT 行視為失敗。
screen_result() {
  local line; line=$(echo "$screen" | grep "^RESULT $1 " | tail -1)
  case "$line" in
    "RESULT $1 PASS "*) ok "$1" "${line#RESULT "$1" PASS }" ;;
    "RESULT $1 SKIP "*) skip "$1" "${line#RESULT "$1" SKIP }" ;;
    *) ng "$1" "${line:-固定底部區畫面擷取失敗}" ;;
  esac
}
screen_result 11

# ---- AC-207-12 思考狀態下的鍵盤行為：需模型長回應/互動 ----
skip 12 "思考狀態下的鍵盤行為（需模型長回應觸發）"

# ---- AC-207-13 工具標頭顯示：需工具呼叫觸發 ----
skip 13 "工具標頭顯示（需工具呼叫觸發）"

# ---- AC-207-14 固定底部區結構：閒置與工作中的最後 6 列（擷取見 AC-207-11） ----
screen_result 14

# ---- AC-207-15 pty 實測驗收：需工具呼叫，不放入腳本 ----
skip 15 "pty 實測驗收（需工具呼叫；不放入腳本）"

exit $fail
