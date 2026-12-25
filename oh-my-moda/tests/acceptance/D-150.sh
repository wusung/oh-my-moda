#!/usr/bin/env bash
# 驗收腳本 D-150（條件來源：backlog D-150；範圍為測試基礎設施，只改測試、不改產品）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 本任務的條件是 cargo test 的行程行為與測試原始碼，不是 ommd 執行檔的對外行為，無法以執行檔黑箱驗證。
# 不在本腳本內執行 cargo（qa 機器的 cargo 受 cargo-gate 限制，見 docs/acceptance/D-148.md 疑點 2 同類限制）。
# 原始碼證據已寫入驗收檔（rg 結果），此處只回報 SKIP。
skip 1 "cargo test --workspace 完整執行＋中途強制終止後，無父行程為 1 的 ommd 殘留：需編譯與執行 cargo test（cargo-gate 限制），未黑箱；原始碼證據見驗收檔 #1"
skip 2 "原有測試的斷言與數量不變：需比對測試原始碼與 #[test] 數量（git diff 5416507ee^1..5416507ee），未黑箱；原始碼證據見驗收檔 #2"
skip 3 "PTY 輔助模組開啟時即 O_CLOEXEC、丟棄時 SIGKILL 行程群組：原始碼證據 rg 'O_CLOEXEC|kill' crates/oh-my-moda-cli/tests/common/pty.rs，未黑箱；見驗收檔 #3"

exit $fail
