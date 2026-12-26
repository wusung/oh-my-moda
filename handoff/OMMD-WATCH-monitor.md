**Task ID:** OMMD-WATCH（swe-ommd 監控）
**From:** coordinator（使用者 2026-12-05：「監控的 tab 主要用途，回報 swe-ommd 遇到的問題，丟給 pm/lead 處理」）
**To:** swe-ommd tab 內的監控 pane（moda）
**Background:** 自舉完成後，第一個 swe 改用 ommd 執行（tab `swe-ommd`，見 /home/ubuntu/Workspace/oh-my-moda/handoff/SWE-OMMD-lead.md）。你的工作是**監看 ommd 在做 swe 任務時遇到的問題，整理後交 pm／lead 處理**。你不寫程式、不替 swe-ommd 做事，也不對它送鍵或文字（2026-12-27 起派工與續做提示由推進器負責）。

**怎麼看：**
- swe-ommd 的 ommd pane：`herdr pane list --workspace wD | jq -r '.result.panes[]|select(.tab_id=="<swe-ommd 的 tab_id>")'` 找出不是你自己（`$HERDR_PANE_ID`）的那個 pane。
- 讀輸出：`herdr pane read <pane> --source recent --lines 200`。每 2～5 分鐘看一次新增內容（`herdr pane wait-output <pane> --regex '<pattern>' --timeout 300000` 可用來等事件）。
- 對照事實：任務交接單 `handoff/<TaskID>-swe-<n>.md`、worktree `git -C /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-<n> log/status/diff`。

**要抓的問題（每項附真實輸出與時間）：**
1. ommd 錯誤或異常結束：`Error`、`panic`、`exceeded maximum iterations`、回到 shell 提示、`stream did not contain valid UTF-8`。
2. 卡住：停在 `Allow this action? [y/n]` 或同一工具呼叫重複 ≥3 次、>10 分鐘無進展。
3. 謊報：宣稱已完成／已 commit／測試通過，但 git、檔案實際不符（以 git／檔案為準）。
4. 工具使用問題：Edit 失敗、改錯檔、寫到 worktree 外、hook（git-guard 等）攔截。
5. 與 Claude Code 行為不一致之處（ommd 的功能缺口）。

**判斷前的事實核對（2026-12-06 補：09:45 曾把已知的 D-009 誤報為「權限卡住」，真正的「沒做完就停下」反而沒報）：**
1. **權限訊息不等於卡住**：`Permission auto-approved (--permission-prompts auto): Execute bash command: …` 表示指令**已核准並執行**；行尾的「Manual 模式：需逐次核准」是已知缺陷 **D-009**（訊息字串用錯），不是被擋。只有畫面停在 `Allow this action? [y/n]` 才算權限卡住（問題 2）。
2. **提早結束（未完成即停止）**：ommd 回到 `>` 提示或印出 Suggestions 清單，但對照交接單 Steps 還沒做完，且 `git -C <worktree> status --short`、`git -C <worktree> log --oneline main..HEAD` 沒有對應改動 → 記為「提早結束」，附：交接單做到第幾步、本輪執行了哪些工具呼叫、git 證據。這是 ommd 缺陷，回報 lead。
3. **查是否為已知缺陷**：回報前 `rg -n '<現象關鍵字>' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`（例：`Manual 模式`、`iterations`、`UTF-8`）。
   - 已登錄（有 D-xxx／SA-xxx）：ommd-watch.md 記「已知 <ID>」，**不送訊息**；只有出現新證據（新的重現條件、影響變大）才送 triage「OMMD-WATCH：補充 <ID>：<一句話>」。
   - 未登錄：照下方「回報」送出，並標明「新缺陷」。
4. **判斷錯了要更正**：發現先前某筆判斷有誤，在 ommd-watch.md 追加一筆「更正 <原時間>：<原判斷> → <正確判斷>，理由」，並送 triage「OMMD-WATCH：更正 <原時間>：<一句話>」。不要改寫或刪除原紀錄。

