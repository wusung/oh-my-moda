*** Begin File ***
**Task ID:** SA-036
**From:** lead (wD:pT)
**To:** swe-33
**Assignee:** swe-33 (wD:p2W)
**Background:** 在前一次修正與測試已通過後，現在需進行 QA 自審、合併至 main、清理 worktree 並產生 release 交付 platform。
**Scope:**
1. **QA 自審**：檢查 `docs/qa/SA-036.md`（若未生成則依測試結果產生），確保所有需求、測試、驗收條件皆符合，並在 `docs/qa/SA-036.md` 填寫 ✅/❌ 與證據。
2. **合併**：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-036-swe-33 /home/ubuntu/Workspace/oh-my-moda-wt/SA-036-swe-33 main`（若 worktree 已在）後 `git rebase main`，確保 `cargo build`、`cargo test` 全部通過，然後 `git -C /home/ubuntu/Workspace/oh-my-moda merge --ff-only SA-036-swe-33`。
3. **清理**：`git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/SA-036-swe-33` 並 `git -C /home/ubuntu/Workspace/oh-my-moda branch -d SA-036-swe-33`。
4. **Release**：產生 `handoff/SA-036-release.md`（說明變更摘要、測試與 QA 報告路徑、main hash），`ls -l /home/ubuntu/Workspace/oh-my-moda/handoff/SA-036-release.md` 後 `herdr agent prompt wD:pZ "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-036-release.md"`，最後 `herdr agent prompt wD:pT "SA-036 已 merge 並 release 給 platform，main=<hash>"`。
**Acceptance Criteria:** 完成 QA 報告、ff-only merge、worktree 已清除、platform 收到 release 交接單。
**Artifact Location:** handoff/SA-036-swe-33-continue.md
*** End File ***