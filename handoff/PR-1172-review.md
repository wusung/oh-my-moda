**Task ID:** PR-1172-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-429 的 PR #1172（swe 分支 `D-429-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f7ef2d4d6e99aa40108eba448af6c4ba3714e2a4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1172/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-429 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-429-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1172/PR.diff | 204／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1172/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1172/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f7ef2d4d6e99aa40108eba448af6c4ba3714e2a4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1172-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f7ef2d4d6e99aa40108eba448af6c4ba3714e2a4
**Review：** PASS

審查摘要：D-429 將 `~/.claude.json` 與舊檔 `~/.claude/mcp.json` 併入 `~/.ommd.json` 已有的沙箱受保護清單（policy.rs `protected()`），任何 `allowWrite`（含明列該檔本身）下皆唯讀，不能改寫、建立或改名；新增 d429_user_mcp_config.rs 四項測試（d429_claude_json / d429_legacy_mcp_json / d429_ommd_json / d429_mcp_add_outside_the_sandbox_still_writes）覆蓋寫入、改名蓋過、移開與 mkdir 後寫入，並對照沙箱外 `ommd mcp add --scope user` 照常寫入 ~/.claude.json；docs/usage.md 同步說明三個 MCP 設定檔均不可當作命令寫入目標。變更符合 D-429 兩項驗收條件；未發現明顯正確性缺陷、刪除既有行為、憑證、衝突標記或與任務無關的功能改動。檢查項目（crates/ 外檔案、巢狀目錄、備份暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md、資源與策略路徑）皆無例外；checks.md 列出的 docs/usage.md:4865 私密鑰命中位於改動區間外（改動約第 1926 行），屬既存內容，非本 PR 引入。

備註：
- PR 併入 TESTLIST 測試清單分隔行（// dXXX／// saXXX 註解）與由 main 衝突解決帶入的模組宣告（d420_session_start_long、sa415_param_rules），屬提交流程正常內容，非功能缺陷。
- d429_mcp_add_outside_the_sandbox_still_writes 的執行端口與行為以 CI 建置／測試結果為準；本判定不覆蓋 CI，CI 由 merge-guard 腳本另行判定。
