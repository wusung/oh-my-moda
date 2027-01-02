**Task ID:** SA-396
**PR:** #1144 https://github.com/wusung/oh-my-moda/pull/1144
**分支：** SA-396-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-396-swe-20262792
**Head：** e839bcb6ef22be3f85971fbc80d98d06f8b18fe7
**標題：** 互動輸入列支援游標移動與行內編輯
**開立：** task_pr.py 2027-01-02 04:39:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-396
**分支:** SA-396-swe-20262792

互動模式的輸入列支援游標移動與行內編輯，與 Claude Code 相同。

- 可用方向鍵、Home／End、單字移動與刪除等按鍵，在文字中間插入與刪除；多行內容可上下移動。
- 短貼上變成一般文字，可以逐字編輯；長貼上仍折疊成佔位符，送出時使用完整內容，不再以文字比對展開。
- 貼上內容含控制字元時照原樣當作文字處理，不會觸發按鍵或提早結束貼上。
- 詢問選單的文字欄位使用同一套編輯。
- 已知限制：同時有折疊貼上與打出的控制字元時，會合成一段。

## 測試

Commit `eca0b4486`（其他相關測試由本 PR 的 CI 執行）：

- oh-my-moda-ui `--lib`：146 項通過（run 53194925822）
- oh-my-moda-cli `--lib`：327 項通過（run 53195105947）
- oh-my-moda-cli `sa396_`：21 項通過（run 53195330354，測試本身 21 passed；後續 quick_test 因 git safe.directory 權限導致 QUICK FAIL cancelled，非測試失敗）
- oh-my-moda-cli `sa201_`：11 項通過（run 53196122978）

## 本次衝突解法（與 main 合併）

PR #1144 與 main 衝突，已用 `git merge main` 併入 main 並重推，衝突檔三份，兩邊功能均保留、未放寬既有斷言：

1. `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：HEAD 有 sa396_field/keys/paste/rows/support/turn 六個模組，main 僅 `// sa396` 註解；合併後保留註解並依字母序一行一筆登記六個模組。
2. `oh-my-moda/crates/oh-my-moda-ui/Cargo.toml`：HEAD 新增 `unicode-segmentation = "1"`，main 該區為空；合併後保留 `unicode-segmentation` 與既有 `unicode-width`。
3. `oh-my-moda/crates/oh-my-moda-ui/src/lib.rs`：HEAD 新增 `pub mod line_editor`，main 新增 `pub mod picker`；合併後兩者皆保留，依字母序排列。

`module_lint.py`：MODULE-LINT OK。本機不跑 cargo，全部測試由 GitHub CI 最終判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
