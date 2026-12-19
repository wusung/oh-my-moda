#!/usr/bin/env bash
# 驗收腳本 SA-221（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-221-auth-methods.md，第一階段 M0/M1/M2）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 安全：不讀不印任何金鑰；金鑰值 K 由啟動環境/腳本匯入，qa 不得自行讀取金鑰檔。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 獨立 HOME（避免污染使用者 ~/.ommd 與 ~/.claude），結束時清理。
H="$SB/.home"; rm -rf "$H"; mkdir -p "$H"; export HOME="$H"; trap 'rm -rf "$H"' EXIT
CRED="$HOME/.ommd/.credentials.json"

# AC-221-01（不退化）：只設 OMMD_API_KEY、無憑證庫 → loggedIn:true / activeProvider:moda / method:api-key / source:env:OMMD_API_KEY。
# 需啟動環境匯出 OMMD_API_KEY（qa 不得自行讀取金鑰檔）；未提供時 skip。
if [ -z "${OMMD_API_KEY:-}" ]; then
  skip 1 "AC-221-01 需環境提供 OMMD_API_KEY（qa 不得自行讀取金鑰檔），條件不可觸達"
else
  out=$(unset OMMD_AUTH_TOKEN MODA_API_KEY; timeout 60 "$BIN" auth status --json </dev/null 2>&1); rc=$?
  if printf '%s\n' "$out" | grep -q '"loggedIn":true' && printf '%s\n' "$out" | grep -q '"source":"env:OMMD_API_KEY"'; then
    ok 1 "auth status loggedIn:true source:env:OMMD_API_KEY（rc=$rc）"
  else
    ng 1 "auth status 未回 loggedIn:true + source:env:OMMD_API_KEY（rc=$rc）"; printf '%s\n' "$out" | head -20
  fi
fi

# AC-221-02（未登入）：無任何金鑰 → auth status loggedIn:false source:none rc=0；ommd -p 報錯非零。
out=$(unset OMMD_API_KEY OMMD_AUTH_TOKEN MODA_API_KEY; timeout 60 "$BIN" auth status --json </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -q '"loggedIn":false' && printf '%s\n' "$out" | grep -q '"source":"none"'; then
  ok 2 "無金鑰：auth status loggedIn:false source:none（rc=0）"
else
  ng 2 "無金鑰 auth status 不符（rc=$rc）"; printf '%s\n' "$out" | head -20
fi
out=$(unset OMMD_API_KEY OMMD_AUTH_TOKEN MODA_API_KEY; timeout 60 "$BIN" -p "x" </dev/null 2>&1); rc=$?
if [ "$rc" -ne 0 ]; then
  ok 2b "無金鑰：ommd -p 報錯非零（rc=$rc）"
else
  ng 2b "無金鑰：ommd -p 未報錯（rc=0）"; printf '%s\n' "$out" | head -20
fi

# AC-221-03（登入生效）：需金鑰 K 經 stdin，qa 不得自行讀取金鑰檔 → skip。
skip 3 "AC-221-03 需金鑰 K 經 stdin 登入（qa 不得自行讀取金鑰檔），條件不可觸達"
# AC-221-04（優先順序）：需憑證庫有效金鑰 + env invalid → skip。
skip 4 "AC-221-04 需金鑰 K 與憑證庫操作（qa 不得自行讀取金鑰檔），條件不可觸達"
# AC-221-05（更新）：需金鑰 K → skip。
skip 5 "AC-221-05 需金鑰 K 重複登入（qa 不得自行讀取金鑰檔），條件不可觸達"
# AC-221-06（登出失效）：需先登入 K → skip。
skip 6 "AC-221-06 需先以金鑰 K 登入（qa 不得自行讀取金鑰檔），條件不可觸達"
# AC-221-07（不洩漏）：需 K 做 rg -F 掃描，qa 不得讀取金鑰 → skip。
skip 7 "AC-221-07 需金鑰 K 值做不洩漏掃描（qa 不得自行讀取金鑰檔），條件不可觸達"
# AC-221-08（取消不殘留）：TTY Ctrl-C 等效為非 TTY 給 EOF，登入失敗不應寫入憑證檔、exit != 0。
rm -f "$CRED"
out=$(unset OMMD_API_KEY OMMD_AUTH_TOKEN MODA_API_KEY; printf '' | timeout 30 "$BIN" auth login --provider moda </dev/null 2>&1); rc=$?
if [ "$rc" -ne 0 ] && [ ! -f "$CRED" ]; then
  ok 8 "登入失敗/取消不寫入憑證檔（rc=$rc，憑證檔不存在）"
else
  ng 8 "登入失敗卻寫入憑證檔或未非零退出（rc=$rc，憑證檔 $([ -f "$CRED" ] && echo 存在 || echo 不存在)）"; printf '%s\n' "$out" | head -20
fi
# AC-221-09（斜線命令 /login /logout）：需互動 TTY + 金鑰 K → skip。
skip 9 "AC-221-09 需互動 TTY 與金鑰 K（qa 不得自行讀取金鑰檔），條件不可觸達"

exit $fail
