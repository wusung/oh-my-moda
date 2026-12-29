**Task ID:** SA-030
**PR:** #998 https://github.com/wusung/oh-my-moda/pull/998
**分支：** SA-030-swe-20262644
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-20262644
**Head：** da0786203cd93721483f1e00cf45001982bed5db
**標題：** system prompt 附加文字可從檔案讀取
**開立：** task_pr.py 2026-12-30 02:55:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-030 第 1 部分，REQ-030）

- 新增 `--append-system-prompt-file <路徑>`，從檔案讀取要附加到 system prompt 的文字，相對路徑以啟動目錄為準。
- 與 `--append-system-prompt` 併用時，檔案內容在前、文字在後，與參數順序無關。
- 檔案不存在或讀不到時以結束碼 1 結束，不送出請求。
- 兩個附加旗標重複指定時採用最後一個，之前會報錯。
- 與 Claude Code 相同，`-file` 旗標不列在 `--help` 的旗標清單。
- 使用說明更新在 `docs/usage.md`。

## 不在本 PR（第 2 部分）

`--system-prompt`、`--system-prompt-file` 與 FR-030-07。

## 一併修正的測試

`d198_queue_edges::shrinking_below_the_threshold_keeps_everything` 在 CI 偶發失敗：回合結束前就讀到第二則訊息時，兩則會一起送出，原測試只接受分兩次送。改為兩種都接受，仍要求順序、內容正確且不重複。產品程式沒有改動。

## 測試（GitHub Actions，併入 main 之後）

cli 的 `sa030_`、`d273_`、`sa202`、`d268_`、`sa347_autocompact`、`sa351_` 與 `d198_queue_edges` 全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #998 f5fdb425e309e39ae19f80675beffe49f9c2ed99（pr_merge.py）
