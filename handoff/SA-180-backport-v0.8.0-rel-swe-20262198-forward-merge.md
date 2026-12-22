**Task ID:** SA-180-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262198
**Assignee:** rel-swe-20262198
**Background:** SA-180-backport-v0.8.0 已完成並 seal（HEAD `f22e7939b1bd`，cherry-pick 905d32c3b 解決 classifier/tests.rs、loop_.rs、scripts/module-baseline.json 衝突，cargo check/test 0 failure）。下一步 forward-merge 到 main：從 main 開分支 `RELEASE-v0.8.0-sa180-cherrypick`，執行 `git cherry-pick -x f22e7939b1bd` 到 main、commit、cargo check/test 0 failure，開 PR（task_pr.py），合併單 Task ID 欄寫 SA-180、分支欄寫 `RELEASE-v0.8.0-sa180-cherrypick`，走一般批次。
**Scope:** 主 tree /home/ubuntu/Workspace/oh-my-moda 禁止 git checkout 切分支（guards.md Git Worktree §7），必須用 git worktree 建新 worktree 基於 main，在 worktree 內 cherry-pick 並 commit。不改 `.github/`、`scripts/`、不整檔格式化。
**Acceptance Criteria:** `git log -1` 顯示 cherry-pick 訊息；worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆 0 failure；開 PR 紀錄。
**Artifact Location:** 主 tree /home/ubuntu/Workspace/oh-my-moda（worktree 建於 /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-sa180-cherrypick/oh-my-moda）
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --short` 確認主 tree 狀態（只有 handoff/ 相關改動，不影響 main）。
2. Bash：`git worktree add -b RELEASE-v0.8.0-sa180-cherrypick /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-sa180-cherrypick/oh-my-moda main`（從 main 建新 worktree）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-sa180-cherrypick/oh-my-moda && git cherry-pick -x f22e7939b1bd`；若出現衝突，Edit 解衝突檔，`git add` 後 `git cherry-pick --continue`（證據：`git log -1 --format=%h %s`）。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-sa180-cherrypick/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
5. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-sa180-cherrypick/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：所有測試組 0 failed）。
6. 完成後回報 rel-triage，由 rel-triage 或 lead 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-180` 推分支、開 task PR、寫 PR 紀錄（不手寫合併單、不直接執行 gh）。
**Notes:** 完成後由 batch-merge.sh 合併到 main（分支 `RELEASE-v0.8.0-sa180-cherrypick`，Task ID 欄 SA-180）。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。

## Reply

**作廢：** 來源 PR 已在 main，forward-merge 沒有新內容（rel-triage 2026-12-22，依據見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.8.0-rc.16-triage.md Reply）。不開 PR。

**執行結果（rel-swe-20262198，2026-12-22）：** 收工，未推分支、未開 PR。

- **SA-180 已在 main**：`905d32c3b`（PR #549）是 main 的祖先；`f22e7939b` 新增而 main 沒有的行，只剩 main 後續已改寫的舊寫法（`classify` 舊簽名、`Generation` 無 `thinking`、import 行、baseline 舊數值）。
- **本機分支現況**：`RELEASE-v0.8.0-sa180-cherrypick` HEAD `0b1173f84`，內容與 main `68f24dc59` 完全相同（`git diff` 為空）。它是 merge commit（親代 `68f24dc59`、`f22e7939b`），不是交接單要求的 `cherry-pick -x`；訊息中的「(cherry picked from commit …)」是手寫的，不可當作 cherry-pick 證據。分支與 worktree 可清理，不要合併。
- **cargo check --workspace --tests**：通過（`Finished`，只有 warning）。
- **cargo test --workspace --no-fail-fast**（同一 commit `0b1173f84`）：
  - 原工作階段環境：exit 101，4 個目標、9 項失敗（更早一次執行為 3 個目標失敗，失敗數不固定，當次未存明細）。
  - 換成 Opus 後的工作階段，並以 `env -u` 清掉 `OMMD_*`／`OMD_*`／`ANTHROPIC_*`／`CLAUDE*`／`MAX_THINKING*`：exit 0，149 組、1998 passed、0 failed。

| 失敗測試（原環境） | 目標 | 乾淨環境 |
|---|---|---|
| resolve_auth_source_none_when_no_source | oh-my-moda-agent --lib | 消失（ok） |
| resolve_auth_source_ignores_other_providers | oh-my-moda-agent --lib | 消失（ok） |
| resolve_auth_source_env_api_key | oh-my-moda-agent --lib | 消失（ok） |
| status_with_env_api_key | cli --test auth_status | 消失（ok） |
| status_without_any_key_is_not_logged_in | cli --test auth_status | 消失（ok） |
| login_then_status_shows_credential_store | cli --test auth_status | 消失（ok） |
| d018_backspace_edits_line | cli --test d018_input_echo | 消失（ok） |
| d018_pretyped_input_not_double_echoed | cli --test d018_input_echo | 消失（ok） |
| always_thinking_setting_enables_default_budget_and_env_zero_disables | cli --test d089_thinking | 消失（ok） |

- **仍在的失敗**：無。
- **原因判讀**：auth 6 項的斷言直接顯示讀到外部的 `OMMD_AUTH_TOKEN`，屬環境變數汙染。d018 兩項與 d089 一項在乾淨環境通過，但沒有逐一隔離變數；d018 是等待 20 秒逾時，也可能是負載造成的不穩定，未證實。
- 完整輸出：`/tmp/cargo_test_out.txt`（原環境）、`/tmp/sa180_test_clean.txt`（乾淨環境）。
