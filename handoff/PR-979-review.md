**Task ID:** PR-979-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-354 的 PR #979（swe 分支 `SA-354-swe-20262616`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** dc0e098b2a0dbd21efc65ff69db0ba2c284086f7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-979/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-354 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-354-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-979/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-979/PR.part-01.diff | 1061／36 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-979/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-979/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `dc0e098b2a0dbd21efc65ff69db0ba2c284086f7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-979-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** dc0e098b2a0dbd21efc65ff69db0ba2c284086f7
**Review：** PASS

**備註：**
- 設定層：`allowUnsandboxedCommands` 預設從 `false` 改為 `true`；`admin_disallows_unsandboxed` 僅檢查 user/custom 層寫出的 `false`，managed 層的 `false` 由既有 `lock_active` / `overlay` 處理（FR-073-09 鎖定），二者合併涵蓋 FR-073-20「使用者層、`--settings` 或 managed 任一為 `false`，專案層的 `true` 無效」。
- `unsandboxed_gate::without_broad_rules` 會把 `Bash(dangerouslyDisableSandbox:true)` 與不帶命令內容的 Bash allow 規則一併過濾；該參數規則只在 deny/ask 中生效，符合「`Bash(dangerouslyDisableSandbox:true)` 寫在 allow 也沒有作用」。
- 權限閘門：requested 時以 `Manual` 評估規則，再經 `restrict`（deny＞ask＞allow）與 `labelled`（標題加 `Run outside of the sandbox:`，不提供「不再詢問」），符合 FR-073-20 權限表與詢問畫面要求。
- `normalize` 在 pre_tool_hook 之後移除無效的參數（設定不允許或值非布林 `true`），後續僅以 `requested` 判定，命令照常在沙箱內執行，不報錯，符合 FR-073-20。
- 整合測試 `sa354_unsandboxed.rs` 14 項與單元測試均已在 CI 通過（14 passed, SKIPPED 0），未發現可重現的缺陷。
