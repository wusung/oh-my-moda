**Task ID:** SA-096
**PR:** #311 https://github.com/wusung/oh-my-moda/pull/311
**分支：** SA-096-swe-20261687
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261687
**Head：** a7f51cac85bd4f819d70a5dcab7d9e7ed47f9c53
**標題：** SA-096 Status line 實作
**開立：** task_pr.py 2026-12-18 11:02:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-096 Status line 實作（per REQ-076-statusline.md）

## 變更
- crates/oh-my-moda-config/src/settings/statusline.rs：下沉共用領域邏輯（statusLine 寫入與移除、旁站腳本產生，JSON round-trip 保留其他鍵），供 CLI 子命令與 /statusline 斜線指令共用。
- crates/oh-my-moda-cli/src/commands/statusline.rs：精簡為參數解析與輸出分派；刪除舊內建測試（邏輯已下沉至 config 庫）。
- crates/oh-my-moda-agent/src/slash_commands.rs：新增 /statusline 斜線指令（設定／移除／顯示），並列入 /help。

## 驗證
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：單元/程式庫測試全過；PTY 依賴的互動式終端測試（sa201_paste_collapse、d018_input_echo）於本沙盒失敗（prompt never appeared / 未配置偽終端），與本次改動無關。
- scripts/py/module_lint.py：MODULE-LINT OK，無新違規。

commit: a7f51cac8
