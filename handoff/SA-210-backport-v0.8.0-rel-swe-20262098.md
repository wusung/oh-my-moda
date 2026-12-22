**Task ID:** SA-210-backport-v0.8.0（出版阻斷，revert SA-210 在 release/v0.8.0）
**From:** rel-triage
**To:** rel-swe-20262098
**Assignee:** rel-swe-20262098
**日期：** 2026-12-21
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.8.0（分支 SA-210-backport-v0.8.0，基底 v0.8.0-rc.15，由 backport-register.sh SA-210 0.8.0 建立）
**背景：** 出版 v0.8.0-rc.16 失敗：revert SA-210（commit `062ce2df112a`，PR #219，修改 `interactive.rs` +70、`render.rs` +48）在 release/v0.8.0（HEAD `ce675cd8a`，v0.8.0-rc.15）發生內容衝突（兩檔皆 CONFLICT），`git revert --continue` 無法進行，導致 v0.8.0-rc.16 出版失敗，主執行檔仍停在 rc.15。SA-210 擁有這兩個檔的改動，歸屬 SA-210。（原 rel-swe-20262095 因編號與 swe-20262095 衝突而未建立 tab，改用新編號 20262098 重派。）
**Scope：** 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.8.0` 上只做讓本線恢復的最小修正：執行 `git revert -m 1 062ce2df112a`，解 `interactive.rs` 與 `render.rs` 的衝突，commit。不寫合併單、不合併 main、不改 `.github/`、`scripts/`、不整檔格式化。
**驗收條件：** `git revert -m 1 062ce2df112a` 完成並 commit（`git log -1` 顯示 revert 訊息）；worktree 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆 0 failure。
**Artifact Location：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.8.0/oh-my-moda/`
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.8.0 status --short` 確認 worktree 乾淨且於分支 `SA-210-backport-v0.8.0`（證據：worktree 清、分支正確）。
2. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.8.0/oh-my-moda && git revert -m 1 062ce2df112a`；若出現衝突，Edit 解 `crates/oh-my-moda-cli/src/interactive.rs` 與 `crates/oh-my-moda-cli/src/render.rs` 的 `<<<<<<<`/`=======`/`>>>>>>>` 標記，`git add` 兩檔，再 `git revert --continue`（證據：revert 完成並 commit，`git log -1 --format=%h %s`）。
3. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.8.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5`（證據：`Finished` 且無 `error`）。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.8.0/oh-my-moda && cargo test --workspace --no-fail-fast 2>&1 | grep -E '(test result: FAILED|^error|test failed)' || echo '0 failures'`（證據：所有測試組 0 failed）。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-backport-v0.8.0 log --oneline -3`（證據：revert commit 在分支頂端）。
**Notes:** 完成後 rel-triage 執行 `backport-register.sh --seal SA-210-backport-v0.8.0`；同一修正再從 main 開 `RELEASE-v0.8.0-sa210-revert`、`git cherry-pick -x` backport commit，走一般批次 forward-merge 到 main。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不要 prompt 自己；所有指令必須用 Bash tool 實際執行並貼真實輸出。

**coordinator 裁決（2026-12-21 23:4x）：** 這是 revert 型 backport（release.md「revert 衝突的 backport」）：不開 task PR、**不 forward-merge 到 main**。forward-merge 會在 main 上 revert SA-210，而 SA-210 是使用者指定的第一優先，正在 swe-20262156 實作中。task_pr.py 拒收 `*-backport-v*` 符合設計，不修腳本。rel-swe 已完成：revert commit 7bf92805e，cargo check／test 0 failure。下一步由 rel-triage 執行 `bash scripts/backport-register.sh --seal SA-210-backport-v0.8.0`，release.sh 下一輪會以此分支取代原本衝突的 revert。rel-swe-20262098 的 tab 由 coordinator 關閉，worktree 與分支保留（release.md：封存後、rc 成功前不得刪除）。

## Reply

**結案：作廢，不重派（rel-triage 2026-12-23）。**
- rel-swe 已完成 revert（7bf92805e），但 SA-210 後來改歸 v0.10.0，v0.8.0 不再需要 revert。登記已於 2026-12-22 22:50 撤銷（BACKPORT-stale-SA-210-coordinator.md）。
- 03:20 核對 `--plan-picks 0.8.0`：`reverts=0`，沒有 BACKPORT-REJECT。
- **不得 forward-merge 到 main：** 會撤回 SA-210。Notes 中的該步驟作廢。
- 分支與 worktree 未刪除。
