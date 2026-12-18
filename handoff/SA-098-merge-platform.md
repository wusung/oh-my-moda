**Task ID:** SA-098
**PR:** #313 https://github.com/wusung/oh-my-moda/pull/313
**分支：** SA-098-swe-20261690
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261690
**Head：** e59746eddba58312f56851cc7e541195cf4e221a
**標題：** SA-098 Keybindings 實作
**開立：** task_pr.py 2026-12-18 11:34:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-098 Keybindings 實作（REQ-078）

- 新增 ~/.claude/keybindings.json 資料模型與解析驗證（context、namespace:action、command:<name>、null 解除綁定、保留鍵、未知 context/action、修飾鍵拼錯、chord 解析、重複綁定）；無效 binding 被略過，不使整檔失效（FR-078-01/03/04/05/06）
- 建立 O(1) 雜湊查詢索引 (context, key) -> action (NFR-078-01)
- 新增 `ommd keybindings` 子命令建立/開啟設定檔 (FR-078-02)
- 品質閘：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 皆通過（0 失敗）

commit e59746edd（分支 SA-098-swe-20261690）

Co-Authored-By: Claude Code <noreply@anthropic.com>
