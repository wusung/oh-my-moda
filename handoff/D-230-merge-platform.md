**Task ID:** D-230
**PR:** #1133 https://github.com/wusung/oh-my-moda/pull/1133
**分支：** D-230-swe-20262800
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
**Head：** 629a8a2efbac6ab56700e810ba7f1e0d1f51b7e3
**標題：** D-230: 修正 CI 編譯錯誤、d230 寫入測試 Windows 門控，與 -p /permissions 本機執行
**開立：** task_pr.py 2027-01-01 05:27:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-230
Branch: D-230-swe-20262800
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/D-230-swe-20262800.md
Spec: /home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next4-20261231-triage.md 第 2 節

Commits (main..HEAD):
629a8a2efb D-230: 修正 CI 編譯錯誤、d230 寫入測試 Windows 門控，與 -p /permissions 本機執行
675d110358 D-230: 修正 CI 編譯錯誤、d230 寫入測試 Windows 門控，與 -p /permissions 本機執行
7f22698146 D-230: 將 D-230 寫入保護測試移至獨立子模組 d230_write_location（保持 permission_rules/tests.rs ≤ 800 行）
78995fdc8c D-230: 補測試與文件（sandbox_placeholder、permission_rules、cli 整合測試）
a50d736305 D-230: 沙箱佔位檔不作 writable 目標，/permissions 寫專案本機層

改動（依 REQ-322、D-230；修正 PR #1133 CI FAIL 與 review agent FAIL）：
- crates/oh-my-moda-config/src/sandbox_placeholder/tests.rs：移除多餘右括號，使 config crate lib 測試可編譯（CI run 53008687390）
- crates/oh-my-moda-config/src/sandbox_placeholder.rs：MARKS 設為 pub，供 agent placeholder.rs 引用
- crates/oh-my-moda-config/src/permission_rules/d230_write_location.rs：測試移回 tests.rs 子模組，pub mod 以 #[cfg(all(test, unix))] 門控，避免 Windows 編譯失敗
- crates/oh-my-moda-config/src/permission_rules/d230_write_location/tests.rs：add/remove 拒絕符號連結目標；新建檔 0600；既有檔權限不變
- crates/oh-my-moda-config/src/permission_rules.rs：新增 permission_add_remove（供 /permissions 斜線指令與 -p 共用本機寫入目標）；add_rule_to_file 改用 create_dir_all + write + set_permissions，新建檔 0600；d230_write_location 模組門控；登記 pub mod destination
- crates/oh-my-moda-agent/src/slash_commands.rs：/permissions 與 /statusline 寫入目標改用 destination::permission_destination()
- crates/oh-my-moda-agent/src/slash_commands/registry.rs：/permissions 印級從 Unavailable 改為 Local，讓 -p 在本機執行
- crates/oh-my-moda-cli/src/commands/default/print_local.rs：新增 /permissions 本機處理（add|remove <allow|deny|ask> <rule>），錯誤訊息寫入 stderr；Answer 新增 err 欄位
- crates/oh-my-moda-cli/src/commands/default/print_stream.rs：Answer 初始化補 err 欄位
- docs/notes/swe/D-230.md：補 2027-01-01 swe-20262806 筆記（退回項目、根因、教訓）

驗收條件（REQ-322 FR-322-01/02/03、AC-322-01～04/07）：
- 專案有 omod.json 佔位時 /permissions add 寫 settings.local.json，ommd.json 不變
- .claude/settings.json 真檔、ommd.json 佔位時寫 settings.local.json，.claude/settings.json 不變
- $OMMD_SETTINGS_FILE 指定時寫該檔；cwd 下不建立 settings.local.json
- settings.local.json 是符號連結時拒寫，真實檔不變
- 新建設定檔 0600；新建時補 .gitignore

測試：config crate --lib（sandbox_placeholder、d230_write_location）；cli crate d230_sandbox_placeholder（GitHub CI，本機不跑 cargo）；均 QUICK PASS。
module_lint：OK，baseline 未調高。
PR 內不含 handoff/；不改 backlog／changelog；不合併 PR。

**暫緩合併：** lead 審查不通過，見 D-230-swe-20262800.md 最後一節（2027-01-01）
