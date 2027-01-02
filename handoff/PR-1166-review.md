**Task ID:** PR-1166-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-413 的 PR #1166（swe 分支 `D-413-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 856590832074a8b4021d833b99ac29c5c93cf6cb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-413 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-413-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/PR.diff | 460／447 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `856590832074a8b4021d833b99ac29c5c93cf6cb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1166-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 856590832074a8b4021d833b99ac29c5c93cf6cb
**Review：** PASS

摘要：PR #1166（D-413-swe-20262796，head 856590832074a8b4021d833b99ac29c5c93cf6cb）已將 main 併入分支頭端（merge commit 8565908320），與 main 可合併；合併單驗收條件（可合併、相關測試通過、由 pr-merge.sh 合併）皆可判定。實作完全符合 REQ-007 D-413 節（PM 裁決 2027-01-01）：使用者叫用 `/<名稱>`、`/skill <名稱>`、`-p` 與 `Skill` 工具皆只載入 SKILL.md 內文，不直接執行 run.sh 或 frontmatter `script`；腳本改由模型以 Bash 執行或以技能內文內嵌命令，兩者完整經權限、沙箱與 managed 設定判定。已移除 `execute_skill`、`retry_on_etxtbsy`、`resolve_script`、`SkillDefinition.script_path`/`timeout` 與 `DEFAULT_TIMEOUT_SECS`/`MAX_TIMEOUT_SECS`；頂層技能統一以 `Launch` 展開內文，並以 `warn_ignored` 僅在使用者叫用時單次提示被忽略的 `script`/`timeout_secs` 欄位。測試與文件同步更新（d413_skill_script 新增 11 測試、skills_test/d256/d320 斷言依新行為改寫、usage.md/skills.md 記載遷移寫法、scripts/callsites.json 允許次數下修為 skills.rs 0／slash_commands.rs 1／top_level_skill.rs 0）。CI 證據：quick_test run 53264000269 11 passed／0 failed；先前 lint FAIL（run 53060076011）已於本 head 的 callsites.json 修正中解決。

備註：
- 引用的 CI 僅顯示 quick_test 中 d413_skill_script 綠燈（11/0）；agent crate skills_test.rs 與 cli d256_positions/d320_slash_skills 斷言已依新行為改寫，完整 crate 測試結果未在此頭端 CI 紀錄中，建議合併後由 platform 補跑完整測試。
- 已以 `/skill load` 載入的 `.claude/skills` 技能，再以 `/名稱` 叫用時 `warn_ignored` 仍會以 `implicit_script=true` 提示 `run.sh` 不再自動執行；該來源腳本原本即不執行，提示略寬，不影響正確性。
- docs/usage.md:4884 的 CLAUDE_CODE_CLIENT_KEY 僅為 mTLS 環境變數說明文，非實際憑證，亦非本 PR 動過的區段，不列為問題。
- PR 說明已含「**大量刪除：** crates/ 淨刪 413 行」陳述，符合 merge-guard 對 crates/ 淨刪超過門檻的要求。
