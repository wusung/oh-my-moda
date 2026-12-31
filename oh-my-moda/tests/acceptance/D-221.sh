#!/usr/bin/env bash
# 驗收腳本 D-221（交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-221-swe-20262338.md，Task 條件 AC1～AC5；無 REQ）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 本腳本只做原始碼與 git 紀錄檢查，不編譯、不跑 cargo 測試。
#   AC1～AC3 需編譯與重複執行 d114 測試，本機 cargo_gate 禁止建置，列 SKIP（環境限制）。
#   AC4（d114_respawn、d114_background 全部通過）與 AC5（cargo check、module_lint）的實際結果取自 CI 紀錄，寫在驗收檔，不在本腳本內重算。
# 隔離 HOME：不碰真實 ~/.claude*、~/.moda、~/.ommd。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-221-home"; mkdir -p "$HOME"
REPO=/home/ubuntu/Workspace/oh-my-moda
TD=oh-my-moda/crates/oh-my-moda-cli/tests
NTD=$TD/it   # D-305（PR #897）起現行測試在 tests/it/；下面比對 BASE 歷史版本仍用舊路徑 TD
BASE=992cc35ec51b612ca227b5d107f0544ede7f657e   # PR #726 合併 commit（main）
fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC1：舊寫法加延遲失敗、新寫法加延遲通過 → 需編譯與執行測試
skip 1 "AC1 需 cargo 編譯並在 respawn 後加延遲重跑；本機 cargo_gate 禁止建置。CI 紀錄僅一次執行，不能代替"
# AC2：重啟後的行程不送請求 → 新寫法必須失敗 → 需編譯與執行
skip 2 "AC2 需 cargo 編譯並讓重啟行程不送請求；本機 cargo_gate 禁止建置"
# AC3：連跑 50 次無失敗 → 需多次執行
skip 3 "AC3 連跑 50 次需編譯後重複執行；CI 只有單次紀錄，本機 cargo_gate 禁止建置"

# 原始碼依據（交接單步驟 3）：新基準函式存在、固定次數條件已移除
if rg -q 'pub fn wait_slow_requests' "$REPO/$NTD/d114_support/mod.rs"; then ok 4a "步驟3：d114_support 新增 wait_slow_requests（只數 SLOW 請求，逾時訊息附基準）"; else ng 4a "步驟3：找不到 wait_slow_requests"; fi
if [ ! -f "$REPO/$NTD/d114_respawn.rs" ]; then ng 4b "步驟3：$NTD/d114_respawn.rs 不存在"
elif rg -q 'hits\(\) >= 4' "$REPO/$NTD/d114_respawn.rs"; then ng 4b "步驟3：d114_respawn.rs 仍有 hits() >= 4（應移除）"; else ok 4b "步驟3：d114_respawn.rs 已移除 hits() >= 4"; fi
# 對照：修正前（$BASE^1）的內容必須讓 4a、4b 的判定不通過
git -C "$REPO" show "$BASE^1:$TD/d114_respawn.rs" | rg -q 'hits\(\) >= 4' && ! git -C "$REPO" show "$BASE^1:$TD/d114_support/mod.rs" | rg -q 'pub fn wait_slow_requests' \
  && ok 4d "對照：修正前版本仍有 hits() >= 4、沒有 wait_slow_requests" || ng 4d "對照失效：修正前版本分不出差異"
# AC4 其他測試的斷言與數量不變：比對合併前後的 #[test] 數量
for f in d114_respawn.rs d114_background.rs; do
  b=$(git -C "$REPO" show "$BASE^1:$TD/$f" | rg -c '#\[test\]'); a=$(git -C "$REPO" show "$BASE:$TD/$f" | rg -c '#\[test\]')
  if [ "$b" = "$a" ]; then ok 4c "AC4 $f 的 #[test] 數量不變（合併前 $b、合併後 $a）"; else ng 4c "AC4 $f 的 #[test] 數量改變（合併前 $b、合併後 $a）"; fi
done
# AC5 的 module_lint 與 cargo check 結果在 CI 紀錄（驗收檔），本腳本不重算
skip 5 "AC5 cargo check 與 module_lint 結果取自 CI 紀錄（run 51324954660），不在本腳本內重算"
exit $fail
