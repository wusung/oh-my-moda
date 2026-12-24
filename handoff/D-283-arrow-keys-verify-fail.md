**Task ID:** D-283-arrow-keys
**來源：** 任務分支 `D-283-arrow-keys-swe-20262403` 的 PR #800 review agent FAIL（head 7f7edef093cddc22d23019ecc04e8985adcd86d5），PR https://github.com/wusung/oh-my-moda/pull/800
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-283-arrow-keys｜需求待釐清｜PTY 驗收未完成:D-218.sh a4 未在修正後建置上執行（PR 說明「未完成」，本機 cargo build 被 cargo-gate 擋下）。派工驗收要求 a4 通過且 AC-316-06 結果不變，目前無證據。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-283-arrow-keys` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清
