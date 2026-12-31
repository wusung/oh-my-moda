**Task ID:** PR-1034-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-346 的 PR #1034（swe 分支 `SA-346-swe-20262690`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7a20f087067e835bd64d4f9099da1f2ca3f28a93
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1034/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-346 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-346-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1034/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1034/PR.part-01.diff | 1792／111 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1034/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1034/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `7a20f087067e835bd64d4f9099da1f2ca3f28a93`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1034-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7a20f087067e835bd64d4f9099da1f2ca3f28a93
**Review：** PASS

SA-346（PR #1034，head 7a20f087067e835bd64d4f9099da1f2ca3f28a93）實現 REQ-309 批次 1c：PreToolUse continue: false／stopReason、updatedToolOutput／updatedMCPToolOutput、systemMessage。三項功能的實作與驗收條件對應如下：

- continue: false／stopReason（FR-309-06，AC-309-06）：pre_tool_hook.rs:682-685 依 verdict.stop 登記 hook_end；非 ask 路徑在 tool_call.rs:806 與 streaming.rs:751 立即登記，ask 路徑於使用者核准後才登記（tool_call.rs:820-824）；同一批全部工具執行完才結束，之後不請求模型、不執行 Stop hook；deny／exit 2 時工具不執行，exit 0/1 時照常執行，理由寫入 hold_hook_text（tool_call.rs:833-838）。
- 取代工具結果（FR-309-12，AC-309-07）：post_tool_hook/rewrite.rs（agent）依工具驗證必要欄位與型別，最後一個有效的取代生效，結構不符或非 hookSpecificOutput 位置時不採用並每次警告（警告不含欄位值）；取代只影響模型、會話紀錄、stream-json，互動畫面仍顯示原始結果，長度上限與存檔套用（bash/output.rs:896-906，read/page.rs:1059-1070）；MCP 接受任意字串／內容區塊，updatedMCPToolOutput 只對 MCP 工具，Agent／Skill 不支援；PostToolUseFailure 不取代（post_tool.rs:858-883）。
- systemMessage（FR-309-06）：PreToolUse／PostToolUse／PostToolUseFailure／Stop 各顯示一則，依設定順序；互動模式印 `<來源> says: <訊息>`（控制碼已移除）、stream-json 送 informational 事件（events.rs:226-241、stop_hook.rs:727）；不送模型、不寫會話紀錄；空白或非字串不顯示，有效的 deny 不因此失效（decision.rs:583-596、609-613）；exit 1 僅有 systemMessage 時仍算失敗，onFailure: block 照常生效。
- 合併層：merge.rs:691-694 在 swap_remove 之前彙整 end／stop_reason／system_messages，避免勝出 hook 被拿走而遺漏；system_messages 保留每個 hook 並依設定順序。

新增測試皆已納入：CLI sa346_hook_output、sa346_streaming_stop、sa346_system_message、sa346_updated_output；agent sa346_streaming_stop；agent 與 hooks 的 rewrite 單元測試。CI（head 7a20f0870）：cli sa346_ 42 過／0 失，hooks --lib 163 過／0 失，agent 整合 294 過／0 失，cli 整合 2977 過／0 失／5 略過，皆綠。

未做：prompt_id、effort 等第 2 批輸入欄位與其餘事件，已在 docs/notes/swe/SA-346.md 註明「還沒做」，合入後 SA-346 維持 In Progress，不屬本 PR 缺陷。

備註：
- docs/usage.md 已補三項說明並標註 v0.12.0 起（尚未出版），與實作一致；含「輸出過長時的限制」等已知限制。
- systemMessage 僅實作 PreToolUse／PostToolUse／PostToolUseFailure／Stop；PreCompact／SessionEnd 不在本批次，FR-309-06 規定捨訊息，無須改動。
- PostToolUse 結構不符時警告不含欄位值，符合 REQ-309 OQ-1 裁決；畫面與 model／紀錄內容分離的設計差異已在 docs/usage.md 註明。
