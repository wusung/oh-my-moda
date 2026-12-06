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

**閒置處理（使用者 2026-12-06：「swe-ommd 右邊的 pane，如果看左邊 ommd 跑太久沒動，可以考慮，派發一個工作，或是看有無最新版本更新後再跑看看」）：**
左邊 ommd 停在 `>` 提示、畫面 ≥10 分鐘沒有新內容（或推進器通知「試跑已停」）時，你負責讓它繼續試跑。swe-ommd 只是試跑，成果不進系統（AGENTS.md Status 節）。
1. 先記錄本次試跑結果到 docs/bootstrap/ommd-watch.md（做到哪、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/<task> log --oneline develop..HEAD`、卡住點）。
2. 查有沒有新版：`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 與 `sed -n 's/^bin=//p' /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session` 比較。
   - **不同（有新版）**：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-reload.sh`，貼最後一行；換版後同一個任務再跑一次（`herdr pane send-text <ommd pane> "新版 ommd 已載入，請重新執行 <原任務交接單絕對路徑>，從尚未完成的步驟繼續" && herdr pane send-keys <ommd pane> enter`），在 ommd-watch.md 記錄新舊版差異。
   - **相同**：本任務已做完或卡在同一處兩次以上 → 派下一個試跑任務（步驟 3）；只停一次、看得出卡在哪 → 可先送一次「請從 <步驟> 繼續」再觀察。
3. 派試跑任務（取代先前由 lead 派的做法，派完一行通知 lead）：
   - 選任務：backlog（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md）裡 Pending 或 In Progress、範圍小（單一 crate、有明確驗收條件）的項目；可以與 swe-N 正在做的重複。
   - `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b <TaskID>-swe-ommd /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-ommd develop`（同名已存在就換任務）。
   - `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-ommd auto`，貼最後一行。
   - 寫 `/home/ubuntu/Workspace/oh-my-moda/handoff/<TaskID>-swe-ommd.md`：任務、REQ 路徑、驗收條件，並註明「試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform」。
   - `herdr pane send-text <ommd pane> "請執行 <交接單絕對路徑>" && herdr pane send-keys <ommd pane> enter`。
   - `herdr agent prompt wD:pT "OMMD-WATCH：swe-ommd 試跑改派 <TaskID>（原 <舊 task>：<一句結果>）"`。
4. 舊試跑 worktree 不刪（lead／pm 可能要看）；同時存在超過 3 個 `*-swe-ommd` worktree 時，請 lead 決定清理。

**Notes：** 不要載入任何 skill；除「閒置處理」允許的換版、續跑提示與派工外，不對 swe-ommd 的 pane 送任何鍵或文字；swe-ommd tab 關閉後本工作結束。
