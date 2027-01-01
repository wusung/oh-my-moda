**Task ID:** PR-1164-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-382 的 PR #1164（swe 分支 `D-382-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2f07b91011078dddc9a7bf5d63ba0dc5c2c9f5d2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1164/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-382 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-382-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1164/PR.diff | 428／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1164/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1164/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2f07b91011078dddc9a7bf5d63ba0dc5c2c9f5d2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1164-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2f07b91011078dddc9a7bf5d63ba0dc5c2c9f5d2
**Review：** PASS

改動符合 D-382 驗收條件：`repo_git.rs::command_at` 可信分支以 `GIT_CONFIG_KEY_*` / `GIT_CONFIG_COUNT` 傳入 `core.fsmonitor=false`、`core.hooksPath` 與設定式 hook 停用，保持 `git <子命令>` argv 不變；`gh`/`glab` 的 `restrict_tool_at` 將覆寫接在使用者既有 `GIT_CONFIG_*` 之後；`git_install.rs` 的 `git clone` 直接加同一組 `-c` 覆寫。d114 受信任對照組已調整為「fsmonitor/hook 不再出現」，d235/d249 的假 git 參數位置回歸正確；新增 d382_fsmonitor（5 項）與 d385_hooks（4 項）整合測試；`oh-my-moda-agent --lib repo_git` 13 passed, 0 failed。以上於 head `2f07b91011` 本機與 GitHub quick_test 已通過；`scripts/callsites.json` 已同 commit 改為 4 筆並補說明。其餘 callsite-lint、module_lint、shell、doc-refs 與 CI 全套由流程腳本另判，未由本 review 執行。

**備註：**
- `config_hooks()` 讀取設定回非 0/1 結束碼時會使該 git 命令回傳 `RepoRunsPrograms` 而不執行；這是 D-382.md 載明的設計（讀取設定失敗不執行 git），屬 edge-case 行為變更，非 regressions。
- 設定式 hook（`hook.<名>.command`）需 git ≥2.54 的 `--config-env`；本機 git 2.53 僅驗證參數有帶上，未實際驗證停用效果（D-382.md 已列為已知限制）。
- `git_install.rs` 的 `git clone` 不走共用入口，直接加 `-c` 覆寫，與 D-382.md 一致，但未由本批測試直接覆蓋。
- checks.md 列 `docs/usage.md:4880` 疑似憑證：實為 mTLS 環境變數說明（`/path/to/client.pem` 為範例），非真實憑證，亦不在本次更動範圍內，不列為缺陷。
