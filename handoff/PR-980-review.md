**Task ID:** PR-980-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-347 的 PR #980（swe 分支 `SA-347-swe-20262622`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 70af98b77b221436f636ab17ac9ab98f509da176
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-980/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-347 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-980/PR.diff | 528／33 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-980/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-980/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `70af98b77b221436f636ab17ac9ab98f509da176`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-980-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 70af98b77b221436f636ab17ac9ab98f509da176
**Review：** PASS

PR #980（SA-347-swe-20262622）實作 REQ-310 批次 4（FR-310-25、FR-310-26）：壓縮期間顯示 `Compacting conversation…` 並帶經過時間、輸入訊息排隊、Esc／Ctrl+C 中止後將 `/compact` 指示或觸發自動壓縮的訊息放回輸入列、不覆蓋已有輸入、回合開始的自動壓縮中止時捨棄該回合且不寫入歷史。23 個檔案 +528/-33，皆為 docs 與 oh-my-moda-agent/oh-my-moda-cli 產品碼及測試；無 scripts／hooks／.claude／.github／AGENTS.md 改動，無備份暫存檔、巢狀重複目錄、衝突標記或憑證（checks.md 已確認）。

已對照原始碼確認引用的現有 API 均存在：bottom_bar::active/begin_turn/edit、input_queue::is_empty、paste::is_oversized、stdin_gate::push_pending/has_pending、Agent.history_recorder、HistoryRecorder::live / discard_turn / set_compacting_at_start / compacting_at_start、turn_interrupt::session_key 與 run_restorable_turn、tool_render COMPACTING_LABEL。邏輯與驗收條件對應：放回內容以 bracketed paste 編碼、多行不自動送出、輸入佇列非空或 stdin_gate 有 pending 時不放回、排隊訊息在壓縮完成後一次送出。新增 restore_input 3、turn_status 1、live_turn 1 單元測試與 sa347_compact_ui 端對端測試；PR 說明所列 sa347_ 62 / d217_ 13 / d198_ 26 / sa210_ 26 / sa118_ 10 與單元測試於 run 52532514708 皆通過。d184_approval_prompt 於 run 52537113462 的失敗已由 lead 裁決為既有測試缺陷（非 SA-347 產品碼），本 PR 首個 commit 已採「測試期間保留 Sandbox 目錄」的修正，不得以此判 FAIL。

**備註：**
- Ctrl+O 查看摘要全文尚未包含，PR 文件已標註，屬後續批次，非本批次驗收條件。
- docs/usage.md 自動壓縮小字從「失敗、中斷時對話與紀錄都不變」改為「失敗時…」，屬文件小瑕，不影響功能，不列為缺陷。
- d184_approval_prompt.rs 三筆改動與本批次產品功能無直接關係，係併入 PR #973（main 486849d35）後，為既有測試缺陷所做的修正，並已獲 lead 裁決。
