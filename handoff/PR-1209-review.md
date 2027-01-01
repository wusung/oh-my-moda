**Task ID:** PR-1209-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-416 的 PR #1209（swe 分支 `SA-416-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 91a636b3fb794f5aa7405b9ad058495197504b24
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1209/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-416 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-416-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1209/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1209/PR.part-01.diff | 976／38 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1209/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1209/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `91a636b3fb794f5aa7405b9ad058495197504b24`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1209-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 91a636b3fb794f5aa7405b9ad058495197504b24
**Review：** PASS

SA-416 為本批單一任務（PR #1209，head 91a636b3fb794f5aa7405b9ad058495197504b24）。全部讀完：checks.md、files.txt、SA-416 合併單、REQ-402 需求、兩份 diff 片段。逐條核對 AC-402-01～05、FR-402-01／02／03／04／05／06／09 與 D-440：

- 標記判定：`interaction.rs listed_as_marked` 僅 JSON 布林 `true` 算標記，讀最近一次 `tools/list`（catalog.listing），字串／數字／false 均視為未標記（NFR-402-01、AC-402-02）。
- 每次呼叫都詢問，不能被放行略過：標記工具分類為 `ToolClass::AlwaysAsk`，`protected::decision` 在 default／acceptEdits／bypassPermissions／Manual 回 `Prompt`（allow 規則與 hook allow 皆生效，FR-402-02／03），`DontAsk` 回 `Deny`，`auto` 走 `auto_ask` 不送分類器（FR-402-02）。
- `--permission-prompt-tool` 回 `allow` 對標記工具轉為 `Deny`，訊息 `MCP tool requires user interaction; not supported via --permission-prompt-tool`；回 `deny` 照常；指定工具本身帶標記時由 `withhold_prompt_tool` 撤出對話工具清單，且 `call` 端在送出 `tools/call` 前以 `refuse_unapproved` 攔截（prompt_answer.rs、approver.rs、catalog.rs、mod.rs；FR-402-06、AC-402-04）。
- `dontAsk` 搭配 PreToolUse `ask`：permission.rs 新條件避免將標記工具轉為 `HookAsk`，直接拒絕（FR-402-05）。
- 執行期間標記與 session 換新：`McpSession::call` 送出前 `refresh` + `refuse_unapproved`，`before_resend` 在 header-mismatch 與 session-renewed 重送前重新列出並再次攔截（mod.rs、client.rs、http.rs，對應 d333 與 sa416 session 續約測試；REQ-402「換新後先重列、檢查後才重送」）。
- D-440：子代理與巢狀子代理沿用父會話 `--permission-prompt-tool`（`rules_for_subagents` 貸出 `approver`、`ask_prompt_tool` 的 `or_else(approver.session())`），核准工具失敗仍拒絕，核准工具不出現在主對話與子代理工具清單（agent.rs、parent_model.rs、approver.rs、catalog.rs `server_tools`）。
- 測試：sa416_ 13 項、d440_ 6 項與合併單列出的 mcp/config/agent lib 測試於此 head CI 通過；無編譯風險（`call` 已改為 4 參數，全部呼叫站與 `call_by_full_name` 皆已更新；`SessionRules` 新欄位僅透過 `default()` 建構，無欄位列舉站點）。

備註：
- docs/usage.md:4867「private-key」為既有文件內容，非本 PR 新增，非本 PR 憑證問題，不列為缺陷。
- 本審查未獨立重執 CI；PASS 判定以合併單所記此 head 上的 CI 結果為準，並未以「測試可能失敗」作為 FAIL 理由（步驟 4）。
