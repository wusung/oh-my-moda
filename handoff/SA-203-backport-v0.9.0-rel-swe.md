**Task ID:** SA-203-backport-v0.9.0（出版阻斷，可搶佔 rel-swe 名額）
**From:** rel-triage（wD:pT）
**To:** rel-swe（出版阻斷）
**日期：** 2026-12-21
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.9.0`（分支 SA-203-backport-v0.9.0，基底 v0.9.0-rc.4 @ 81fde8e3af022476899e135c423a3ff2cda9a5fd；已由 triage 執行 `backport-register.sh SA-203 0.9.0` 建立）
**背景：** v0.9.0-rc.5 卡出版。CI run 50663026120 build-test 失敗，ci-result.sh 因 scripts-e2e 卡 in_progress 無法判定，release.sh 判定「沒有 CI 結果，不出版」。
根因：SA-203（PR #510，merge b2581e467）改 `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs` 兩處，導致 ac043 權限模式測試回歸：
1. 行 420：`apply_gate(self.plan_mode.get(), ...)` 脫離 `settings.permissions.mode`（plan_mode 預設 Manual）→ `bypassPermissions` 不再放行（ac043_03 失敗）。
2. run_streaming 權限提示分支（約行 946-961）改用 `should_show_permission_notification(plan_mode, prompts)`（Manual 永遠 true），非互動 `-p` 下 none/deny 不自動拒絕、host+prompt_tool 不諮詢 prompt tool（ac043_02/04/05/06/08_legacy_deny、ac016_01 失敗）。
**目標：** 在 backport worktree 修本線（僅 `loop_.rs` 兩處還原），commit；由 triage 執行 `backport-register.sh --seal SA-203-backport-v0.9.0`，release.sh 下一輪合併出版 v0.9.0-rc.5；同一修正再從 main 開 `RELEASE-v0.9.0-<slug>`，`git cherry-pick -x`，`task_pr.py open` 走一般批次 forward-merge（後續由 triage/lead，不在此單）。
**驗收：** `cargo test -p oh-my-moda-cli --test sa043_permission_prompts` 的 ac043_01~ac043_08 與 ac016_01 全部 pass、0 失敗；worktree 僅改 `loop_.rs` 兩處；commit 存在，`git log -1 --format=%h` 為新 commit；worktree 乾淨。
**Steps（每步：tool＋絕對路徑＋動作＋證據）：**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md；回覆 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（Received 紀錄）。
2. Read 本交接單；Read backlog SA-203 列（docs/requirements/backlog.md）；Read docs/qa/SA-203.md 與 docs/test-reports/SA-203.md（驗收細節）。
3. Bash（cwd worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-backport-v0.9.0/oh-my-moda）：`git status` 確認乾淨；`git branch --show-current` 確認為 `SA-203-backport-v0.9.0`；`git log -1 --format='%h %s'` 確認基底為 v0.9.0-rc.4。
4. Bash（cwd worktree/oh-my-moda）：`git status` 確認乾淨。
5. Edit `<worktree>/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（先 Read 再 Edit，old_string 逐字複製）：
   a. 行 420：`apply_gate(self.plan_mode.get(), settings.permissions.prompts, &settings.disable_bypass_gate, &settings.disable_auto_gate)` → `apply_gate(settings.permissions.mode, settings.permissions.prompts, &settings.disable_bypass_gate, &settings.disable_auto_gate)`（REQ-173：gate 以 settings 模式決策，bypassPermissions 才放行）。
   b. run_streaming 權限提示分支（約行 946-961）：將 `if should_show_permission_notification(...) { /* 空分支，導致直接執行 */ } else { auto_deny }` 改為呼叫 `self.answer_prompt(&tool_call.name, &tool_call.args, &tool_call.id, &description)`，`Allow(updated)` 則帶入 updated_input 繼續執行、`Deny(msg)` 則拒絕並 `continue`；與 process_tool_call（行 514-526）同一套邏輯。使 none/deny 自動拒絕並回 "denied automatically"+is_error，host+prompt_tool 諮詢 prompt tool，非互動 fail-fast 拒絕 "needs approval"。
   不動 SA-203 plan mode 其他行為（plan placeholder、Enter/ExitPlanMode、plan 檔寫入）。
6. Bash（cwd worktree/oh-my-moda）：`cargo test -p oh-my-moda-cli --test sa043_permission_prompts --no-fail-fast`，貼最後結果行；確認 ac043_01~ac043_08、ac016_01 全 pass、0 失敗。再跑 `cargo check --workspace --tests` 確認無編譯錯誤。
7. Bash（cwd worktree）：`git add oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs && git commit`（僅本檔；commit message 結尾加 `Co-Authored-By: Claude Code <noreply@anthropic.com>`；貼 `git log -1 --format=%h` 與 `git status` 確認乾淨）。
8. 回覆 commit hash 與測試結果給 triage；結束。
**不要做：** 不合併 main、不寫合併單、不直接執行 gh／task_pr.py（由 triage/lead 執行）、不改 backlog、不移除 worktree、不改 scripts/、.claude/、.github/、Cargo.lock、build.rs（backport seal 會檢查）、不擴大修改範圍（僅 loop_.rs 兩處，不觸 plan mode 其他邏輯）。
**Reply：**

- commit hash：
- sa043 測試結果（0 失敗）：
- worktree 絕對路徑（供 triage 執行 `backport-register.sh --seal SA-203-backport-v0.9.0`）：
