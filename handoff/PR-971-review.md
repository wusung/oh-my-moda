**Task ID:** PR-971-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-146 的 PR #971（swe 分支 `D-146-swe-20262612`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 75a08df16e43e62b4343ff4903f137570ae4b8c5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-971/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-146 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-146-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-971/PR.diff | 189／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-971/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-971/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `75a08df16e43e62b4343ff4903f137570ae4b8c5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-971-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 75a08df16e43e62b4343ff4903f137570ae4b8c5
**Review：** PASS

判定摘要：D-146（PR #971，head 75a08df16，9 檔 189+/9-）只改設定合併與文件。較高層的 `model` 字串只覆寫模型名稱，較低層物件的 `endpoint`/`api_key` 與來源保留；未放寬 REQ-292（專案層端點＋使用者層金鑰、未信任、非 loopback 仍拒絕送出，FR-292-01 未變更）。`layer_merge/model_string.rs` 的 `prepare`/`restore` 與 `layer_merge.rs` 合併迴圈串接正確：字串僅在低層已有 model 物件時退化為 `{"name": ...}`，否則原樣合併；失敗層（fail_closed）在 `prepare` 與 `top` 更新之前即 `continue`，不寫入 `bare_model` 狀態；`from_bare_string` 由最高優先可解析層的寫法決定，與別名解析（`resolve_model_alias` 僅於 `from_bare_string=true` 時展開 `opus`/`sonnet`/`haiku`）配合。測試方面，`d113_endpoint_trust.rs` 改 `pub(crate) mod support` 為 d146 整合測試跨模組引用（必要且最小）；`tests/it/main.rs` 依字母序註冊 `mod d146_model_string`；新增 d146_model_string.rs (A～E) 與 model_string/tests.rs (#1～#6)，並將 model_origins 既有測試改為 `bare_string_model_keeps_lower_origins`，與驗收「較高層字串只換名稱，低層端點/金鑰/來源保留」一致。PR 合併單記載的 CI（run 52483464735）：--lib settings 345、d100_ 1、d146_ 5、d113_ 33 項通過；d146_ 修正前 5 項失敗、修正後皆通過。本審查未獨立跑 cargo，以上測試結果以 PR 記載與推進器 CI 紀錄為準；build/test/lint 最終之合入門檻由推進器腳本另行判定。

備註：
- docs/usage.md 增加「v0.12.0 起…」行為變更說明，屬文件敘事，版號未於本 PR 另行對照，不影響合併判定。
- docs/notes/swe/D-146.md 為 swe 筆記，不編譯、不影響行為。
- 無明顯正確性缺陷、未達成驗收條件、安全或資料遺失問題、與任務無關的改動、憑證或 crates/ 外不可編譯的 .rs。
