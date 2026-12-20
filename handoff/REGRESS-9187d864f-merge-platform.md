**Task ID:** REGRESS-9187d864f
**PR:** #538 https://github.com/wusung/oh-my-moda/pull/538
**分支：** REGRESS-9187d864f-rel-swe
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-9187d864f-rel-swe
**Head：** f0e5a5c64dbcb882af83fb05fc13c4d9ebe223d2
**標題：** REGRESS-9187d864f: slash_commands 補齊 /usage /cost /stats /mcp 斜線指令（SA-100/SA-131）
**開立：** task_pr.py 2026-12-21 01:25:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：REGRESS-9187d864f
分支：REGRESS-9187d864f-rel-swe
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-9187d864f-rel-swe
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-9187d864f-rel-swe-20262065.md

git log --oneline main..HEAD：
f0e5a5c64 REGRESS-9187d864f: slash_commands 新增 /usage /cost /stats /mcp，並補寫 swe 筆記

本次修正與原因：
- 依 triage（REGRESS-9187d864f-triage.md）與 verify-fail，SA-100 /usage 與 SA-131 /mcp 為 slash_commands.rs 未註冊的斜線指令（REQ-081 / REQ-122），屬缺失功能。在 crates/oh-my-moda-agent/src/slash_commands.rs 新增 /usage、/cost、/stats、/mcp 四個處理，並列入 get_help。
- SA-117/D-033 權限閘門：經實證，-p 路徑中 AgenticLoop.plan_mode 初始化即為 settings.permissions.mode（Agent::new → PlanModeState::new(settings.permissions.mode) → loop_.plan_mode = self.plan_mode），兩者恆等，故改回 settings.permissions.mode 於 -p 為 no-op，且會導致 sa203_redo_plan_toggle 的 approved_manual_mode_gates_writes_again（settings=Plan、session=AcceptEdits 應放行）失敗；故未變更 loop_.rs，保持 sa203 既有行為。D-033/SA-117 的真因需進一步以驗收腳本黑箱確認。
- 補寫 docs/notes/swe/REGRESS-9187d864f.md 步驟 2b 筆記。

驗收條件：
- worktree 內 cargo test --workspace --no-fail-fast：編譯通過；sa203_redo_plan_toggle 9/9 通過；loop_ 僅 pre-existing test_permission_checking 失敗（baseline 同樣，未引入新失敗）；slash_commands lib 測試 5/5 通過。
- D-033、SA-100、SA-117、SA-131 驗收腳本：需以 moda_env.py 在沙盒黑箱實測（本工作區無模型端點，無法在此執行）。

與 main 衝突：無（本變更為 slash_commands.rs 純增補及新檔，main 未同一行修改），未 rebase。

**已合入：** PR #538 18c6bf3ff89f3e98ad9e8bdc44b572531d646f64（pr_merge.py）
