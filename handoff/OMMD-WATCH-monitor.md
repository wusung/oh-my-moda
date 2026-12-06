**Task ID:** OMMD-WATCH（swe-ommd 監控）
**From:** coordinator（使用者 2026-12-05：「監控的 tab 主要用途，回報 swe-ommd 遇到的問題，丟給 pm/lead 處理」）
**To:** swe-ommd tab 內的監控 pane（moda）
**Background:** 自舉完成後，第一個 swe 改用 ommd 執行（tab `swe-ommd`，見 /home/ubuntu/Workspace/oh-my-moda/handoff/SWE-OMMD-lead.md）。你的工作是**監看 ommd 在做 swe 任務時遇到的問題，整理後交 pm／lead 處理**。你不寫程式、不替 swe-ommd 做事、不對 swe-ommd 送鍵。

**怎麼看：**
- swe-ommd 的 ommd pane：`herdr pane list --workspace wD | jq -r '.result.panes[]|select(.tab_id=="<swe-ommd 的 tab_id>")'` 找出不是你自己（`$HERDR_PANE_ID`）的那個 pane。
- 讀輸出：`herdr pane read <pane> --source recent --lines 200`。每 2～5 分鐘看一次新增內容（`herdr pane wait-output <pane> --regex '<pattern>' --timeout 300000` 可用來等事件）。
- 對照事實：任務交接單 `handoff/<TaskID>-swe-ommd.md`、worktree `git -C /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-ommd log/status/diff`。

**要抓的問題（每項附真實輸出與時間）：**
1. ommd 錯誤或異常結束：`Error`、`panic`、`exceeded maximum iterations`、回到 shell 提示、`stream did not contain valid UTF-8`。
2. 卡住：停在 `Allow this action? [y/n]` 或同一工具呼叫重複 ≥3 次、>10 分鐘無進展。
3. 謊報：宣稱已完成／已 commit／測試通過，但 git、檔案實際不符（以 git／檔案為準）。
4. 工具使用問題：Edit 失敗、改錯檔、寫到 worktree 外、hook（git-guard 等）攔截。
5. 與 Claude Code 行為不一致之處（ommd 的功能缺口）。

**回報：**
- 寫入 `/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md`（逐筆附加：時間、TaskID、類別、現象、證據、建議歸屬），`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "OMMD-WATCH: <摘要>" -- docs/bootstrap/ommd-watch.md`。
- 每筆問題送一行：ommd 缺陷／技術問題 → lead（`herdr agent prompt wD:pT "OMMD-WATCH：<一句話>，詳見 docs/bootstrap/ommd-watch.md <時間>"`）；需求缺口／與 Claude Code 不一致 → pm（wD:pW）。同一問題不重複送。
- 不送 coordinator；不問使用者（處理方式由 pm／lead 決定）。

**Notes：** 不要載入任何 skill；不對 swe-ommd 的 pane 送任何鍵或文字；swe-ommd tab 關閉後本工作結束。
