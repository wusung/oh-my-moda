**Task ID:** PR-1218-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-437 的 PR #1218（swe 分支 `SA-437-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 531eabfb9098b4475bdd78ed17590170f7902d1b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1218/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-437 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-437-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1218/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1218/PR.part-01.diff | 1488／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1218/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1218/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `531eabfb9098b4475bdd78ed17590170f7902d1b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1218-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 531eabfb9098b4475bdd78ed17590170f7902d1b
**Review：** PASS

判定摘要：SA-437（PR #1218，head 531eabfb90）以 `readonly::Place.plan_mode` 與 `readonly::check(mode)` 修正 `files.rs::path` 僅在 `block_reads || !plan_mode` 時強制工作目錄邊界：Manual/d172 預設（plan_mode=false）仍拒絕 `cat ../secret.txt`、`cat ~nobody/x`、`ls -R --time-style -I <O>`、`grep -r x --include=*.txt ..` 等工作目錄外讀取，修回 d172_readonly_bash/d172_readonly_fuzz 的 35 個 CI 失敗；plan mode 下 `block_reads` 未開啟時放行工作目錄外讀取，符合 SA-437 需求。`protected_paths.rs` 傳入 `self.plan_mode.get()`，`allow.rs` 傳入 `PermissionMode::Manual`；d172_support 與 config readonly 單元測試補 `plan_mode: false`。

`block_gate.rs` 的 `apply_read_block`/`require_ask` 在 `blockReadsOutsideWorkingDirectories` 開啟時將 Bash 讀外部改為須詢問（`-p`/headless/dontAsk/denyInsteadOfPrompting/plan 直接拒絕，否則 NeedsPrompt），allow 規則、模式、PreToolUse `allow` 與分類器皆不放行，deny 訊息保留並附讀取封鎖 KEY；被擋的目錄外 `Read` 不觸發 `PermissionRequest` hook。新增 `read_block` 模組（judge/structure/words/programs/commands）與 275 行的 `sa437_read_block.rs` 端到端測試，以及 `block_gate/tests.rs` 兩原因並列的測試，與 REQ-172／REQ-304 及 CC 2.1.358 行為對齊。docs/usage.md 補 `blockReads` 下的 Bash 說明。

未在 patrol.log 看到 head 531eabfb90 的 CI PASS/FAIL 紀錄（舊 head 8fc1a82 CI FAIL 35 已由本次修正針對；merge platform 聲稱本機 d172_readonly_bash 10/10、sa437_read_block 14/14、d172_readonly_fuzz 12/12、config readonly 單元測試 104/104），建議合併前再確認新頭 CI 綠燈。

備註：
- auto 模式下若 `gate_rules` 已回傳 `AutoAsk`，`apply_read_block` 直接返回原結果，read block 在 `auto + blockReads` 下是否仍由分類器決定，未見測試涵蓋；與 PM 裁決「auto/plan 下 blockReads 詢問不交給分類器」需留意，屬推測性風險，不列為 FAIL。
- docs/usage.md:4902 的「private-key」自動檢查命中為 TLS 憑證處理步驟標題，非真憑證，亦非本 PR 改動範圍（本 PR 改 usage.md 在 2733 附近），不列為 FAIL。
