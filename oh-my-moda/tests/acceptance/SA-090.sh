#!/usr/bin/env bash
# 驗收腳本 SA-090（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-079-setup-token-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-20 改版：HOME 隔離到沙盒內 .sa090-home（舊版讀真實 ~/.moda、~/.ommd，受沙盒外檔案影響且 auth logout 會刪真實憑證）；
# ommd 的訂閱來源為環境變數 OMMD_CLAUDE_SUBSCRIPTION_ACTIVE（setup_token.rs subscription_active()），#2~#4 以 =1 模擬有效訂閱。
# 不印出 token 值（只印長度）；#3/#4 移除 moda_env 注入的 OMMD_AUTH_TOKEN，確保請求只帶 setup-token。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

H="$SB/.sa090-home"; rm -rf "$H"; mkdir -p "$H"; export HOME="$H"
TOKF="$H/.ommd/token.json"; ERRF="$SB/.sa090-err"
mask() { if [ -n "${tok:-}" ]; then sed "s/$tok/<TOKEN>/g"; else cat; fi; }
tok=""

# 1 AC-079-01：在無訂閱的帳號下執行 `ommd setup-token`，輸出明確錯誤（需訂閱）且不產生任何 token 檔案。
out=$(env -u OMMD_CLAUDE_SUBSCRIPTION_ACTIVE timeout 20 "$BIN" setup-token </dev/null 2>&1); code=$?
nfiles=$(find "$H" -type f | wc -l)
echo "$out" | head -5
if [ "$code" -ne 0 ] && grep -qi 'subscription\|訂閱' <<<"$out" && [ "$nfiles" -eq 0 ]; then
  ok 1 "無訂閱：exit $code，回報需訂閱，HOME 內檔案數 $nfiles"
else
  ng 1 "無訂閱：exit $code，HOME 內檔案數 $nfiles，輸出：$out"
fi

# 2 AC-079-02：在有效訂閱帳號下執行 `ommd setup-token`，成功輸出/儲存長效 token；token 檔案權限為 0600。
tok=$(OMMD_CLAUDE_SUBSCRIPTION_ACTIVE=1 timeout 20 "$BIN" setup-token </dev/null 2>"$ERRF"); code=$?
tok=$(tr -d '\n' <<<"$tok"); err=$(cat "$ERRF" 2>/dev/null); rm -f "$ERRF"
perms=$(stat -c %a "$TOKF" 2>/dev/null || echo none)
ftok=$(jq -r '.token // empty' "$TOKF" 2>/dev/null)
echo "exit=$code stdout_len=${#tok} file=$TOKF perms=$perms stderr=$(mask <<<"$err" | head -3)"
if [ "$code" -eq 0 ] && [[ "$tok" =~ ^[0-9a-f]{64}$ ]] && [ "$perms" = "600" ] && [ "$ftok" = "$tok" ]; then
  ok 2 "模擬訂閱（OMMD_CLAUDE_SUBSCRIPTION_ACTIVE=1）：exit 0，stdout 輸出 64 hex token，存於 ~/.ommd/token.json 權限 0600，內容與輸出一致"
else
  ng 2 "模擬訂閱：exit $code，token 長度 ${#tok}，檔案權限 $perms，檔內 token 一致=$([ -n "$tok" ] && [ "$ftok" = "$tok" ] && echo y || echo n)"
fi

# 3 AC-079-03：設定長效 token 後，以該 token 於非互動環境呼叫 API（如 `ommd --print "hi"` 且無互動登入）可成功認證。
ok3=0
if [ ! -f "$TOKF" ]; then
  ng 3 "無 token 檔，前提「設定長效 token 後」未達成"
else
  out=$(env -u OMMD_AUTH_TOKEN -u OMMD_API_KEY timeout 60 "$BIN" -p "hi" </dev/null 2>&1); code=$?; out=$(mask <<<"$out")
  echo "$out" | head -8
  if [ "$code" -eq 0 ] && ! grep -qi 'HTTP 4[0-9][0-9]\|unauthorized\|未授權\|no API key' <<<"$out"; then
    ok 3 "僅帶 setup-token 非互動呼叫 API 成功（exit 0）"; ok3=1
  else
    ng 3 "僅帶 setup-token 非互動呼叫 API 未成功認證（exit $code）：$(grep -m1 -i 'HTTP\|error\|key' <<<"$out")"
  fi
fi

# 4 AC-079-04：撤銷該 token 後，使用同一 token 的請求以 401/未授權失敗。
out=$(timeout 20 "$BIN" auth logout </dev/null 2>&1); code=$?
echo "logout exit=$code: $out"
gone=$([ -f "$TOKF" ] && echo n || echo y)
echo "token 檔已移除=$gone"
if [ -z "$tok" ]; then
  ng 4 "無 token 可撤銷（#2 未產生 token）"
else
  out=$(env -u OMMD_AUTH_TOKEN OMMD_API_KEY="$tok" timeout 60 "$BIN" -p "hi" </dev/null 2>&1); code=$?; out=$(mask <<<"$out")
  echo "$out" | head -8
  is401=$(grep -qi 'HTTP 401\|unauthorized\|未授權' <<<"$out" && echo y || echo n)
  if [ "$gone" = y ] && [ "$is401" = y ] && [ "$ok3" -eq 1 ]; then
    ok 4 "auth logout 撤銷後同一 token 請求以 401/未授權失敗（撤銷前可認證）"
  else
    ng 4 "撤銷後：token 檔移除=$gone，同一 token 請求 exit $code、401/未授權=$is401、撤銷前可認證=$([ $ok3 -eq 1 ] && echo y || echo n)：$(grep -m1 -i 'HTTP\|error\|key' <<<"$out")"
  fi
fi

exit $fail
