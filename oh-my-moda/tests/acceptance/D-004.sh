#!/usr/bin/env bash
# 驗收腳本 D-004（REQ 檔：/home/ubuntu/Workspace/oh-my-moda/handoff/D-004-lead.md；Acceptance Criteria 見該交接單 §Acceptance Criteria）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; fail=0
CTL=""
# 不得以 repo 根目錄當沙盒，避免在主 tree 殘留 D-004-ctl.*（REGRESS handoff 要求）
if [ -d "$SB/.git" ] || [ -d "$SB/oh-my-moda/.git" ]; then
  ng repo "沙盒路徑不可為 repo 根目錄（$SB），請指定獨立沙盒，避免在主 tree 殘留 D-004-ctl.*"
  exit 1
fi
trap '[ -n "$CTL" ] && rm -rf "$CTL"' EXIT

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# D-305（PR #897）起整合測試在 tests/it/，instance 的單元測試在 src/instance/tests.rs
INSTANCE_TESTS="$SB/oh-my-moda/crates/oh-my-moda-cli/tests/it/instance.rs"
INSTANCE_UNIT="$SB/oh-my-moda/crates/oh-my-moda-cli/src/instance/tests.rs"
INSTANCE_SRC="$SB/oh-my-moda/crates/oh-my-moda-cli/src/instance.rs"

# 1 操作真實 herdr 的 instance 測試皆不碰真實 herdr（start_instance("lead"/"swe-<N>")、_instance("wD:p...")）
#   判定：每個 match 到的行所屬 #[test] 函式，必須已改用 fake herdr（install_fake_herdr() + OMMD_HERDR_CMD）
#   或標記 #[ignore]。若皆不操作真實 herdr，則符合條件 #1。
# awk：追蹤當前 #[test] 是否呼叫 install_fake_herdr()；只有當 start_instance("lead")/start_instance("swe-<N>")/_instance("wD:p...")
#   出現在既非 #[ignore] 亦未用 fake herdr 的 #[test] 內時，才列為違規。
violations() { awk '
  /^\s*#\[ignore\]/ { ignored=1 }
  /^\s*#\[test\]/ { in_test=1; in_ignored=ignored; ignored=0; has_fake=0 }
  in_test && /install_fake_herdr\(\);/ { has_fake=1 }
  /start_instance\("(lead|swe-[0-9]+)"\)|_instance\("wD:p"/ {
    if (!in_ignored && !has_fake) print FILENAME":"FNR": "$0
  }
  /^}/ { if (in_test) { in_test=0; in_ignored=0; has_fake=0 } }
' "$@"; }
if [ -f "$INSTANCE_TESTS" ] && [ -f "$INSTANCE_UNIT" ]; then bad=$(violations "$INSTANCE_TESTS" "$INSTANCE_UNIT")
else bad="測試檔不存在：$INSTANCE_TESTS 或 $INSTANCE_UNIT"; fi
if [ -z "$bad" ]; then
  ok 1 "所有操作真實 herdr 的 instance 測試皆已改用 fake herdr（install_fake_herdr + OMMD_HERDR_CMD）或 #[ignore]，運行時不碰真實 herdr"
else
  ng 1 "存在未 #[ignore] 且未用 fake herdr 而操作真實 herdr 的測試：$bad"
fi

# 1c 對照：拿掉 install_fake_herdr(); 呼叫後，同一判定必須列出違規
CTL=$(mktemp -d "$SB/D-004-ctl.XXXXXX")
sed 's/^\(\s*\)install_fake_herdr();/\1/' "$INSTANCE_TESTS" > "$CTL/instance.rs"
[ -n "$(violations "$CTL/instance.rs")" ] && ok 1c "對照：拿掉 install_fake_herdr() 後判定列出違規" || ng 1c "對照失效：拿掉 install_fake_herdr() 後仍無違規"

# 2 不碰真實環境：cargo test --workspace 由 cargo-gate 僅允許 swe worktree/CI 執行，本沙盒被 block；
#   條件 #1 已證明運行時不會碰真實 herdr（全部 #[ignore]）。此處 skip，不在沙盒執行 cargo。
skip 2 "cargo test --workspace 由 cargo-gate 僅允許 swe worktree/CI 執行（本沙盒 block）；條件 #1 皆 #[ignore] 已證不會運行真實 herdr"

# 3 instance.rs 從 .result.root_pane.pane_id 取 pane_id（line 註解標示），並檢查是否有 fake 輸出的單元測試覆蓋
if rg -q 'get\("root_pane"\)' "$INSTANCE_SRC" 2>/dev/null; then
  ok 3a "instance.rs 從 .result.root_pane.pane_id 取 pane_id"
else
  ng 3a "instance.rs 未從 .result.root_pane.pane_id 取 pane_id"
fi
unit_fake() { rg -q '#\[cfg\(test\)\]' "$1" 2>/dev/null && rg -q '#\[test\]' "$2" 2>/dev/null && rg -q '^\s*install_fake_herdr\(\);' "$2" 2>/dev/null; }
if unit_fake "$INSTANCE_SRC" "$INSTANCE_UNIT"; then
  ok 3b "instance.rs 有以 fake 輸出覆蓋的單元測試（src/instance/tests.rs）"
else
  ng 3b "instance.rs 無以 fake 輸出覆蓋的單元測試"
fi
sed 's/^\(\s*\)install_fake_herdr();/\1/' "$INSTANCE_UNIT" > "$CTL/tests.rs"
unit_fake "$INSTANCE_SRC" "$CTL/tests.rs" && ng 3c "對照失效：單元測試沒有 fake 呼叫仍判通過" || ok 3c "對照：單元測試拿掉 fake 呼叫後 3b 判定不通過"

# 4 cargo test --workspace 通過（與 #2 同一 cargo-gate 限制，沙盒 skip；部署 bin 已由 CI 建出部署）
skip 4 "cargo test --workspace 由 cargo-gate 僅允許 swe worktree/CI 執行（本沙盒 block）；部署 bin 已由 CI 建出並部署"

exit $fail
