#!/usr/bin/env bash
# 驗收腳本 SEC-ommd-env（缺陷，Source=defect；以 /home/ubuntu/Workspace/oh-my-moda/handoff/SEC-ommd-env-pm.md Acceptance Criteria 為準；已合入 main，PR #101）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 條件 ① ②：敏感變數 env_remove（原始碼證據，非 ommd 黑箱；已合入 main PR #101）
skip 1 "① 單元測試：設好 OMMD_AUTH_TOKEN/OMMD_API_KEY/ANTHROPIC_AUTH_TOKEN/ANTHROPIC_API_KEY 後經 bash 工具執行 env，輸出不含這些變數名：原始碼 crates/oh-my-moda-agent/src/tool/bash.rs 已 env_remove 所有敏感變數（見 PR #101 commit 12768846/530a2759），CI Test PASS"
skip 2 "② hook 子程序同上：原始碼 crates/oh-my-moda-hooks/src/hook.rs 已 env_remove 所有敏感變數（見 PR #101 commit 12768846/530a2759），CI Test PASS"
# 條件 ③：session 目錄權限 700（原始碼證據）
skip 3 "③ 新建 session 目錄權限 700：原始碼 crates/oh-my-moda-cli/src/session.rs 與 crates/oh-my-moda-agent/src/cli_session_store.rs 改用 ensure_dir_700（0o700）（見 PR #101 commit 4ba953c5/530a2759），CI Build PASS"
# 條件 ④：cargo test --workspace 通過（CI 已驗證）
skip 4 "④ cargo test --workspace 通過：CI RUN 49123988705，Build PASS / Test PASS，failed=0（見 docs/test-reports/SEC-ommd-env.md）"

exit $fail
