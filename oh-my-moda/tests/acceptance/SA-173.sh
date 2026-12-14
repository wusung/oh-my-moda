#!/usr/bin/env bash
# 驗收腳本 SA-173（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-173-disable-auto-bypass-modes.md；已合入 main，PR #109）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-173-08（向後相容）：未設閘門鍵，啟動輸出與現行無差異（--version 無新警告）
out=$(timeout 10 "$BIN" --settings sa173-test/empty.json --version </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -q '0.6.0-rc.2' && ! printf '%s\n' "$out" | grep -qi 'permission-mode-gate'; then
  ok 8 "未設閘門時無新 warning（--version 正常，無 permission-mode-gate）"
else
  ng 8 "未設閘門時有新 warning 或版本異常（rc=$rc）"
  printf '%s\n' "$out" | head -10
fi

# --settings 旗標被接受（非 exit 2）：含閘門鍵的 settings 檔案
out=$(timeout 10 "$BIN" --settings sa173-test/bypass-disable.json --version </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -q '0.6.0-rc.2'; then
  ok 1b "--settings 含 disableBypassPermissionsMode 被接受（rc=0）"
else
  ng 1b "--settings 含閘門鍵未被接受（rc=$rc）"
  printf '%s\n' "$out" | head -10
fi

# 以下條件需模型端點或單元測試（effective mode、閘門警告行、/permissions 等），本環境模型端點不可用
skip 1 "AC-173-01 bypass 閘門基本：effective mode=Manual＋stderr permission-mode-gate：需模型端點驗證工具呼叫被拒，條件不可觸達"
skip 2 "AC-173-02 跨層 any-true-wins：需 managed 層與 file 層設定＋模型驗證，條件不可觸達"
skip 3 "AC-173-03 auto 閘門：需模型端點驗證 effective mode=Manual，條件不可觸達"
skip 4 "AC-173-04 閘門獨立：需模型端點驗證，條件不可觸達"
skip 5 "AC-173-05 歧義值 fail-closed：需載入各種歧義值設定＋模型驗證，條件不可觸達"
skip 6 "AC-173-06 deny 不變：需 deny 規則＋模型端點，條件不可觸達"
skip 7 "AC-173-07 零新增請求：需 mock transport 計數，條件不可觸達"
skip 9 "AC-173-09 警告管道：需模型端點輸出 json 並檢查 stderr，條件不可觸達"
skip 10 "AC-173-10 /permissions 可見性：需互動 session，條件不可觸達"
skip 11 "AC-173-11 mode 入口封鎖：需 /permission-mode 或模型端點，條件不可觸達"
skip 12 "AC-173-12 fail-closed 疊加：需 settings 解析失敗情境，條件不可觸達"
skip 13 "AC-173-13 prompts=auto 納入閘門：需模型端點，條件不可觸達"

exit $fail
