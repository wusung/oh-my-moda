**Task ID:** PR-707-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-151 的 PR #707（swe 分支 `D-151-swe-20262317`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d9d090ef676f3f9595661d2ede9fea795b67c9ec
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-707/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-151 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-151-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-707/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-707/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-707/PR.part-02.diff | 2116／221 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-707/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-707/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d9d090ef676f3f9595661d2ede9fea795b67c9ec`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-707-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d9d090ef676f3f9595661d2ede9fea795b67c9ec
**Review：** PASS

摘要：三份 diff 全部讀完，並對照 REQ-299 的 FR-299-01～12 與 AC-299-01～16，沒有發現阻擋合併的缺陷。本次只讀程式碼，沒有執行測試，測試結果以 CI 為準。

已核對：展開只有一個解析器，政策比對、健康檢查、`mcp login`、會話連線共用；設定原文與展開值是不同型別，展開值的 `Debug` 不印出值；憑證類清單涵蓋 FR-299-05 全表；stdio 先移除繼承的金鑰再套用 `env`；多個待核准伺服器在第一次詢問前全部顯示；ommd 沒有把設定檔的 `env` 寫進自己的行程環境，專案層的值不會混入。

未驗部分：AC-299-04 的設定檔 `env` 依交接單留給 D-145。

不阻擋合併的觀察（一）：`login.rs` 換取 token 失敗時改用 `e.to_string()`，只留最外層訊息，連線失敗的底層原因（例如憑證錯誤、連線遭拒）不再顯示。可在後續改為遮蔽後保留原因。

不阻擋合併的觀察（二）：`oauth_discovery.rs` 與 `exchange_token` 的 HTTP client 沒有像健康檢查一樣關閉 `Referer`；`url` 路徑含代入值且伺服器重新導向到其他主機時，網址可能隨 `Referer` 送出。REQ-299 沒有規定這一點，建議後續比照健康檢查處理。

不阻擋合併的觀察（三）：同時寫 `command` 與 `url` 的伺服器不受 `serverCommand` 規則限制，讀程式碼確認是既有行為，本 PR 沒有使它變差；主線最近的提交已登錄為 D-207。
