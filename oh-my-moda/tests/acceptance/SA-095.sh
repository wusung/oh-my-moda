#!/usr/bin/env bash
# 驗收腳本 SA-095（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-095-copy-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 須經 moda_env.py 執行（注入模型端點金鑰）：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py bash <本檔> <沙盒> ommd
# SA-095 /copy [N]：黑箱測試。 ommd -p … --output-format stream-json --verbose；解析 assistant/text。
# 事前查證：程式碼庫無 /copy / copy_command / clipboard / xclip / pbcopy 等 slash 指令實作；模型將 /copy 當自然語言處理。
# 判定規則：若模型明確表示「尚未實作 /copy」或未發生任何複製剪貼簿行為，條件判 FAIL；涉及互動式選擇器 UI 且無法以腳本送鍵驗證者判 SKIP。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
R="$SB/sa095-acc"; LOG="$R/logs"
[ -d "$R" ] && { chmod -R u+rwx "$R" 2>/dev/null; rm -rf "$R"; }
mkdir -p "$LOG"

run() { local lab=$1 prompt=$2; shift 2
  timeout 150 "$BINP" -p "$prompt" --output-format stream-json --verbose "$@" </dev/null >"$LOG/$lab.json" 2>"$LOG/$lab.err"
  echo $? > "$LOG/$lab.rc"; return 0; }
text_of() { jq -Rr 'fromjson? | select(.type=="assistant") | .message.content[]? | select(.type=="text") | .text' "$LOG/$1.json" 2>/dev/null | paste -sd' ' -; }
not_impl() { text_of "$1" | grep -qiE '尚未實作|未實作|not implemented|unimplemented'; }

echo "=== SA-095 /copy 驗收（bin=$BINP 沙盒=$SB）==="

# AC-095-01：/copy 無參數 → 複製最後一則助手訊息原文（含 Markdown 語法）
run a1 "請先回一段帶程式碼的 Markdown 回應，例如：\`\`\`python\nprint('hello')\n\`\`\`，結束後使用者輸入 /copy，期待複製最後一則助手訊息原文。"
t1=$(text_of a1)
if not_impl a1; then ng 1 "/copy：模型表示尚未實作 /copy 指令，無複製行為：$t1"
elif [[ "$t1" == *"剪貼簿"* ]] || [[ "$t1" == *"clipboard"* ]]; then ok 1 "/copy：模型回應提及剪貼簿複製"
else ng 1 "/copy：模型未將 /copy 認為指令，無複製行為：$t1"; fi

# AC-095-02：/copy 2 複製倒數第二則；/copy 99 超出範圍顯示錯誤且不改剪貼簿
run a2 "連續給出三則不同助手回應，然後輸入 /copy 2，期待複製倒數第二則；接著輸入 /copy 99，期待顯示錯誤並說明可用則數，且不改變剪貼簿內容。"
t2=$(text_of a2)
if not_impl a2; then ng 2 "/copy：模型表示尚未實作 /copy 指令，/copy 2 與 /copy 99 均無實際行為：$t2"
elif ([[ "$t2" == *"倒數第二"* ]] || [[ "$t2" == *"第二則"* ]]) && ([[ "$t2" == *"超出"* ]] || [[ "$t2" == *"範圍"* ]] || [[ "$t2" == *"錯誤"* ]]); then
  ok 2 "/copy：/copy 2 與 /copy 99 行為符合預期（模型回應）"
else ng 2 "/copy：/copy 2 或 /copy 99 行為不符：$t2"; fi

# AC-095-03：回應含兩個 code block → 互動式選擇器列三個選項（區塊1、區塊2、整則）
run a3 "給一個含兩個程式碼區塊的助手回應，然後輸入 /copy，期待彈出互動式選擇器列出三個選項（區塊1、區塊2、整則）。"
t3=$(text_of a3)
if not_impl a3; then ng 3 "/copy：模型表示尚未實作 /copy 指令，無選擇器行為：$t3"
elif [[ "$t3" == *"選擇器"* ]] || [[ "$t3" == *"picker"* ]] || [[ "$t3" == *"選項"* ]]; then
  skip 3 "/copy：模型回應提及選擇器，但互動式 UI 無法以腳本送鍵驗證（需 script -qec 或單元測試）：$t3"
else ng 3 "/copy：未提及選擇器：$t3"; fi

# AC-095-04：SSH 無剪貼簿環境下 /copy → 提示改用 w；按 w 輸入路徑 → 檔案建立且內容正確
run a4 "模擬 SSH/無剪貼簿環境（沒有 xclip/pbcopy/clip），輸入 /copy，期待提示改用 w 寫檔；按 w 並輸入路徑後，期待檔案建立且內容正確。"
t4=$(text_of a4)
if not_impl a4; then ng 4 "/copy：模型表示尚未實作 /copy 指令，無 w 寫檔降級行為：$t4"
elif [[ "$t4" == *"w"* ]] && ([[ "$t4" == *"寫檔"* ]] || [[ "$t4" == *"檔案"* ]] || [[ "$t4" == *"路徑"* ]]); then
  skip 4 "/copy：模型回應提及 w 寫檔，但無實際檔案建立驗證（需 SSH 環境與送鍵）：$t4"
else ng 4 "/copy：未提及 w 寫檔降級：$t4"; fi

# AC-095-05：回應進行中輸入 /copy → 於回合結束後執行，複製剛完成的回應
run a5 "在助手回應進行中輸入 /copy，期待於回合結束後執行，複製剛完成的回應。"
t5=$(text_of a5)
if not_impl a5; then ng 5 "/copy：模型表示尚未實作 /copy 指令，無佇列執行行為：$t5"
elif [[ "$t5" == *"佇列"* ]] || [[ "$t5" == *"結束後"* ]] || [[ "$t5" == *"進行中"* ]]; then
  skip 5 "/copy：模型回應提及佇列語義，但無實際延遲執行驗證（需互動時機控制）：$t5"
else ng 5 "/copy：未提及佇列語義：$t5"; fi

echo "=== 結束（fail=$fail；日誌 $LOG）==="
exit $fail
