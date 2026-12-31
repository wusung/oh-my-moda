**Task ID:** D-346
**PR:** #1140 https://github.com/wusung/oh-my-moda/pull/1140
**分支：** D-346-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-346-swe-20262775
**Head：** 3f613a58b7334f41b7569d59f78101ee2e2e7195
**標題：** 沒有人能回答時也執行 PermissionRequest hook，多個核准採最先完成者
**開立：** task_pr.py 2027-01-01 01:58:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-346
**分支:** D-346-swe-20262775

PermissionRequest hook 的兩項修正（REQ-309，D-346 與 D-348）。

## 改動
- **D-346**：沒有人能回答但有詢問時，也執行 PermissionRequest hook，並可由它核准。適用 `--permission-prompts none`、`permissions.denyInsteadOfPrompting`，以及 `auto` 模式命中 ask 規則。hook 沒有核准時照原本方式拒絕，不開詢問畫面。
- **D-348**：多個 hook 都回答 `allow` 時，採用最先完成的那一個，與設定順序無關。任一個 `deny` 仍立即拒絕。

## 安全
- 刪除根目錄、家目錄等關鍵路徑，以及一律要使用者確認的內容，hook 的 `allow` 仍然無效。
- hook 改寫參數後會重新判定；分類器沒有給出結果時，hook 不能代替它核准。
- deny 規則、`dontAsk` 模式、設定檔解析失敗時不執行 hook。沒有符合的 hook 時，判定與訊息都不變。

## 既有測試的變更
- `calls_that_are_not_asked_do_not_run_the_hook` 刪除「`--permission-prompts none` 不執行 hook」一項，因為與新條文相反，改由 `sa346_permission_unattended.rs` 涵蓋。
- `multiple_allow_take_the_last_updated_input` 依舊條文寫成，換成以完成順序控制的測試。

## 測試
Commit `ff3805513`（之後只併入 main，修正 main 帶來的 lint 錯誤；完整測試以本 PR 的 CI 為準）：

- oh-my-moda-cli `sa346_`：134 項通過（run 53003223730）
- oh-my-moda-cli `d196_`：49 項通過（run 53003690248）
- oh-my-moda-cli `sa043_`：11 項通過（run 53004018360）
- oh-my-moda-cli `permissions_noninteractive`：7 項通過（run 53004358273）
- oh-my-moda-cli `sa171_`：7 項通過（run 53004829527）
- oh-my-moda-cli `d133_`：11 項通過（run 53005412107）
- oh-my-moda-cli `d201_`：9 項通過（run 53006179402）
- oh-my-moda-cli `sa133_`：9 項通過（run 53006831910）
- oh-my-moda-hooks `--lib`：240 項通過（run 53007565188）
- oh-my-moda-agent `--lib`：1724 項通過（run 53010958537）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
