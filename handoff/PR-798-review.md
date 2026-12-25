**Task ID:** PR-798-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-317 的 PR #798（swe 分支 `SA-317-swe-20262362`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b78ce9a1a4f6fa0c0f1fe2cc05382c7b42f9907e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-798/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-317 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-317-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-798/PR.diff | 1053／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-798/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-798/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b78ce9a1a4f6fa0c0f1fe2cc05382c7b42f9907e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-798-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b78ce9a1a4f6fa0c0f1fe2cc05382c7b42f9907e
**Review：** PASS

審查範圍：PR.diff 全部 13 檔、checks.md 與 files.txt、REQ-073 的 FR-073-09、AC-073-09、AC-073-48，以及 SA-317 合併單。逐條核對結果：managed 逐鍵合併（`enabled`、`allowUnsandboxedCommands`、`failIfUnavailable` 依原始鍵是否存在覆寫；`excludedCommands`、`filesystem.*`、`allowedDomains` 聯集；managed 空陣列不清除下層）符合 AC-073-48；鎖定條件（優先序 managed > `--settings` > 使用者，僅 managed 或 `--settings` 的 `false` 成立）與鎖定忽略清單（`enabled`、`failIfUnavailable: false`、`excludedCommands`、`allowWrite`、`allowedDomains`、`proxy`、`SandboxNetworkAccess`／`WebFetch(domain:)` allow 規則）符合 FR-073-09；專案層 `denyRead`／`denyWrite` 保留。D-239 的 `disallowedTools` 於檔案層已由 `deep_merge` 陣列聯集，managed 再與之聯集，符合「各層聯集」。AC-073-09 與 AC-073-48 列舉的情境皆有對應的端到端測試（`sa317_sandbox_e2e.rs` 8 項，含對照組與 HOME 寫入探針）。未涵蓋項（L7 互動、`allowAllUnixSockets`）為 PR 已如實列出，且 REQ 未要求本 PR 實作。

非阻擋事項（不影響判定）：
1. `docs/notes/swe/SA-317.md` 的「未涵蓋」段仍寫 AC-073-48 的 `allowWrite`／`denyWrite` 與 L2 無端到端測試，與本 PR 新增的測試矛盾；其「324 個測試結果」與 PR 說明的 4518 passed 不一致。建議於下次修訂時更新。
2. `tests/sa317_managed_sandbox.rs` 與 `tests/sa317_sandbox_e2e.rs` 對 managed `enabled`、`allowUnsandboxedCommands` 情境有重疊，維護時可合併。
3. `layer_merge/sandbox.rs` 的 `lock_active` 另行讀取並解析 `custom`／`user` 層檔案，與 `merge_candidates` 的讀檔重複；功能正確，屬效率與維護成本。
