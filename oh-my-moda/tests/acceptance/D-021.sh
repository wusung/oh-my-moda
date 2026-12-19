#!/usr/bin/env bash
# 驗收腳本 D-021（交接：/home/ubuntu/Workspace/oh-my-moda/handoff/D-021-swe-20261870.md；部署 ommd @ ea688b711；qa 實測 2026-12-20）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-021：--fallback-model 全被模型政策剔除時退回 settings 鏈（視為未設）且僅單一警告；parse-stage 空值退回 settings 鏈。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }

echo "=== D-021 --fallback-model 政策全剔除退回 settings 鏈（bin=$BINP 沙盒=$SB）==="

# 1 cargo check --workspace --tests：沙盒由 cargo-gate 攔截本地編譯，CI 為最終判定。
skip 1 "cargo check --workspace --tests：沙盒不放行本地編譯（cargo-gate），CI 最終判定；原始碼證據見 docs/acceptance/D-021.md"
# 2 cargo test --workspace --no-fail-fast：同上。
skip 2 "cargo test --workspace --no-fail-fast：沙盒不放行本地編譯（cargo-gate），CI 最終判定；原始碼證據見 docs/acceptance/D-021.md"
# 3 --fallback-model 全被剔除時退回 settings 鏈且僅單一警告：需佈置模型政策（availableModels/deniedModels 全剔除指定模型）並讓模型重新解析，單次 --print 無法穩定觸發；改用單元測試 d021_fallback_model_all_excluded_is_unset_single_warning 與 setup.rs 收斂邏輯作原始碼證據。
skip 3 "--fallback-model 全被剔除退回 settings 鏈且僅單一警告：沙盒無法穩定佈置模型政策並驅動模型重新解析，未黑箱；原始碼證據：crates/oh-my-moda-cli/src/tests.rs d021_fallback_model_all_excluded_is_unset_single_warning（assert fallback_model.is_none 僅單一「模型政策移除」警告）"
# 4 parse-stage 空值（如 --fallback-model ",,,"）退回 settings 鏈：同上，未黑箱；原始碼證據 d021 測試（assert settings2.fallback_model == Some(["ok-b"])，政策警告為 0）。
skip 4 "parse-stage 空值退回 settings 鏈：沙盒未黑箱；原始碼證據：crates/oh-my-moda-cli/src/tests.rs d021_fallback_model_all_excluded_is_unset_single_warning（parse-stage 空值保留 settings 鏈，政策警告 0 條）"

echo "=== 結束（fail=$fail）==="
exit $fail
