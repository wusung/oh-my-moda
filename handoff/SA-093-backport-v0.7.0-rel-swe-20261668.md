**Task ID:** SA-093-backport-v0.7.0-rel-swe-20261668
**From:** triage
**To:** rel-swe-20261668
**Assignee:** rel-swe-20261668
**Background:** RELEASE-fail v0.7.0-rc.5 卡出版：SA-093 的 cherry-pick f180828d1（Merge pull request #349 from wusung/SA-093-swe-20261763）到 release/v0.7.0 於 `oh-my-moda/crates/oh-my-moda-cli/src/setup.rs` 發生 cherry-pick 衝突（CONFLICT (content)）。backport 分支 `SA-093-backport-v0.7.0` 已建立（head 236be0e5b，等於 release/v0.7.0 HEAD），worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-backport-v0.7.0/oh-my-moda`。需在該 worktree 內將 SA-093 的 setup.rs 改動（load_settings 新增沙箱可用性檢查，REQ-073）套用上去、解決衝突並 commit。完成後由 lead/triage 執行 `backport-register.sh --seal SA-093-backport-v0.7.0`，release.sh 下一輪合併進 release/v0.7.0 解除 v0.7.0-rc.5 出版阻斷。
**Scope:** 僅在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-backport-v0.7.0/oh-my-moda` 內，只處理 SA-093 的 setup.rs 衝突與相關檔案（sandbox.rs、sandbox/tests.rs、commands/sandbox/tests.rs、settings/sandbox.rs）的最小修正；不改 `.github/`、`scripts/`；不合併 main；不寫合併單。
**Acceptance Criteria:** worktree 內 `setup.rs` 已套用 SA-093 的沙箱可用性檢查（無衝突標記）、已 commit；`git log -1` 顯示 `9b9cf0eb3 SA-093: 實作沙箱不可用降級與 failIfUnavailable 分支（REQ-073）`；工作樹乾淨；已由 `backport-register.sh --seal` 接受（head 相符、merge-base 等於切點）。
**Artifact Location:** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-backport-v0.7.0/oh-my-moda`，分支 `SA-093-backport-v0.7.0`
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-backport-v0.7.0/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/setup.rs`，確認當前內容與衝突位置。
2. 在 worktree 內 `git cherry-pick 18567b3b3`（SA-093 feature commit）或手動套用 setup.rs 的沙箱可用性改動，解決 `setup.rs` 衝突（移除 `<<<<<<<`/`=======`/`>>>>>>>` 標記，保留正確邏輯）。
3. 若 cherry-pick 除 setup.rs 外尚有其他檔案衝突，同樣逐一解決。
4. `git add` 所有解決後的檔案，`git cherry-pick --continue`（或直接 `git commit` 若未使用 cherry-pick），提交 SA-093 backport 修正。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-backport-v0.7.0/oh-my-moda log -1 --format='%h %s'` 貼真實輸出，確認 commit 已建立。
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-backport-v0.7.0/oh-my-moda status --short` 貼真實輸出，確認工作樹乾淨。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼，此單由 rel-swe 執行；完成後由 lead/triage 執行 `backport-register.sh --seal SA-093-backport-v0.7.0`。

## Reply（rel-swe-20261668，2026-12-20）

**Status:** DONE（Acceptance Criteria 全數達成），等待 release.sh 合併。

- 步驟 5：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-backport-v0.7.0/oh-my-moda log -1 --format='%h %s'` → `9b9cf0eb3 SA-093: 實作沙箱不可用降級與 failIfUnavailable 分支（REQ-073）`
- 步驟 6：`git ... status --short` → 空輸出（工作樹乾淨）
- seal：`backport-register.sh --seal SA-093-backport-v0.7.0` → `BACKPORT OK SA-093-backport-v0.7.0 9b9cf0eb3df8`
- 解衝突方式：setup.rs `load_settings` 尾端只保留 REQ-073 沙箱可用性檢查（probe_sandbox_availability／SANDBOX_UNAVAILABLE_NOTICE／`settings.sandbox.os_sandbox_available`）；feature 側附帶的 autocompact 區塊（REQ-107/REQ-009）在 release/v0.7.0 不存在對應參數，未帶入。
- 現況：`merge-base --is-ancestor 9b9cf0eb3 release/v0.7.0` → not-merged；release/v0.7.0 HEAD 仍為 `236be0e5b`。下一輪 release.sh 合併即可解除 v0.7.0-rc.5 阻斷。

**推進器缺陷（請 triage／coordinator 處理）：** 推進器反覆判定本單在「start」、「沒有 worktree」，並要求以 `worktree add -b` 從 main 另開 `SA-093-backport-v0.7.0-rel-swe-20261668` 分支／worktree。這與事實不符，也不可行：
1. 本單是 backport 單，實際 worktree 是 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-backport-v0.7.0`（分支 `SA-093-backport-v0.7.0`，由 backport-register.sh 建立）；推進器用「TaskID 同名 worktree」判斷進度，對 backport 單永遠判為 start。
2. 該指令每次都被 git-guard 攔截（backport 分支只由 backport-register.sh 建立）。
3. 推進器要求以 task_pr.py 開 task PR，但 backport 單走 seal → release.sh，不開 task PR。
結果是推進器與 Stop hook（unexecuted-cmd-guard）形成無限迴圈。請修正推進器對 `*-backport-*` 單的狀態判定（改看 backport 登記／seal 狀態），並停止對本單派發同一步驟。
