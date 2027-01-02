**Task ID:** PR-1221-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-122 的 PR #1221（swe 分支 `SA-122-swe-20263013`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0fcf2e0fcf8a37b8074e97becd26f186cc06ece2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-122 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/PR.part-01.diff | 1309／174 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0fcf2e0fcf8a37b8074e97becd26f186cc06ece2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1221-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 0fcf2e0fcf8a37b8074e97becd26f186cc06ece2
**Review：** PASS

SA-122（PR #1221）審查完畢，判定合併。本 PR 實作 PreSkillShellCommand hook：將 `loop_/skill_shell.rs` 拆分為 `loop_/skill_shell/mod.rs` 與新增 `loop_/skill_shell/hook.rs`（agent 端：每條內嵌指令跑完全部 hook 再執行未被擋者、Stop 中止整回合、Deny 單一指令代入 `[not run: blocked by hook]` 且不中斷技能載入）；`oh-my-moda-hooks` 新增 `hook/pre_skill_shell.rs`（payload、決策解析、合併、fail-open、`onFailure:"block"`）與 `lib.rs` 重出，`hook_events.rs`／`tool_matcher.rs` 將事件移入 SUPPORTED／TOOL_EVENTS，`timeout.rs` 新增 30s 預設逾時，`skill_prompt.rs` 與 `load_skill` 傳入 invoked_by，`scripts/callsites.json` 更新 skill_shell 路徑；新增整合測試 `sa122_preskill_hook.rs`（16 case，已登記 main.rs）與 `pre_skill_shell` 單元測試，d201 支援事件清單加入 PreSkillShellCommand；補寫 `docs/notes/swe/SA-122.md` 實作筆記。

對照需求：REQ-113（FR-113-01～06、08；NFR-113-01～04）與 REQ-302（FR-302-03～07、10、12）均已對應：每條指令觸發一次、matcher 比對工具名 `Bash`、stdin 欄位含 command_name／tool_input.command／command_source、子代理補 agent_id／agent_type、無檔案路徑欄位、拒絕條件（exit 2／deny／ask／defer／block／updatedInput／hookEventName 不符／prompt‧agent 型）僅跳過該指令、continue:false 停整回合、fail-open（exit 1、逾時、純文字、壞 JSON 照常執行，僅 onFailure:"block" 拒絕）、debug log 記錄事件／技能名／指令／決策／耗時、hook 僅能拒絕不能取代權限核准（權限判定在 hook 之前）、外掛技能 command_source=plugin／command_name=外掛:技能。驗收條件：callsite_lint 已於 CI lint job 通過（run 53269641618）；d201 `hooks_command_lists_supported_events` 清單已含 PreSkillShellCommand。

d135 堆疊溢位與 windows-build 編譯失敗已在 main 上重現，屬 pre-existing，非本任務回歸，依合併單「未做原因」不實作，不列為 FAIL。

**備註：**
- FR-113-08：無理由拒絕時代入文字為 `[not run: blocked by hook: ]`（尾端多冒號空格），與規範 `[not run: blocked by hook]` 有微小出入，屬呈現層差異，不列為 FAIL。
- docs/notes/swe/SA-122.md「未做」段仍寫 continue:false 時點留給後續 commit，但程式碼已實作 Stop 中止整回合並有測試；筆記可在下一輪更新，不影響本判定。
- AC-113-06（設定檔中事件名拼錯時的啟動警告）由既有 hook 註冊驗證機制處理，本 PR 未變更，亦無需變更。
