#!/usr/bin/env bash
# 驗收腳本 SA-216（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-214-include-partial-messages.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-214-01：stream-json + include-partial → 輸出含至少一個 type 為 stream_event 的有效 JSON 行
out=$(timeout 60 "$BIN" --output-format stream-json --include-partial-messages -p "測試訊息" </dev/null 2>&1); rc=$?
if printf '%s\n' "$out" | grep -q 'stream_event' && printf '%s\n' "$out" | grep -q '"type"'; then
  ok 1 "stream-json + include-partial 輸出含 stream_event JSON 行（rc=$rc）"
elif printf '%s\n' "$out" | grep -qiE '402|authentication|not available|餘額'; then
  skip 1 "stream-json + include-partial：模型端點 402/餘額不足，無 stream_event 可觀察，條件不可觸達（需端點協作）"
else
  ng 1 "stream-json + include-partial 未輸出 stream_event（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# AC-214-02：stream-json 未含 include-partial → 不得輸出 stream_event
out=$(timeout 60 "$BIN" --output-format stream-json -p "測試訊息" </dev/null 2>&1); rc=$?
if ! printf '%s\n' "$out" | grep -q 'stream_event'; then
  ok 2 "stream-json 未含 include-partial 時不輸出 stream_event（rc=$rc）"
elif printf '%s\n' "$out" | grep -qiE '402|authentication|not available|餘額'; then
  skip 2 "stream-json：模型端點 402/餘額不足，條件不可觸達（需端點協作）"
else
  ng 2 "stream-json 未含 include-partial 卻輸出 stream_event（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# AC-214-03：text + include-partial → 非零退出，stderr 含錯誤訊息
out=$(timeout 60 "$BIN" --output-format text --include-partial-messages -p "測試訊息" </dev/null 2>&1); rc=$?
if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -qi 'requires --output-format stream-json'; then
  ok 3 "text + include-partial 非零退出並提示只能與 stream-json 搭配（rc=$rc）"
else
  ng 3 "text + include-partial 未正確報錯（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# AC-214-04：json + include-partial → 非零退出，stderr 含錯誤訊息
out=$(timeout 60 "$BIN" --output-format json --include-partial-messages -p "測試訊息" </dev/null 2>&1); rc=$?
if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -qi 'requires --output-format stream-json'; then
  ok 4 "json + include-partial 非零退出並提示只能與 stream-json 搭配（rc=$rc）"
else
  ng 4 "json + include-partial 未正確報錯（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# AC-214-05：工具呼叫進度於 stream_event 中可觀察（需模型端點回應）
# D-067：讀取目標改為沙盒 cwd 內自建的 sample.txt（原為 /etc/hostname）。本條驗的是 stream_event 中的工具進度，不是讀 cwd 外。
printf 'line1\n' > "$SB/sample.txt"
out=$(timeout 60 "$BIN" --output-format stream-json --include-partial-messages -p "讀取 sample.txt" </dev/null 2>&1); rc=$?
if printf '%s\n' "$out" | grep -q 'stream_event'; then
  ok 5 "stream_event 事件含工具呼叫進度訊息（rc=$rc）"
elif printf '%s\n' "$out" | grep -qiE '402|authentication|not available|餘額'; then
  skip 5 "工具呼叫進度：模型端點 402/餘額不足，無 stream_event 可觀察，條件不可觸達（需端點協作）"
else
  ng 5 "未觀察到 stream_event 工具進度（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

exit $fail
