**Task ID:** PR-1049-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-390 的 PR #1049（swe 分支 `SA-390-swe-20262707`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ce41e6c7d09dbd33a21abca63657fade6a524a97
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1049/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-390 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-390-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1049/PR.diff | 791／42 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1049/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1049/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ce41e6c7d09dbd33a21abca63657fade6a524a97`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1049-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ce41e6c7d09dbd33a21abca63657fade6a524a97
**Review：** PASS

SA-390（PR #1049，+791/−42，25 檔）：已逐項核對 REQ-332 第 3 批（FR-332-15～17）與 AC-332-13～17，以及平台合併單的行為裁決。skills：委派內容之後各成一則使用者訊息，順序與 Base directory 前置正確；清單與逗號字串皆可、去重後最多 32 個；找不到、disable-model-invocation、已停用與被 Skill deny 規則擋下的技能略過並警告，代理照常啟動（OQ-4：deny 不預載入，區別於 Claude Code）；技能 allowed-tools 不放寬子代理權限；內嵌命令未獲准時 `Agent` 回錯誤且不啟動子代理，獲准則執行並附輸出。omitClaudeMd：僅子代理生效，只載入 managed 層（managed 目錄的代理連 managed claudeMd 皆不載入），--agent 主會話不受影響。initialPrompt：從 agent 檔 frontmatter 解析，--agent 主會話的第一則使用者訊息前置為 `INITP\n\ngo`，子代理與恢復會話不送。程式碼面新增 preload.rs、startup.rs，parse.rs 解析三欄，claude_md_load.rs 增 restrict/load_scoped，tool/agent.rs 與 agent.rs 改用 run_delegated 與 startup::apply，files/mod.rs 處理 managed 層 None，並新增 sa390_agent_skills.rs、sa390_agent_startup.rs 整合測試；docs/usage.md 與 docs/notes/swe/SA-390.md 已更新。已確認依賴 API（Agent::load_skill_catalog、skill_prompt、run_prompts、default_agent_type、AgentType.initial_prompt、skill_rules::evaluate、files::clean）皆在基準線存在，格式寫法與既有代碼一致；平台 CI 已於該 head 通過（7729 項，sa390_* 13 項等）。未發現可重現缺陷、未達成的驗收條件、刪除既有行為、與任務無關的改動、憑證、衝突標記、巢狀重複目錄或備份暫存檔。

**備註：**
- REQ-332 表格 C2 說略過找不到/停用的技能「沒有提示」，但 FR-332-15 與平台文件規定「略過並警告一次」，且 AC-332-13 的測試斷言警告；實作以警告為準，兩處文字有出入，不列為缺陷。
- AgentType.skills/instructions 註解標註 "`--agents` JSON 不收此欄"，但 convert_items 確實會從 `--agents` JSON 讀取這兩欄；文字與程式碼略有出入，不影響本 PR 的 agent 檔 frontmatter 行為。
