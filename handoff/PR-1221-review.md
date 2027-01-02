**Task ID:** PR-1221-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-122 的 PR #1221（swe 分支 `SA-122-swe-20263013`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8a9e797cda40432e015246ddd457f49b78bec364
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-122 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/PR.part-01.diff | 1268／174 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1221/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8a9e797cda40432e015246ddd457f49b78bec364`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1221-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 8a9e797cda40432e015246ddd457f49b78bec364
**Review：** PASS

SA-122 全部驗收條件已達成，無可重現缺陷。callsites.json 已把 skill_shell.rs（2 處）改為 skill_shell/mod.rs，callsite_lint 登記齊全；skill_shell 拆分為 mod.rs（權限判定與執行）與 hook.rs（PreSkillShellCommand 接線），邏輯與原檔一致，並在權限判定後、執行前對每條內嵌指令逐一跑全部 PreSkillShellCommand hook；hook 事件已加入 SUPPORTED 與 TOOL_EVENTS、移出 UNSUPPORTED，並設 30 秒預設逾時。REQ-113（FR-113-01～08、AC-113-01～04、06、07）與 REQ-302（FR-302-11 hook 接點）的 payload 欄位、拒絕/放行/失敗開放（onFailure:"block" 才阻擋）、continue:false 停回合、錯誤訊息帶指令與 hook 來源、外掛技能 command_source=plugin 皆已實作，並有對應單元測試（pre_skill_shell/tests）與整合測試（sa122_preskill_hook、d201 支援事件清單）。本地驗證（cargo check/clippy/callsite-lint/module-lint）依合併單所述通過；CI 最終 pass/fail 以平台 merge-guard 判定為準。

**備註：**
- skill_prompt 傳入 invoked_by="user"（/`名` 斜線指令路徑），load_skill 傳入 "claude"/"other"（Skill 工具／子代理），與 CC 2.1.358 實測約定一致；僅記錄設計取捨，非缺陷。
- PASS 後非資源類／策略面路徑，由 platform 以 merge commit 合併，無需使用者在 GitHub 操作。

**沿用判定：** 舊 head 8a9e797cda40432e015246ddd457f49b78bec364 的 PASS 沿用於新 head 5fb23189331f8fc680d7130c6acb31a3e71f2658（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。

**沿用判定：** 舊 head 8a9e797cda40432e015246ddd457f49b78bec364 的 PASS 沿用於新 head deefec1f74c28208c563255e38b203573a4196f0（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。

**沿用判定：** 舊 head 8a9e797cda40432e015246ddd457f49b78bec364 的 PASS 沿用於新 head 1f5ba7f3b30215aa54a4c7ef2bd39c44db26121a（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。

**沿用判定：** 舊 head 8a9e797cda40432e015246ddd457f49b78bec364 的 PASS 沿用於新 head c497026d018faa443652ec9019f12f6745453d34（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。
