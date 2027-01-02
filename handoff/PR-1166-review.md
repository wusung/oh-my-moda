**Task ID:** PR-1166-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-413 的 PR #1166（swe 分支 `D-413-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 78b7b766974c9feceb305a76eb10fdf005030059
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-413 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-413-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/PR.diff | 423／447 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `78b7b766974c9feceb305a76eb10fdf005030059`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1166-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 78b7b766974c9feceb305a76eb10fdf005030059
**Review：** PASS

PR #1166（D-413，head 78b7b766974c9feceb305a76eb10fdf005030059）落實 REQ-007「附腳本的技能不直接執行」PM 裁決（2027-01-01）：使用者叫用 `/<名稱>` 與 `/skill <名稱>` 僅載入技能內文，不再直接執行 run.sh／frontmatter `script`；腳本改由模型以 Bash 執行，或以內嵌命令（`` !` ``）寫入內文，兩者皆受權限、沙箱與 managed 限制；適用互動、`-p`、`Skill` 工具、外掛與 skills.paths 所有叫用路徑。

代碼層：移除 skills.rs 的 execute_skill、retry_on_etxtbsy、resolve_script，刪除 SkillDefinition.script_path/timeout 與 DEFAULT_TIMEOUT_SECS／MAX_TIMEOUT_SECS；slash_commands 與 top_level_skill 改為僅展開內文，內嵌命令透過 Launch／ShellSkill 在模型呼叫 Bash 時才執行；binding.rs 將 CLAUDE_PROJECT_DIR／CLAUDE_SESSION_ID 併入 skill_variables；details.rs 與 plugin install 測試移除 script_path/timeout 欄位；測試 d256_positions／d320_slash_skills 調整，新增 d413_skill_script.rs（CI QUICK PASS 11/0）；docs/usage.md 與 docs/skills.md 同步更新，並補寫 docs/notes/swe/D-413.md 本輪筆記。

callsites.json 依 callsite_lint 輸出下修：agent/repo_git.rs 3→0、agent/skills.rs 1→0、slash_commands.rs 2→1、top_level_skill.rs 1→0（CALLSITE-LINT OK 58），與移除的腳本呼叫一致；此為 CI lint 失敗的修正，非無關異動。

驗收條件：與 main 無衝突（分支已兩度合併 main，checks.md 無衝突標記）；相關測試通過；合併由 pr-merge.sh 以 gh pr merge 執行，非本 tab 權限範圍。crates/ 淨刪 413 行（新增 387）符合任務說明的「大量刪除」預期，非衝突解決蓋掉主幹。

**備註：**
- docs/usage.md:4884「private-key」為自動檢查列出的預先存在項目，本 PR 未動該行，不列為本審查缺陷。
- REQ-007 裁決提及「寫入 changelog」，本分支已將 changelog 還原（由 rel-pm 維護），符合平台規則，不列為缺漏。
- 未碰 scripts/py/pr_policy.py（資源類／策略面）、憑證、備份暫存檔、巢狀重複目錄；無衝突標記；build/test/lint 最終由平台腳本另行判定（本回已見 lint OK 與 d413 QUICK PASS 證據）。
