**Task ID:** PR-1166-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-413 的 PR #1166（swe 分支 `D-413-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ab2d206cab518caa1a59b5108ac81b18efb23997
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-413 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-413-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/PR.diff | 433／444 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1166/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ab2d206cab518caa1a59b5108ac81b18efb23997`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1166-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ab2d206cab518caa1a59b5108ac81b18efb23997
**Review：** PASS

判定摘要：PR #1166（D-413-swe-20262796，17 檔，新增 433／刪除 444）實作「叫用技能不再直接執行腳本」，完全符合 REQ-007-skills.md 中 PM 裁決（2027-01-01，D-413）與驗收條件：`/skill` 與 `/<名稱>` 僅載入 SKILL.md 內文，不直接執行 `run.sh` 或 frontmatter `script`；適用路徑涵蓋互動、`-p`、`Skill` 工具、外掛與 `skills.paths`；腳本改由模型以 Bash 或內嵌命令 `!` 執行，兩者皆受權限、沙箱與 managed 設定限制；`script`、`timeout_secs` 被忽略並以 `warn_ignored` 單行警告。移除了 `execute_skill`、`resolve_script`、`retry_on_etxtbsy`、`SkillDefinition.script_path/timeout`、`DEFAULT/MAX_TIMEOUT_SECS` 及相關單元測試；新增 `ignored_script_fields`、`skill_catalog::entry_at`、`SkillManager::show_skill`；CLI 整合測試 d413_skill_script.rs 新增 11 項覆蓋（腳本不執行、警告、權限/沙箱/managed、外掛、auto_load、串流與互動模式）。crates/ 淨刪 413 行為本任務預期之程式碼刪除，merge-base＝main（90b31cd57d），無衝突，PR 說明已補「大量刪除」理由並附 docs/notes/swe/D-413.md 筆記。CI quick_test oh-my-moda-agent skill 23 項通過 0 失敗（run 53059728305），不以「測試會失敗」列為 FAIL。自動檢查無備份暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 異動；docs/usage.md:4845「private-key」係 mTLS 環境變數文件說明，非憑證，且本 PR 未觸及該行。

**備註：**
- `warn_ignored` 在模型透過 `Skill` 工具／`-p` 叫用時也會印一行警告，D-413 筆記說「只在使用者叫用時印一行」，屬設計取捨而非缺陷；REQ-007 僅要求「忽略並警告」，未限定時機。
- Changelog 未隨本 PR 更新，係由 rel-pm 維護（commit 616d550e0f 已還原），不列為合併阻礙。
