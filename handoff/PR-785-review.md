**Task ID:** PR-785-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-256 的 PR #785（swe 分支 `D-256-swe-20262376`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 63974e232aceead9e481f9543323f3fd22e4087c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-256 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-256-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/PR.part-02.diff | 3218／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `63974e232aceead9e481f9543323f3fd22e4087c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-785-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 63974e232aceead9e481f9543323f3fd22e4087c
**Review：** PASS

已讀完三段 diff 與 REQ-328，未發現可重現的缺陷。攔截判定、拒絕訊息、安裝與核對、沙箱唯讀掛載、Write／Edit 拒寫、doctor 狀態均與 FR-328-01～16 相符。Bash（含沙箱）與技能腳本都經 `config/src/shell.rs`；hook、statusLine、stdio MCP、外掛安裝依規格不套用。本審查只做靜態閱讀，未執行測試。

**備註：**
- `d256_program.rs` 的 `path_first` 註解寫「ommd 還沒有把設定檔的 env 套用到命令」，併入 main 的 D-145 後已過時。AC-328-09 的「設定檔 env 設 PATH」沒有端到端案例；依程式（`shell.rs` 的 `clean_env` 讀行程的 PATH）推斷成立，建議 rc 驗收補測。
- AC-328-16（macOS）、noexec 實機、NFR-328-01 與 AC-328-15 的時間量測尚未驗證，依合併單留待 rc。
- REQ-328「相依與里程碑」要求寫入 changelog（PATH 多一個目錄、`which rm` 結果改變），本 PR 的改動檔案不含 changelog，出版時需補。
- 合併單回報 `ac050_05_settings_env_does_not_enable_restricted` 在 main `572c1f6dc` 同樣失敗，屬既存問題，需 lead 另排；本審查未重跑。
- 合併單末段仍有「暫緩合併」行（解除條件：#783、#804 合入 main 後由 lead 移除）。本審查未查證該條件，合併前由 lead 或 platform 確認。
- 攔截程式無法執行（例如 noexec）時，失敗結果不快取，每個命令都會重新比對並試跑；只影響該環境的耗時。
