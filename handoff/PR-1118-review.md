**Task ID:** PR-1118-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-127 的 PR #1118（swe 分支 `SA-127-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 519acf52eddc004653908e61369cad863262cd6c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1118/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-127 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-127-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1118/PR.diff | 35／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1118/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1118/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `519acf52eddc004653908e61369cad863262cd6c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1118-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 519acf52eddc004653908e61369cad863262cd6c
**Review：** PASS

驗收缺口已補：專案層與 local 層的解析失敗與 notices 警告改經 `shown_path` 印完整路徑（`layer_merge.rs:494`、`:505`、`:510`，`inspect.rs:110`）。`timeout` 警告改在 `HookLayers::apply` 逐檔產生並附路徑，僅涵蓋會執行的層（`hook_policy.rs:177-181`），與原本合併後清除停用層的範圍一致。找不到執行檔、不支援事件、hook 類型、matcher 等警告在各自函式內已用 `std::path::absolute`。`docs/usage.md` 已依 PM 裁決寫明啟動檢查限 `/` 開頭的執行檔。改動檔案皆與任務相關。本次審查只讀，未執行測試；CI 結果由腳本另行判定。

**備註：**
- 整檔 JSON 損毀的 fail-closed 警告（`layer_merge.rs:435-438`）與 `tools` 鍵棄用警告（`:315-316`）在專案層與 local 層仍印相對路徑。兩者不屬「hooks 項目型別不符」，為既存行為；PR 說明的「警告一律印完整路徑」範圍寫得過寬。
- `args` 型別警告（`hook_command.rs:93-94`）仍在合併後產生，不含檔案路徑，為既存行為。
- 自動檢查列出的 `docs/usage.md:4821`（private-key）是環境變數說明文字中的 `BEGIN ENCRYPTED PRIVATE KEY` 字樣，非憑證，也不在本次 diff。
