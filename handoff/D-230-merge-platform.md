**Task ID:** D-230
**PR:** #1133 https://github.com/wusung/oh-my-moda/pull/1133
**分支：** D-230-swe-20262800
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
**Head：** 7f226981462deef388031c7673c37eacbd65e1ca
**標題：** D-230: 沙箱佔位檔不作 /permissions 寫入目標，寫專案本機層 .claude/settings.local.json
**開立：** task_pr.py 2027-01-01 01:29:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-230
Branch: D-230-swe-20262800
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/D-230-swe-20262800.md
Spec: /home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next4-20261231-triage.md 第 2 節

Commits (main..HEAD):
7f2269814 D-230: 將 D-230 寫入保護測試移至獨立子模組 d230_write_location（保持 permission_rules/tests.rs ≤ 800 行）
78995fdc8 D-230: 補測試與文件（sandbox_placeholder、permission_rules、cli 整合測試）
a50d73630 D-230: 沙箱佔位檔不作 writable 目標，/permissions 寫專案本機層

改動（依 REQ-322、D-230）：
- crates/oh-my-moda-config/src/sandbox_placeholder.rs（新）：settings_exists()/is_placeholder()，跳過沙箱命令期間暫放的 omod.json 佔位檔（與 agent placeholder.rs::MARKS 同步）
- crates/oh-my-moda-config/src/lib.rs：加 pub mod sandbox_placeholder
- crates/oh-my-moda-config/src/permission_rules.rs：writable_settings_path() 兩個迴圈改用 settings_exists()；加 pub mod d230_write_location、pub mod destination
- crates/oh-my-moda-config/src/permission_rules/destination.rs（新）：permission_destination()，$OMMD_SETTINGS_FILE 為 opt-out，否則寫 cwd 所屬專案的 .claude/settings.local.json
- crates/oh-my-moda-config/src/permission_rules/d230_write_location.rs + tests.rs（新）：add/remove 拒絕符號連結目標；新建檔 0600；既有檔權限不變；新建時呼叫 local_rules::after_create（補 .claude/settings.local.json 進全域 .gitignore）
- crates/oh-my-moda-config/src/permission_rules/tests.rs：移除 D-230 測試至 d230_write_location（回到 747 行 ≤ 800）
- crates/oh-my-moda-config/src/sandbox_placeholder/tests.rs（新）：is_placeholder/settings_exists 對照（Mark/普通 JSON/空/超長/不存在/符號連結）
- crates/oh-my-moda-config/src/settings/inspect.rs：writable_target 改用 destination::permission_destination()
- crates/oh-my-moda-agent/src/slash_commands.rs：/permissions（401）與 /statusline（601）改用 destination::permission_destination()
- crates/oh-my-moda-cli/tests/it/d230_sandbox_placeholder.rs（新）：/permissions add 寫 settings.local.json 而非佔位 omod.json/.claude/settings.json；$OMMD_SETTINGS_FILE；符號連結拒寫；不送模型
- crates/oh-my-moda-cli/tests/it/main.rs：依字母序登記 d230_sandbox_placeholder
- docs/notes/swe/D-230.md（新）

驗收條件（REQ-322 FR-322-01/02/03、AC-322-01～04/07）：
- 專案有 omod.json 佔位時 /permissions add 寫 settings.local.json，ommd.json 不變
- .claude/settings.json 真檔、ommd.json 佔位時寫 settings.local.json，.claude/settings.json 不變
- $OMMD_SETTINGS_FILE 指定時寫該檔；cwd 下不建立 settings.local.json
- settings.local.json 是符號連結時拒寫，真實檔不變
- 新建設定檔 0600；新建時補 .gitignore

測試：config crate --lib（sandbox_placeholder、d230_write_location）；cli crate d230_sandbox_placeholder（GitHub CI，本機不跑 cargo）
module_lint：OK，baseline 未調高。
PR 內不含 handoff/；不改 backlog／changelog；不合併 PR。

**暫緩合併：** lead 審查不通過，見 D-230-swe-20262800.md 最後一節（2027-01-01）
