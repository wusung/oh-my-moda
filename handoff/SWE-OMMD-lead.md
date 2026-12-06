**Task ID:** SWE-OMMD（使用者 2026-12-05 決定）
**From:** coordinator → **To:** lead（wD:pT）
**使用者原話（2026-12-05，BOOT-4 驗收 PASS 後）：**「第1個 swe 用 ommd 跑，後面的還是用原本的跑」
**已備好（commit 6257813，AGENTS.md「Status」節同步）：**
- `scripts/swe-ommd-start.sh <swe-N> <worktree 絕對路徑> <user|auto>`：建 tab（cwd＝worktree 的 oh-my-moda/）、啟動 `OMD_MAX_ITERATIONS=100 ommd-moda --name <swe-N> --permission-prompts <模式>`、寫標記檔。只允許一次（第一個）；之後再執行會 SKIP，其他 swe 照舊用 moda。
- 推進器／巡邏已支援：以 `docs/coordination/.ommd-tab-<swe-N>` 辨識，看畫面判斷 idle（`>` 提示）／working／blocked（`Allow this action? [y/n]`）；推進器的催促自動改用 `pane send-text`；巡邏不會對它啟動 moda。
- 實測：臨時 pane 跑 ommd-moda → idle → 問問題中 working → 回答後 idle → /exit 後 none，判斷正確。

**請 lead（技術細節自行決定，不用問使用者）：**
1. 下一個新 swe 任務時，照 AGENTS.md 從 develop 建 worktree，改用上面的腳本開 tab（取代 `herdr tab create … && herdr pane run … moda`）。
2. 決定權限模式：`auto`（無人值守可跑，但 ommd 沒有路徑隔離）或 `user`（每次工具呼叫要人按 y，無人值守會卡住）。
3. 派工訊息改用：`herdr pane send-text <pane> "請執行 <交接單絕對路徑>" && herdr pane send-keys <pane> enter`（`herdr agent prompt` 對 ommd 無效）。
4. 已知限制：D-019（迭代上限，腳本已設 100）、issue #3（`-iutf8` 終端機中文退格結束 session；herdr pane 一般為 iutf8，送 send-text 不經退格，影響小）。ommd 讀 CLAUDE.md、hooks（git-guard 等）生效。
5. 交接單照常寫；swe 的生命週期（cargo check → commit → 合併單 → 等批次）不變。

**Notes：** 不要載入任何 skill；不用通知 coordinator。本檔由推進器規則 11 自動 commit。

**更新（使用者 2026-12-05：「把這個tab 取名為 swe-ommd，開另一個 pane 來監控這個 swe-ommd（我手動開）」）：**
- 腳本改為 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh <worktree 絕對路徑> <user|auto>`，tab 名稱固定 **swe-ommd**。
- 命名：worktree／分支 `<TaskID>-swe-ommd`，交接單 `handoff/<TaskID>-swe-ommd.md`；推進器、done-audit、tab-close 防護皆已支援此名稱；swe-ommd 佔 swe 名額（上限 2，目前 swe-1079、swe-1081 已滿，需等空位）。
- 監看 pane 由使用者手動開在 swe-ommd tab 內，不要對使用者的 pane 送鍵。

**更新 2（使用者 2026-12-05：「改為固定一個 swe-ommd，其他2個還是保持」）：**
- swe-ommd 為**常駐**：不佔 swe 名額（moda 的 swe-N 上限仍 2）、完工後不關 tab；空閒且 backlog 有 Pending 時推進器會請你派下一個任務。
- `swe-ommd-start.sh <worktree> <user|auto>`：第一次建立 tab；之後每個任務在同一個 tab 換到新 worktree 重啟 ommd（ommd 正在工作時會拒絕，等它閒置）。
- **現在就可以開**：取 backlog 下一個 Pending 任務，建 worktree `<TaskID>-swe-ommd`，執行腳本，寫 `handoff/<TaskID>-swe-ommd.md`，用 pane send-text 派工。權限模式由你決定。

**更新 3（使用者 2026-12-06：「ommd 做的事不算在進度，他有可能做不完這個事。所以單純就是拿工作來試跑。但成果不進系統」；同日：「swe-ommd 還是要用 ommd 跑。那個 tab 為的是驗證 ommd 的結果」）：**
- swe-ommd 只是**試跑** ommd：任務不算進度、可能做不完；任務本身仍由 swe-N 負責（可挑 swe-N 正在做或已完成的任務給它試跑）。
- 試跑交接單請註明：只改 `<TaskID>-swe-ommd` worktree、cargo check、commit 到自己的分支；**不寫合併單、不進批次、不改 backlog／changelog、不通知 platform**。已寫的 `*-swe-ommd` 合併單推進器判為 trial，不進批次（例：handoff/SA-197-merge-platform.md）。
- ommd 閒置 10 分鐘＝該次試跑結束：推進器請監控 pane 在 docs/bootstrap/ommd-watch.md 記錄結果，並請你派下一個試跑任務。
- swe-ommd 第一個 pane 一律跑 ommd，不得改跑 moda（08:5x 已由 coordinator 換回 ommd，session 不變）；推進器規則 12b 會自動換回／重啟。要用 moda 請另開 swe-N。
- SA-197 若需要正式完成，請另派 swe-N（swe-ommd 的成果不採用）。
