**Task ID:** D-230
**PR:** #1133 https://github.com/wusung/oh-my-moda/pull/1133
**分支：** D-230-swe-20262800
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800
**Head：** 8dcde0af3eb5fba233d833c12d18be2dfd666644
**標題：** 同步 /permissions 改為 Local 後的不可用指令測試斷言
**開立：** task_pr.py 2027-01-02 08:33:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-230
Branch: D-230-swe-20262800
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-230-swe-20262800

本次修正：合併 main 解決 PR #1133 與 main 的衝突（tests/it/main.rs d230 模組註冊），並同步 /permissions 改為 Local 後的不可用指令測試斷言，使 CI 編譯錯誤、Windows 門控與 review agent FAIL 三項皆通過；重推同一張 PR #1133 重新 review。

原因：
- CI run 53008687390：sandbox_placeholder/tests.rs 句尾多右括號（config crate lib 測試無法編譯）；d230_write_location.rs 無條件 use std::os::unix::fs 且 permission_rules.rs 無 cfg 的 pub mod，Windows 編譯失敗（已於 tree 內修正）。
- CI run 53041012385：unavailable_commands_are_exactly_these、sa027_disable_slash_commands、sa318_print_unavailable 三斷言仍期待 /permissions 為 Unavailable（已於 46f09eec42 移除，/permissions 現為 Local，由 print_local 本機處理）。
- 本輪：git merge main 解決 tests/it/main.rs 衝突（保留 mod d230_sandbox_placeholder），commit df3859e08a；筆記同一個 commit。

Commits (main..HEAD):
df3859e08a D-230: 合併 main 解決 tests/it/main.rs d230 模組註冊衝突，保留 d230_sandbox_placeholder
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
- oh-my-moda-config --lib sandbox_placeholder：7 passed（run 53117417527）
- oh-my-moda-config --lib d230_write_location：4 passed（run 53117666604）
- oh-my-moda-cli d230：4 passed（run 53117896340）
- oh-my-moda-agent --lib unavailable_commands：1 passed（run 53118225048）
- oh-my-moda-cli unavailable：22 passed（run 53118474457）

module_lint：MODULE-LINT OK 1694，baseline 未調高。

未做項目（非 CI 阻塞）：lead 審查第 9 點中的後續補測試（after_create 與 $.OMMD_SETTINGS_FILE 的 .gitignore 對照、remove 不存在規則提示測試），將在後續加強；docs/usage.md 已記載 /permissions 寫入位置。

PR 內不含 handoff/；不改 backlog／changelog；不合併 PR；不 rebase／force push。

**暫緩合併：** lead 審查不通過，見 D-230-swe-20262800.md 最後一節（2027-01-01）
