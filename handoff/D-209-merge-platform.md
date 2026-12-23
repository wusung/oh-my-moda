**Task ID:** D-209
**PR:** #717 https://github.com/wusung/oh-my-moda/pull/717
**分支：** D-209-swe-20262327
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-209-swe-20262327
**Head：** 14fc32d23e003629e391e09b17bee59553a43c2c
**標題：** D-209: command hook 的 args 生效
**開立：** task_pr.py 2026-12-23 16:57:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-209
**分支：** D-209-swe-20262327
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-209-swe-20262327
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-209-swe-20262327.md

## 問題
設定檔的 command hook 設了 `args` 時，ommd 只執行 `command`，參數全部遺失。靠參數決定行為的把關 hook 會放行。

## 改動
- 有 `args`（包括 `[]`）時不經 shell 直接執行 `command`，每個元素是一個參數。只代換 `${CLAUDE_PROJECT_DIR}`（會話起始目錄），其他 `$名稱` 保持原文。沒有 `args` 時行為不變。
- `args` 不是字串陣列（包括 `null`）時，該 hook 不執行，載入時警告，依 hook 失敗處理；`onFailure: "block"` 時擋下。警告、訊息與除錯紀錄都不含參數內容。
- 建立子程序的部分抽到 `hook/spawn.rs`，兩種寫法共用 stdin、金鑰移除、程序群組、心跳與逾時處理。
- 移除 D-201 對 `args` 的暫時警告、對應測試與說明（依 `hook_args.rs` 檔頭的清單）。
- `docs/usage.md` 新增「Hook 參數」一節。

不含：外掛的 hook（SA-348）、hook 決策（D-196）、`CLAUDE_PROJECT_DIR` 環境變數（FR-311-06，SA-348）。

## Commit
- 1a7bf3665 D-209: command hook 的 args 生效
- 14fc32d23 D-209: 併入 main，移除 D-201 對 args 的暫時警告

## 驗證
- 修正前，新的端對端測試 7 個中有 6 個失敗；修正後全部通過。
- 併入 main 後：`cargo check --workspace --tests` 通過；整個 workspace 的測試分組執行，0 失敗；module lint 通過。
- 驗收 L1～L5 的對應測試見派工單 Reply。

**已合入：** PR #717 236a6cbde682ce64e9dd04fa0f3ed8b86144509a（pr_merge.py）