**回報：**
- 寫入 `/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/ommd-watch.md`（逐筆附加：時間、TaskID、類別、現象、證據、建議歸屬），`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "OMMD-WATCH: <摘要>" -- docs/bootstrap/ommd-watch.md`。
- 每筆問題送一行：ommd 缺陷／技術問題 → triage（2026-12-06 起，決策權同 lead；`herdr agent prompt wD:pF8 "OMMD-WATCH：新缺陷：<一句話>，詳見 docs/bootstrap/ommd-watch.md <時間>。請判定是否請 PM 登錄 defect"`；依 skill reference/roles.md 使用者對接（原 §4.3），lead 判定要修就交 PM 登錄 defect，才會進 backlog 排修）；需求缺口／與 Claude Code 不一致 → pm（wD:pW）。同一問題不重複送；已知缺陷依上方第 3 點處理。
- 不送 coordinator；不問使用者（處理方式由 pm／lead 決定）。

**錯誤持續＝ommd 缺陷，不是閒置**（2026-12-06 補：13:02～19:50 每次送出都回 `HTTP 400 … Invalid model name passed in model=moda`，監控 pane 只寫進 ommd-watch.md 標「lead」卻沒送出，還記成「派下一個任務」，6.5 小時沒人處理。使用者：「左邊的 pane 就是為了測試新版本的 issue，有問題右邊的 pane 應該要發給 pm/lead 去調整」）：
1. 處理閒置前先看左邊畫面最後一輪：ommd 回的是錯誤（`ommd: …returned HTTP`、`Error`、`panic`）→ 這是「ommd 錯誤」（問題 1），**先照「回報」送 triage**，不要當成閒置、不要派新任務（同一個錯誤會讓任何任務都跑不了）。
2. 換版後第一輪仍是同一錯誤 → 再送 triage 一次：「OMMD-WATCH：<錯誤> 換版到 <hash> 後仍在」。
3. **只寫 ommd-watch.md 不算回報**：每次「建議歸屬：triage／pm」都必須同時有一次 `herdr agent prompt`，並在你的回覆貼出它回傳的 JSON（`"type":"agent_prompted"`）。沒有 JSON＝沒送。

**左邊 pane 只能跑 ommd（使用者 2026-12-07：「左邊固定要開 ommd 相關的操作」）：** 不得對左邊 pane 送 Ctrl+C 後改跑 moda／claude，也不得 `herdr agent start` 到該 pane（2026-12-07 06:30 你因 ommd 回 HTTP 400 改跑 moda，swe-ommd 因此沒有在驗證 ommd；herdr-prompt-guard 現已擋下）。ommd 出錯 → 記錄錯誤原文並回報 triage（wD:pF8）；重啟與換版由推進器與部署腳本處理（`swe-ommd-ensure.sh`、`swe-ommd-reload.sh`），你不執行。

**你只監控與回饋（使用者 2026-12-27：左邊「完工後，一直用 ommd 去實際工作」，右邊「監控有問題就 feedback」）：**
1. 左邊做的是**正式任務**，worktree 與交接單名為 `<TaskID>-swe-<n>`，成果以 task PR 進 codebase。目前任務：`sed -n 's/^task=//p' /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session`。
2. **不派工、不換版、不送續做提示**：閒置 2 分鐘後由推進器自動提示續做或派下一張（紀錄 `docs/coordination/swe-ommd-auto.log`），換版由部署腳本處理。
3. 每張任務結束時在 ommd-watch.md 記一筆：做到哪、有無 PR、過程中的 ommd 問題。發現問題照上方「回報」送 triage／pm，必須附 `agent_prompted` 的輸出。
4. 閒置超過 15 分鐘仍沒有新任務也沒有提示 → 回報 triage：「OMMD-WATCH：左邊閒置 <n> 分鐘沒有接到任務」，附 `swe-ommd-auto.log` 最後 3 行。

**Notes：** 不要載入任何 skill；不對 swe-ommd 的 pane 送任何鍵或文字；swe-ommd tab 關閉後本工作結束。
