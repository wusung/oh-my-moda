**Task ID:** SA-172
**PR:** #667 https://github.com/wusung/oh-my-moda/pull/667
**分支：** SA-172-swe-20262283
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20262283
**Head：** 497fbef70de44361a0d8c32b09c2720792c1a07d
**標題：** Redo 圍欄涵蓋 fs、glob／grep 列舉結果、scratchpad 豁免與恢復後錯誤標記
**開立：** task_pr.py 2026-12-23 07:21:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-172（Redo）
**分支：** SA-172-swe-20262283
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20262283
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-swe-20262283.md

`git log --oneline main..HEAD`：
497fbef70 SA-172: Redo 圍欄涵蓋 fs、glob／grep 列舉結果、local 層與 scratchpad 豁免，恢復後保留錯誤標記

## 對應退回原因
- **8c 懸空連結可寫到外部**：main 已由 D-134 的 `resolve_path` 修正；本 PR 補端對端測試（單層、兩層、目錄連結＋新檔名，AC-172-15）。
- **8b 拒絕訊息缺鍵名**：同樣由 `resolve_path` 修正，補測試（權限 000 目錄、連結迴圈，AC-172-08）。目標上層不存在時改為解析最深的既存上層（FR-172-14 (b)），工作目錄內的新子目錄不再被誤擋。
- **7b glob 列出外部檔名**：以萬用字元之前的實際目錄判斷；glob 逐筆過濾結果，grep 不搜尋指向外部的檔案連結（FR-172-22、AC-172-17）。
- **13 恢復後遺失錯誤標記**：逐字稿的 tool_result 保存 `is_error`，舊紀錄視為未標記（FR-172-23、AC-172-13）。
- **`fs` 不受限制**：read／list 依 blockReads，write 依 blockWrites 與 settings 檔保護（FR-172-21、AC-172-16）。
- **local 層**：`.claude/settings.local.json` 的兩個鍵生效（AC-172-18）。
- **FR-172-09／OQ-9**：`~/.claude` 與 `~/.ommd`（程式實際使用的路徑）下 skills、plugins、rules、agents、commands、CLAUDE.md、AGENTS.md 可讀不可寫；本會話 scratchpad 可讀寫，以實際位置判斷，deny 優先（AC-172-19）。
- 參數可能被權限提示工具改寫，執行前以最終參數再判斷一次。

## 結構
判斷集中在 `config/src/block/fence.rs` 與 `block.rs`；`glob.rs`、`grep.rs` 各改一行，`fs.rs` 未改（與 D-148 並行）。

## 驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --no-fail-fast` 分四段涵蓋整個 workspace（config、agent、cli、其餘）：全部 0 failed。
- `module_lint.py`：OK；`loop_.rs` 基準 1153 → 1148。
- 驗收腳本 SA-172.sh（隔離環境，本分支 debug 執行檔）：PASS 19、FAIL 1；退回的 7b、8b、8c、13 都 PASS。

## 未做與待處理
- **驗收腳本 #10 FAIL，非本 PR 造成**：腳本預期 `-p` manual 可直接讀外部檔，D-067 起需要核准；未含本修正的較新執行檔同樣 FAIL。腳本請 qa 更新。
- 恢復後畫面：ommd 恢復會話時不重播任何歷史，所以對話畫面不顯示該筆錯誤；目前只有 `/context all` 的工具結果加註「（錯誤）」。重播歷史是獨立功能，未做。
- manual 模式下 `fs` 存取 scratchpad 仍會詢問（D-164 的決定：Write／Read deny 規則不涵蓋 `fs`），核准後可用。`fs` 的 scratchpad 豁免沒有專屬測試。
- managed 的 `permissions` 不是物件時仍由既有 fail-closed 拒絕，訊息不含鍵名（FR-172-11，不在重做範圍）。
- FR-172-10 (b)(c)、12、13、19：ommd 沒有對應功能，依 REQ 不實作。

合入後請通知 PM 以合併 sha 歸 v0.11.0。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #667 9ea27610b46171265c4021abd8770f1f6a9bfeb9（pr_merge.py）
