**Task ID:** D-192
**PR:** #923 https://github.com/wusung/oh-my-moda/pull/923
**分支：** D-192-swe-20262547
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-192-swe-20262547
**Head：** f8190e06304c25b1ce43ff0905fba8c4bb89c5ac
**標題：** D-192 autoMode reset 僅動使用者設定檔，補 AC-067-13／16 測試
**開立：** task_pr.py 2026-12-28 14:12:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-192
分支: D-192-swe-20262547
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-192-swe-20262547
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-192-merge-platform.md；本單依據 /home/ubuntu/Workspace/oh-my-moda-wt/D-192-swe-20262547/handoff/D-192-swe-20262545.md（lead 核計：reset 三項缺陷、AC-067-13／16 缺測試）
git log --oneline main..HEAD:
f8190e063 D-192: reset 只動使用者設定檔，補 AC-067-13／16 測試
改了哪些檔與原因:
- crates/oh-my-moda-cli/src/commands/auto_mode/reset.rs：重寫，重置對象改為所有使用者設定檔（~/.ommd/settings.* 優先、~/.claude/settings.* 後援；json/yaml/yml），不再以 --settings 當兜底重置目標，managed 來源改用 managed_settings_path()（FR-067-12 / AC-067-16，修三項缺陷）。
- crates/oh-my-moda-cli/src/commands/auto_mode/tests.rs：reset 單元測試改以假 HOME 執行（AC-067-04／05），補兩使用者檔並存與 YAML 使用者檔測試。
- crates/oh-my-moda-cli/tests/it/d192_auto_mode_reset.rs（新）：6 個整合測試，真實執行 ommd auto-mode reset -y（AC-067-13 一則、AC-067-16 三則）。
- crates/oh-my-moda-cli/tests/it/main.rs：依字母序註冊 d192_auto_mode_reset。
- docs/notes/swe/D-192.md：補上本補修段落與測試／AC 對應。
驗收條件:
- AC-067-13：reset 移除使用者設定檔的 autoMode 區段，退出碼 0（兩使用者檔並存、YAML 使用者檔皆適用）。
- AC-067-16：managed 與 --settings 的 autoMode 規則重置後仍有效；--settings 檔從不被修改；無使用者設定檔時 no-op 且不建檔。
- AC-067-04／05：非互動無 -y 拒絕；無 autoMode 區段 no-op exit 0。
驗證: cargo test -p oh-my-moda-cli --test it d192 12 passed；cargo test reset lib 7 passed，it 14 passed；module_lint MODULE-LINT OK 1112；cargo check --workspace --tests 通過。
TASKPR OPEN

**已合入：** PR #923 059ff0114d53023067c288e7d61435bb2be6ba3e（pr_merge.py）
