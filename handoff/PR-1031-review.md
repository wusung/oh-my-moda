**Task ID:** PR-1031-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-330 的 PR #1031（swe 分支 `D-330-swe-20262686`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7d70af8331017e980ade22aa865e1d34a34eea74
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-330 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/PR.part-01.diff | 1343／67 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `7d70af8331017e980ade22aa865e1d34a34eea74`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1031-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7d70af8331017e980ade22aa865e1d34a34eea74
**Review：** FAIL
- D-330｜實作缺陷｜FR-323-04／AC-04 未達成：同一供應商 id 跨 user 與 `--settings`（custom）層時，`merge_candidates` 對 `providers` 用 `deep_merge` 做欄位層合併（低層的 `apiKey` 會與高層的 `baseURL` 混在一起），未做「整筆採用優先順序最高的那一層、不逐欄合併」；`layers.rs:49-67` 的 `merge_providers_across_layers` 定義了卻從未被呼叫，正好是此用。反例：使用者層 acme={apiKey, baseURL}，`--settings` 只寫 baseURL 時，預期捨棄使用者層 apiKey，實作仍會沿用。
- D-330｜實作缺陷｜`url_check` 的 `host_part` 不去除 IPv6 方括號：輸入 `http://[::1]/v1` 會回 `Err`，違反 FR-323-05（http 端點允許 [::1]），並會導致 `url_check/tests.rs:331` 與 `d330_providers.rs:90` 的斷言失敗（url_check.rs:44-56）。

**備註：**
- docs/usage.md 未於本 PR 更新（FR-323-31／AC-30：須說明資料送往所選供應商與其條款、`/model` 切換後先前對話亦送往新供應商、OpenAI／OpenRouter／Ollama 範例、`providers` 僅可寫於哪些設定層、金鑰取得順序、http 僅限本機與 SSH 通道）。本 PR 列出的驗收條件未含此項，列為待補，不改變上述 FAIL。
- `headers` 在 1a 解析時被當作認得鍵；REQ-323 FR-323-40 指 1a 單獨合入時 `headers` 屬不認得鍵、應忽略並警告。無對應驗收條件，行為為超集，建議下一輪對齊。
- `merge_providers_across_layers` 與 `is_restricted_layer` 僅定義未被呼叫（前者與 FAIL-1 同根；後者 `parse.rs` 已以 inline `matches!(layer, "project" | "local")` 實作）。
