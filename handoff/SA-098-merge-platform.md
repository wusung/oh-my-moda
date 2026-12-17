**Task ID:** SA-098
**PR:** #277 https://github.com/wusung/oh-my-moda/pull/277
**分支：** SA-098-swe-20261608
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261608
**Head：** 599952e7876e7f43f5863034b2c3d334e5b329c1
**標題：** SA-098: 實作 Keybindings
**開立：** task_pr.py 2026-12-17 19:02:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-098 Keybindings（REQ-078）

## 變更摘要
在 ommd 中實作使用者自訂快捷鍵（~/.claude/keybindings.json），依 REQ-078 FR-078-01～08、AC-078-01～07、NFR-078-01～03。

## 新增檔案
- crates/oh-my-moda-config/src/settings/keybindings.rs：keybindings 設定區段（$schema/$docs、{ context, bindings } 結構、null 解除綁定）、按鍵解析（修飾鍵 ctrl/shift/alt/meta、chords 空白分隔、大小寫不敏感）、保留鍵檢查（Ctrl+C/D/M/[/I/H、Caps Lock）、未知 context/action 跳過並警告、重複綁定警告、O(1) 雜湊索引 KeybindingsIndex
- crates/oh-my-moda-config/src/settings/keybindings/tests.rs：解析、保留鍵、未知 context/action、chord、null 解除綁定、索引查詢等單元測試
- crates/oh-my-moda-cli/src/commands/keybindings.rs：/keybindings 子命令（產生/開啟 ~/.claude/keybindings.json、解析驗證並逐條列出警告，不使檔案失效）
- crates/oh-my-moda-cli/src/commands/keybindings/tests.rs：範本合法性、警告與條目摘要測試

## 修改檔案
- crates/oh-my-moda-config/src/settings.rs：將 KeybindingsSettings 遷入 settings/keybindings.rs 並登記模組
- crates/oh-my-moda-cli/src/commands/mod.rs、args.rs（Commands enum）、app.rs（分派）：登記 keybindings 子命令
- scripts/module-baseline.json：下修（settings.rs 行數縮小；module_lint 無新違規）

## 驗收
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0
- python3 -I scripts/py/module_lint.py：LINT_EXIT=0，未引入新違規
- commit 訊息含 SA-098（599952e7）

不合併、不直接執行 gh、不移除 worktree；merge 由 pr-merge.sh / CI / review 判定。
