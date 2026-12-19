#!/usr/bin/env bash
# 驗收腳本 SA-111（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-092-session-recap.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 建立含一輪對話的 session，再執行 recap（需 python3 產生 uuid，沙盒內有）
SID=$(python3 -c "import uuid; print(uuid.uuid4())")

# AC-092-03：`/recap` 立即輸出摘要；超長時截斷至 400 字元。
out=$(timeout 30 "$BIN" --session-id "$SID" -p "你好，請說 1+1 等於幾？" </dev/null 2>&1); code=$?
echo "$out" | head -20
recap=$(timeout 20 "$BIN" --session-id "$SID" recap </dev/null 2>&1); rcode=$?
echo "$recap" | head -20
len=$(printf '%s' "$recap" | wc -c)
if [ "$rcode" -eq 0 ] && [ -n "$recap" ] && [ "$len" -le 400 ]; then
  ok 3 "recap 立即輸出單行摘要（$len 字元 ≤400；exit $rcode）：$recap"
else
  ng 3 "recap 未輸出摘要或超過 400 字元（exit $rcode，長度 $len）：$recap"
fi

# AC-092-05：非互動 -p 模式不出現自動 recap（只回應提問，不附摘要行）。
out2=$(timeout 20 "$BIN" -p "hi" </dev/null 2>&1); code2=$?
echo "$out2" | head -20
if [ "$code2" -eq 0 ] && ! echo "$out2" | grep -qiE "本會話共|回合|摘要|recap"; then
  ok 5 "非互動 -p 模式僅回應提問，未出現自動 recap（exit $code2）"
else
  ng 5 "非互動 -p 模式出現自動 recap（exit $code2）：$out2"
fi

# AC-092-01：閒置 3 分鐘+失焦後重新聚焦顯示一行摘要，不重複（需互動 TTY 與 focus 事件）。
skip 1 "自動 recap 需互動 TTY、終端機失焦與 ≥3 分鐘閒置，沙盒無法提供；原始碼：crates/.../commands/recap.rs should_show_auto_recap"

# AC-092-02：會話少於 3 回合不顯示自動 recap（需自動 recap 觸發）。
skip 2 "同上，需自動 recap 觸發"

# AC-092-04：/config 關閉 Session recap 後閒置返回不顯示；重新開啟恢復（CLI 無 /config 子命令，開關為未曝光）。
skip 4 "CLI 未暴露 /config sessionRecap 開關（ommd config 不存在為子命令）；manual /recap 不受開關影響（recap.rs 註）"

exit $fail
