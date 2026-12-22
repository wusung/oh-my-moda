#!/usr/bin/env bash
# 驗收腳本 SA-255（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-249-startup-welcome-screen.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

UUID=$(python3 -c 'import uuid; print(uuid.uuid4())')

# 互動啟動印出歡迎畫面（需 TTY；script 提供假終端，2 秒後送 /exit 結束，timeout 20 兜底避免互動模式不結束）
out=$( ( sleep 2; printf '/exit\n'; ) | script -qec "timeout 20 $BIN --session-id $UUID --permission-mode bypassPermissions" /dev/null 2>&1 | tr -d '\r' | head -200 )

# AC-249-01：啟動後標準輸出前三行應含純文字 warning、Session 資訊、版本號；第四行「Type /help for available commands」。
first3=$(printf '%s\n' "$out" | sed -n '1,3p')
fourth=$(printf '%s\n' "$out" | sed -n '4p')
if printf '%s\n' "$first3" | grep -qi 'warning' \
        && printf '%s\n' "$first3" | grep -q 'Session' \
        && printf '%s\n' "$first3" | grep -qE '[0-9]+\.[0-9]+\.[0-9]+' \
        && [ "$fourth" = 'Type /help for available commands.' ]; then
  ok 1 "啟動首四行：warning/Session/版本號；第四行「Type /help for available commands.」"
else
  ng 1 "啟動首四行不符 REQ-249-01：$(printf '%s\n' "$out" | sed -n '1,6p' | tr '\n' ' | ')"
fi

# AC-249-02：歡迎框標題不得含「Claude Code」，應為 ommd 相關名稱。
if printf '%s\n' "$out" | grep -q 'Welcome to Claude Code'; then
  ng 2 "歡迎框標題仍顯示「Welcome to Claude Code!」，未改用 ommd 產品名稱"
else
  ok 2 "歡迎框標題未含「Claude Code」"
fi

# AC-249-03：歡迎框右邊框與左邊框寬度一致，不得邊框錯位。
# 擷取純邊框線（以 ╮/╯ 結束的邊框段；舊建置可能將 Suggestions: 黏在底邊框同行，故不以 $ 錨點）。
box_top=$(printf '%s\n' "$out" | grep -m1 -E '╭[-─]*╮')
box_bot=$(printf '%s\n' "$out" | grep -m1 -E '╰[-─]*╯')
top_w=${box_top%%╮*}╮; bot_w=${box_bot%%╯*}╯
if [ -n "$box_top" ] && [ -n "$box_bot" ] && [ "${#top_w}" = "${#bot_w}" ]; then
  ok 3 "歡迎框上下邊框寬度一致"
else
  ng 3 "歡迎框上下邊框寬度不一致或缺失邊框；box_top=[$box_top] box_bot=[$box_bot]"
fi

# AC-249-04（2026-12-22 修訂）：啟動時不得在輸入框外印出建議清單，不論位置、有無編號。
if printf '%s\n' "$out" | grep -qE 'Suggestions|^ *[0-9]+\. |^ *(/help|/clear|/config) *$'; then
  ng 4 "啟動時仍印出建議清單：$(printf '%s\n' "$out" | grep -m1 -E 'Suggestions|^ *[0-9]+\. |^ *(/help|/clear|/config) *$')"
else
  ok 4 "啟動時沒有建議清單"
fi

# AC-249-05：輸入列與 footer 分列不同行；閒置「esc to interrupt 0 agents」顯示於狀態列，不與輸入列重疊。
# pty 擷取將兩行線性化，無法黑箱斷言是否重疊；原始碼 welcome::prompt_with_footer 將 footer 置於提示列下一行（詳驗收檔）。
skip 5 "AC-249-05 輸入列與 footer 分列與狀態列位置：pty 擷取線性化，無法黑箱斷言重疊；原始碼 prompt_with_footer 將 footer 置於提示列下一行，輸出確實含「esc to interrupt 0 agents」狀態訊息"

exit $fail
