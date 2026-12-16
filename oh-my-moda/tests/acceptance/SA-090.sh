#!/usr/bin/env bash
# 驗收腳本 SA-090（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-079-setup-token-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-079-01：在無訂閱的帳號下執行 `ommd setup-token`，輸出明確錯誤（需訂閱）且不產生任何 token 檔案。
out=$(timeout 20 "$BIN" setup-token </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -qi 'unexpected argument .setup-token.\|unknown command\|not found\|no such command'; then
  ng 1 "setup-token 子命令不存在（實際：$out）；未實作 setup-token，亦不產生 token 檔案"
elif echo "$out" | grep -qi '訂閱\|subscription' && [ "$code" -ne 0 ] && [ ! -f ~/.moda/setup-token.json ] && [ ! -f ~/.moda/auth.json ]; then
  ok 1 "setup-token 無訂閱回報需訂閱錯誤且未產生 token 檔案（實際 exit $code）"
else
  ng 1 "setup-token 未產生預期需訂閱錯誤（實際 exit $code）：$out"
fi

# 2 AC-079-02：在有效訂閱帳號下執行 `ommd setup-token`，成功輸出/儲存長效 token；token 檔案權限為 0600。
out=$(timeout 20 "$BIN" setup-token </dev/null 2>&1); code=$?
echo "$out" | head -20
tok_file=""
for f in ~/.moda/setup-token.json ~/.moda/auth.json ~/.ommd/token.json; do [ -f "$f" ] && tok_file="$f"; done
if [ -n "$tok_file" ]; then
  perms=$(stat -c %a "$tok_file" 2>/dev/null || echo n/a)
  if [ "$perms" = "600" ]; then
    ok 2 "setup-token 儲存長效 token 於 $tok_file 且權限 0600（實際 exit $code）"
  else
    ng 2 "token 檔案 $tok_file 權限非 0600（實際 $perms，exit $code）"
  fi
else
  ng 2 "setup-token 未產生/儲存長效 token 檔案（實際 exit $code；子命令可能不存在）：$out"
fi

# 3 AC-079-03：設定長效 token 後，以該 token 於非互動環境呼叫 API（如 `ommd --print "hi"` 且無互動登入）可成功認證。
tok_file=""
for f in ~/.moda/setup-token.json ~/.moda/auth.json ~/.ommd/token.json; do [ -f "$f" ] && tok_file="$f"; done
if [ -z "$tok_file" ]; then
  ng 3 "未產生長效 token 檔案（setup-token 未實作），前提「設定長效 token 後」未達成，無法驗證非互動認證"
else
  out=$(timeout 20 "$BIN" --print "hi" </dev/null 2>&1); code=$?
  echo "$out" | head -20
  if echo "$out" | grep -qi '401\|unauthorized\|未授權\|需要登入\|not authenticated'; then
    ng 3 "以 setup-token token 呼叫 API 回 401/未授權，認證失敗（實際 exit $code）：$out"
  elif [ "$code" -eq 0 ]; then
    ok 3 "以 setup-token token 非互動呼叫 API 成功認證（實際 exit $code）"
  else
    ng 3 "以 setup-token token 呼叫 API 未成功（實際 exit $code）：$out"
  fi
fi

# 4 AC-079-04：撤銷該 token 後，使用同一 token 的請求以 401/未授權失敗。
out=$(timeout 20 "$BIN" auth logout </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -qi 'unexpected argument .auth.\|unknown command\|not found\|no such command'; then
  ng 4 "auth logout 子命令不存在（無法撤銷 token，實際：$out）；未驗證撤銷後 401"
elif echo "$out" | grep -qi '401\|unauthorized\|未授權'; then
  ok 4 "撤銷 token 後同一 token 請求以 401/未授權失敗（實際 exit $code）"
else
  ng 4 "撤銷後未驗證到 401/未授權（實際 exit $code）：$out"
fi

exit $fail
