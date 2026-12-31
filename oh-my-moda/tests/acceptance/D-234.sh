#!/usr/bin/env bash
# 驗收腳本 D-234（defect；依據：/home/ubuntu/Workspace/oh-my-moda/handoff/D-231-swe-20262349.md「追加範圍 3」；commit de2d9ca9e，已併入 main efbe184a8）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-234：修正 d224_markdown_details.rs 的 ac_315_16_copy_keeps_the_source。第二次 /copy 要等到新的提示出現才輸入，逾時以 assert 失敗並印出畫面。
# 這是「只改測試，不改產品程式」的 fix，已合入 main；驗收以 git log + 測試檔案內容確認。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok(){ echo "PASS $1 $2"; }; ng(){ echo "FAIL $1 $2"; fail=1; }; skip(){ echo "SKIP $1 $2"; }

REPO=/home/ubuntu/Workspace/oh-my-moda

# ---- 版本閘：印出受測執行檔路徑與版本 ----
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"

# ================= D-234-01：d224_markdown_details.rs 有 ac_315_16_copy_keeps_the_source 測試，且等待新提示 =================
CLI=oh-my-moda/crates/oh-my-moda-cli/tests
T1="$REPO/$CLI/it/d224_markdown_details.rs"   # D-305（PR #897）移到 tests/it/
# 修正前就有 wait_for("輸入編號後")，只比字串分不出差異：要求以次數等待新提示
p() { grep -q 'wait_for_count(&tui, "輸入編號後"' "$1"; }
CTL=$(mktemp -d "$SB/D-234-ctl.XXXXXX")
git -C "$REPO" show "de2d9ca9e^:$CLI/d224_markdown_details.rs" > "$CTL/old.rs" 2>/dev/null
[ -s "$CTL/old.rs" ] && ! p "$CTL/old.rs" && ok "D-234-01c" "對照：修正前版本（de2d9ca9e^）判定不通過" || ng "D-234-01c" "對照失效"
if [ -f "$T1" ] && grep -q 'ac_315_16_copy_keeps_the_source' "$T1"; then
  if p "$T1"; then
    ok "D-234-01" "d224_markdown_details.rs 有 ac_315_16_copy_keeps_the_source 測試，且等待新提示"
  else
    ng "D-234-01" "d224_markdown_details.rs 有測試但未找到等待新提示的邏輯"
  fi
else
  ng "D-234-01" "d224_markdown_details.rs 不存在或缺少 ac_315_16_copy_keeps_the_source"
fi

# ================= D-234-02：git log 顯示 D-234 commit =================
if git -C "$REPO" log --oneline --all --grep="D-234" | head -1 | grep -q "D-234"; then
  D234_COMMIT=$(git -C "$REPO" log --oneline --all --grep="D-234" | head -1 | cut -d' ' -f1)
  ok "D-234-02" "git log 找到 D-234 commit：$D234_COMMIT"
else
  ng "D-234-02" "git log 未找到 D-234 commit"
fi

exit $fail
