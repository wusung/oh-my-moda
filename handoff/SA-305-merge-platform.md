**Task ID:** SA-305
**PR:** #1205 https://github.com/wusung/oh-my-moda/pull/1205
**分支：** SA-305-swe-20262897
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262897
**Head：** c4fd3e153205d1fa31a0685701e80aa93591371a
**標題：** Redo AC-287-13 待 qa v0.11.0 正式版前單獨重跑，程式碼已合入 main
**開立：** task_pr.py 2027-01-01 12:54:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-305（Redo：驗收失敗退回）
**分支：** SA-305-swe-20262897
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20262897
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-swe-20262897.md
**Commits（main..HEAD）：**
- c4fd3e153 SA-305: Redo 記錄驗收退回原因並確認程式碼已合入 main

## 退回原因（逐條對應）

驗收檔 docs/acceptance/SA-305.md PM 判定（2027-01-01）：ACCEPTANCE FAIL。AC-287-13（真實模型，MCP tools/list 接線）未執行通過；本回合（2026-12-27，部署 14de914c0）僅以 127.0.0.1 stub 驅動 SA-321／SA-323，未執行 SA-305 真實模型測試，沒有通過驗收證據，不得標 Done。分類：需求待釐清／實作缺陷。

## 本 Redo 的修正（範圍規則：只修本任務的問題）

- 程式碼：PR #605（2a608aca6，SA-305 剩餘範圍：tools/list 分頁、工具名正規化、同名衝突、名稱長度上限、list_changed、平行啟動、移除通用 mcp 工具）已合入 main；worktree 等於 main（git log main..HEAD 僅本筆記 commit），無額外程式碼需修改。
- 筆記：docs/notes/swe/SA-305.md 追加 `## 2027-01-01 swe-20262897 Redo` 節，記錄退回原因、根因、教訓。

## 不實作的條件（屬 qa／PM 排程，非本 Redo 程式碼缺陷）

- AC-287-13 真實模型測試：依 SA-305-acceptance-scripts-qa.md，由 qa 在 v0.11.0 最後一個 rc 部署後、正式版前單獨重跑，結果寫進 docs/acceptance/SA-305.md；不沿用 main a2a866d62 的臨時通過結果；SKIP 或沒有結果不算通過。本 Redo 不執行。

## 驗收條件
- 工作 tree 等於 main（無殘留分支、未 commit 改動）：符合。
- 本機 cargo check 通過：QUICK PASS local c4fd3e153。
- GitHub quick-test sa305：17 passed / 0 failed（run 53090834683）。
- AC-287-13 通過前 SA-305 不得標 Done（backlog 註記）。

## 後續

推進器開 review；merge-guard／CI／review 通過後由 platform 以 pr-merge.sh 合入 main。
