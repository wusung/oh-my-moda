**Task ID:** PR-1195-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-368 的 PR #1195（swe 分支 `D-368-swe-20262819`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ea93aa83ebe9d0bde856db255c151e7936078a8e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1195/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-368 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-368-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1195/PR.diff | 254／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1195/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1195/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ea93aa83ebe9d0bde856db255c151e7936078a8e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1195-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ea93aa83ebe9d0bde856db255c151e7936078a8e
**Review：** PASS

任務 D-368（PR #1195）審查摘要：
改動共 9 檔（254 加／11 刪），皆屬任務範圍；無與任務無關的改動、無備份／暫存檔、無巢狀重複目錄、無合併衝突標記、無憑證。scripts/callsites.json 為 lint 受管清單，屬任務所需下修；未碰 scripts/py/pr_policy.py（資源／策略面無）。

需求對齊（REQ-303，PM 2026-12-31 裁決）：
- FR-303-D368-1：Bash／hook／stdio MCP 保留自訂標頭 — 未動 `sensitive_command`；subprocess/tests.rs `d368_sensitive_command_keeps_custom_headers` 已斷言（AC-303-D368-1 行為對照）。
- FR-303-D368-2：ommd 內部 `git`／`gh` 不帶自訂標頭與 API 金鑰 — `repo_git.rs` 的 `command_at`（受信任分支）、`restricted`、`runs_programs`、`ignore.rs` 的 `git_ignores`／`global_ignore_path` 全改用 `internal_git_command()`（一次移除金鑰＋標頭）；`code_review/git.rs` 內部 `gh`／`glab` 走 `sensitive_command` 後再 `remove_custom_headers()`。AC-303-D368-2 以 d368_git_env.rs 兩測試斷言（git 仍保留 `ANTHROPIC_BASE_URL`）。
- FR-303-D368-3（`CLAUDE_CODE_SUBPROCESS_ENV_SCRUB`）：REQ 已明確劃歸另立任務，本 PR 不納入，非缺失。

驗收條件：callsite_lint 計數已重新平衡（subprocess.rs 4、repo_git.rs 歸零、ignore.rs 歸零、code_review/git.rs 維持 1，與 callsite_lint.py 每檔精確相等規則一致；本機 lint 已通過）；module_lint 未調高；CI lint 重跑與全套測試以 platform 最終判定為準。先前兩個缺陷（it 編譯 E0433、lint callsite 3 筆 VIOLATION）之修正 commit 皆已包含於本 head。

備註：
- docs/usage.md 未補充 FR-303-D368-1 所列「Bash／hook／stdio MCP 讀得到自訂標頭」的說明（Grep 已確認無相關內容），屬文件小錯，不列為 FAIL，建議追補。
- CI 全套（cargo test ＋ 完整 lint）結果尚未出，不作本單 FAIL 理由；PASS 後由 platform 以 merge commit 合入 main。
