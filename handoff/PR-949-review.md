**Task ID:** PR-949-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-035 的 PR #949（swe 分支 `SA-035-swe-20262556`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2e5090fba41948471e0ab1f90c1a00ef1ff533c3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-949/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-035 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-949/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-949/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-949/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-949/PR.part-03.diff | 3380／334 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-949/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-949/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2e5090fba41948471e0ab1f90c1a00ef1ff533c3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-949-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2e5090fba41948471e0ab1f90c1a00ef1ff533c3
**Review：** PASS

**審查摘要：** SA-035 第 2 段（--agent 與設定 `agent` 套用到主會話，-p 與互動模式；P1 設定鍵 `agent` 解析；P2 主會話 tools/disallowedTools 套用到 MCP 工具）。四段 diff 全讀，與 REQ-035 FR-035-05～07、09 及 AC-035-02, 10–16, 20 對應；新模組 `subagent/session_agent.rs`、`definitions/convert.rs`、`definitions/validate.rs`、`cli/session_agent.rs` 與互動/外掛拆分為純搬移重組，不夾帶行為改動。工具過濾在 `attach_mcp`、`mcp_refresh`、`init_tool_names` 與 `run_prompts` 內均套用；內建代理只限工具不改提示（FR-035-06）；未選代理不加 `You are running as agent type`（AC-035-20）；`--agent` 不存在 exit 1 且不送請求（AC-035-10）；設定 `agent` 不存在靜默忽略（AC-035-12）；`--safe-mode` 不套用代理（AC-035-19）。CI 各組於 PR head 皆 PASS，無 SKIPPED（sa035_ 54 / agent:: 36 / subagent 52 / mcp 10 / config--lib agent 4 / sa217_ 10）。

**備註：**
- AC-035-07（ommd 舊格式）：本段採 OQ-1 PM 裁決（2026-12-20，方案 B），過渡期舊格式（陣列／含 `name` 的單一物件）exit 0 並於 stderr 印一次 deprecation，下一個 minor 版本再改為 exit 1；與 REQ-035 文件中 AC-035-07 原寫（exit 1）不同，已於 PR 說明與 QA 紀錄備註說明，建議下次 REQ-035 修訂同步補寫，非本 PR 缺陷。
- 已列為範圍外／尚未覆蓋（非缺陷，不列為 FAIL）：OQ-5 `/agents` 指令（header `@<name>` 已以 b6 測試）、舊格式與 `--agents-file` 過期移除（下一個 minor）、`--resume` 四種情況完整矩陣（部分以 oq6_* 測試覆蓋，其餘留候選版部署後重驗，見 PR 說明「未覆蓋」）。
- 未觸碰資源類／策略面路徑（pr_policy.py、.github、hooks、.claude 設定、AGENTS.md 均未改；僅 scripts/module-baseline.json 下修基準）；無 crates/ 外不可編譯 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無憑證。
