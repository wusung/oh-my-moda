**Task ID:** D-096
**來源：** 推進器（pr_pump.py scan）：分支 `D-096-swe-20262049` 的 PR #527 與 main 衝突（head 450267c0eff2ec99cb74fba04894a59d4fbad7cc），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-096-swe-20262049 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-096-swe-20262049 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-096-swe-20262049 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-096` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #527 review agent FAIL（head 1004f6bc8f6b5fadd38be11a7053a176f475faec）
**來源：** 任務分支 `D-096-swe-20262049` 的 PR #527 review agent FAIL（head 1004f6bc8f6b5fadd38be11a7053a176f475faec），PR https://github.com/wusung/oh-my-moda/pull/527
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-096｜實作缺陷｜OMMD_SETTINGS_FILE（CLI／自訂設定層）只做「檔案不存在」警告，未被納入 `layer_merge::load_file_layers` 的逐層深合併；使用者指定的該設定檔不會生效，違背合併單所列「層級低→高 … → ./.claude/settings.local.json → OMMD_SETTINGS_FILE／--settings；managed 最高」的設計（改動摘要第 32 點）。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-096` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
