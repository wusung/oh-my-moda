**Task ID:** PR-1140-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-346 的 PR #1140（swe 分支 `D-346-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a01bc230551a67f1193c0a135ccb3183e04c7b9b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-346 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-346-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/PR.diff | 323／41 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a01bc230551a67f1193c0a135ccb3183e04c7b9b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1140-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a01bc230551a67f1193c0a135ccb3183e04c7b9b
**Review：** PASS

審查摘要：D-346（PR #1140，與 D-348 合併）：`--permission-prompts none`、`permissions.denyInsteadOfPrompting`、`auto` 模式命中 ask 規則時，`PermissionRequest` hook 現在照常執行並可核准，沒有核准才以原本方式拒絕且不開詢問畫面；多個 `allow` 採最先完成者（含其 `updatedInput`），`deny` 立即短路拒絕；`dontAsk`、fail-closed、PreToolUse `ask`、分類器未給出結果、一律詢問類損失均不由 hook 核准。已讀 REQ-309（REQ-309-hook-events.md）與 AC-309-09，逐條核對 d009_manual_reason.rs、denial.rs、permission_request.rs（agent 與 hooks 兩側）、tool_permission.rs、skill_call.rs，行為與 FR-309-13 / D-348 規格一致；CI 已在 ff3805513 與此 head 的相關 sa346_/d196_/sa043_/permissions_noninteractive/sa171_/d133_/d201_/sa133_ 與 oh-my-moda-agent/oh-my-moda-hooks 測試通過，本 PR 併入 main 後由 CI 重新驗證。

**備註：**
- SA-346.md AC-309-09 最後一行（「兩個 `allow` 依序改寫為 `m2`、`m3` → 只執行 `m3`」）係舊條文（設定順序後者勝），與 2026-12-31 REQ-309 修訂及 lead 裁決 D-348（多個 `allow` 採最先完成者、與設定順序無關）衝突；本 PR 依現行 REQ 文件實作，該 AC 條目屬 SA-346 驗收文件過時，不列為本 PR 缺陷。
- main.rs 增加 `// sa346` 與多組 `// dxxx`/`// saxxx` 測試模組分隔註解（TESTLIST 慣例，避免相鄰任務插入衝突），與 D-346 行為無關，不列為缺陷。
- docs/usage.md:4866 被自動檢查標記為「private-key」係 mTLS 環境變數 `CLAUDE_CODE_CLIENT_KEY` 的說明文（私鑰），非實際憑證，非問題。
