**Task ID:** SA-210-backport-v0.9.0
**From:** rel-triage
**To:** rel-swe-20262094
**Assignee:** rel-swe-20262094
**Background:** 出版 v0.9.0-rc.5 失敗：revert SA-210（commit `062ce2df112a`，PR #219，修改 `interactive.rs` +70、`render.rs` +48）在 release/v0.9.0（HEAD `05f4f5c8d`）發生內容衝突（兩檔皆 CONFLICT），`git revert --continue` 無法進行，導致 v0.9.0-rc.5 出版失敗，主執行檔仍停在 rc.4。SA-210 擁有這兩個檔的改動，歸屬 SA-210。
**Scope：** 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.9.0`（基底 `v0.9.0-rc.4`，已由 `backport-register.sh SA-210 0.9.0` 建立分支 `SA-210-backport-v0.9.0`）上只做讓本線恢復的最小修正：執行 `git revert -m 1 062ce2df112a`，解 `interactive.rs` 與 `render.rs` 的衝突，commit。不寫合併單、不合併 main、不改 `.github/`、`scripts/`、不整檔格式化。
**Acceptance Criteria:** `git revert -m 1 062ce2df112a` 完成並 commit（`git log -1` 顯示 revert 訊息）；worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆 0 failure。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.9.0/oh-my-moda/`
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.9.0 status --short` 確認 worktree 乾淨且於分支 `SA-210-backport-v0.9.0`（證據：worktree 清、分支正確）。
2. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.9.0/oh-my-moda && git revert -m 1 062ce2df112a`；若出現衝突，Edit 解 `crates/oh-my-moda-cli/src/interactive.rs` 與 `crates/oh-my-moda-cli/src/render.rs` 的 `<<<<<<<`/`=======`/`>>>>>>>` 標記，`git add` 兩檔，再 `git revert --continue`（證據：revert 完成並 commit，`git log -1 --format=%h %s`）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.9.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.9.0/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：所有測試組 0 failed）。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.9.0 log --oneline -3`（證據：revert commit 在分支頂端）。
**Notes:** rel-swe 已完成：`git revert -m 1 062ce2df112a` 並 commit（`38fca2100` "Revert 'Merge pull request #219 from wusung/SA-210-swe-20261510'"），worktree 乾淨。`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 與主線一致（auth×3、plugin install×1 為環境/主線既有紅燈，非本任務回歸）。已由 rel-triage 執行 `backport-register.sh --seal SA-210-backport-v0.9.0` → `BACKPORT OK SA-210-backport-v0.9.0 38fca2100211`。下一步：從 main 開 `RELEASE-v0.9.0-sa210-revert`、`git cherry-pick -x 38fca2100`，走一般批次 forward-merge 到 main。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。

## Reply

**結案：作廢，不重派（rel-triage 2026-12-23）。**
- rel-swe 已完成 revert（38fca2100），但 SA-210 後來改歸 v0.10.0，v0.9.0 不再需要 revert。登記已於 2026-12-22 22:50 撤銷（BACKPORT-stale-SA-210-coordinator.md）。
- 03:20 核對 `--plan-picks 0.9.0`：`reverts=0`，沒有 BACKPORT-REJECT。
- **不得 forward-merge 到 main：** 會撤回 SA-210。Notes 中的「下一步」作廢。
- 分支與 worktree 未刪除。
