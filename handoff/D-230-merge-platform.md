**Task ID:** D-230
**PR:** #1133 https://github.com/wusung/oh-my-moda/pull/1133
**分支：** D-230-swe-20262800
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
**Head：** 46f09eec424874ce114b785e4e562557180621e2
**標題：** 同步 /permissions 改為 Local 後的不可用指令測試斷言
**開立：** task_pr.py 2027-01-01 07:30:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-230
Branch: D-230-swe-20262800
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800

本次修正：同步 /permissions 由 Unavailable 改為 Local 後的不可用指令測試斷言，使 PR #1133 review agent FAIL 三項可通過（CI run 53041012385）。

原因：
- registry/tests.rs：從 Unavailable 清單移除 /permissions（現為 Local，由 print_local 本機處理，不送模型；dashboard/互動模式不變）
- sa027_disable_slash_commands.rs：移除 /permissions 單案，always 清單僅剩 /usage-credits
- sa318_print_unavailable.rs：從不可用指令清單移除 /permissions

CI run 53008687390 以前的兩項（sandbox_placeholder/tests.rs 多一個右括號；d230_write_location 無 cfg 的 Windows 門控）已於 tree 內修正，編譯已通過。

Commits (main..HEAD):
46f09eec42 D-230: 同步 /permissions 改為 Local 後的不可用指令測試斷言
246ca874d8 D-230: /statusline 改用 writable_settings_path，新建設定檔建立時即指定 0600
629a8a2efb D-230: 修正 CI 編譯錯誤、d230 寫入測試 Windows 門控，與 -p /permissions 本機執行
675d110358 D-230: 修正 CI 編譯錯誤、d230 寫入測試 Windows 門控，與 -p /permissions 本機執行
7f22698146 D-230: 將 D-230 寫入保護測試移至獨立子模組 d230_write_location（保持 permission_rules/tests.rs ≤ 800 行）
78995fdc8c D-230: 補測試與文件（sandbox_placeholder、permission_rules、cli 整合測試）
a50d736305 D-230: 沙箱佔位檔不作 writable 目標，/permissions 寫專案本機層

驗收條件（REQ-322 AC-322-01～04/07）：
- 專案有 omod.json 佔位時 /permissions add 寫 settings.local.json，ommd.json 不變
- .claude/settings.json 真檔、ommd.json 佔位時寫 settings.local.json，.claude/settings.json 不變
- $OMMD_SETTINGS_FILE 指定時寫該檔；cwd 下不建立 settings.local.json
- settings.local.json 是符號連結時拒寫，真實檔不變
- 新建設定檔 0600；新建時補 .gitignore

測試（GitHub quick_test QUICK PASS）：
- oh-my-moda-config --lib sandbox_placeholder：7 passed
- oh-my-moda-config --lib d230_write_location：4 passed
- oh-my-moda-cli d230：4 passed
- oh-my-moda-agent --lib unavailable_commands：1 passed
- oh-my-moda-cli unavailable：22 passed

module_lint：MODULE-LINT OK 1671，baseline 未調高。

未做項目（非 CI 阻塞）：lead 審查第 9 點中的後續補測試（after_create 與 $.OMMD_SETTINGS_FILE 的 .gitignore 對照、remove 不存在規則提示測試），將在後續加強；docs/usage.md 已記載 /permissions 寫入位置。

PR 內不含 handoff/；不改 backlog／changelog；不合併 PR；不 rebase／force push。

**暫緩合併：** lead 審查不通過，見 D-230-swe-20262800.md 最後一節（2027-01-01）
