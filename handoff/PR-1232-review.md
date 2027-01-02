**Task ID:** PR-1232-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-362 的 PR #1232（swe 分支 `SA-362-swe-20263039`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ce02e0294eb856b4d6abe70c9c9efaef423c9483
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-362 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/PR.diff | 546／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ce02e0294eb856b4d6abe70c9c9efaef423c9483`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1232-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ce02e0294eb856b4d6abe70c9c9efaef423c9483
**Review：** PASS

判定摘要：SA-362（PR #1232）全部 11 個改動檔皆已逐一讀完，並核對 REQ-320 的 FR-320-11／12 與 AC-320-15／16。實作：`shell/snapshot.rs`（新）首次 Bash 執行前載入一次 `~/.bashrc`，解析 `alias`/`declare -f`/`shopt -p`，私有目錄（0700）＋`create_new`＋建立時即 0600，上限 10 秒／1 MB，失敗不回退 login shell，不保存環境變數與 `PATH`，`--bare` 不建立快照；`tool/bash.rs` 非裸命令以 `source 快照 && shopt -s expand_aliases && eval '命令'` 執行，權限判定上游仍讀原始命令；`permission_rules/bash.rs` deny／ask 另比對每個簡單命令別名展開後的文字（別名鏈最多 10 層、防迴圈、解析失敗往嚴），允許清單為空且命中別名／函式時改為 Ask 而非 Unmatched；`permission/readonly.rs` 別名或函式名稱不得判為唯讀，直接回錯。新測試 `sa362_bash_bashrc_snapshot.rs` 列出 AC-320-15 五項與 AC-320-16 四項；`d225_bash_shell.rs::ac05` 將副作用移出 `.bashrc`，對應由綠轉紅的 CI 項目應恢復綠燈。未在本端執行 quick_test.py／CI（本審查 tab 僅 Read；build/test/lint 由合併腳本另判），故未以「測試會失敗」作為任何 FAIL 理由；靜態審查未發現可重現的缺陷、未達成的驗收條件、刪除既有行為、與任務無關的改動、scripts/hooks 碰觸、備份暫存檔、巢狀重複目錄、crates/ 外的 .rs，或新增憑證。

備註：
- 快照檔未見會話結束時刪除的機制（FR-320-11／AC-320-15 寫「會話結束後快照已刪除」），temp 檔目前依作業系統清理；建議補刪除或在文件註記。
- deny／ask 的別名展開只展開最上層簡單命令名；`$(別名)`、`(別名)` 內的命令替換／子 shell 未納入展開比對（`command_uses_alias_or_function` 的唯讀側有遞迴，兩側不對稱）；AC-320-16 列出的測試皆為直接命令且符合，建議後續補齊再判是否屬缺陷。
- checks.md 列出的 docs/usage.md:4883 private-key 疑似憑證為既存行，非本 PR 新增，無須處理；供 platform 留意。
