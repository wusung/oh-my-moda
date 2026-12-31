**Task ID:** PR-1074-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-139 的 PR #1074（swe 分支 `D-139-swe-20262748`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fd48837e25a59ffc3051e0398f1a4c5a84cea8b2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1074/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-139 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-139-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1074/PR.diff | 229／72 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1074/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1074/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `fd48837e25a59ffc3051e0398f1a4c5a84cea8b2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1074-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** fd48837e25a59ffc3051e0398f1a4c5a84cea8b2
**Review：** PASS

判定摘要：PR #1074（D-139-swe-20262748）共 12 個檔、229 新增／72 刪除，全部讀完。checks.md 項目皆符：無 crates/ 外 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源／策略路徑、無憑證。需求面已讀 REQ-060（ultrareview）、REQ-276（`/code-review`）、REQ-076（statusline）；本 PR 為它們共用的審查引擎與狀態列加可觀測性，未變更各自的 AC。

實作核對：
- engine.rs：`run_review`/`run_reviewers`/`verify_findings` 改為回傳 `(結果, u64)`，累計全部模型呼叫的 token（input＋output；端點未回報則 0）；空 diff 回 `Ok((Vec::new(), 0))`；驗證失敗時保留既有 findings 並回報該輪 token。命令名/輸出/去重/驗證邏輯未變。
- command.rs：`run` 回傳 `(String, u64)`，`run_ultra` 回傳 `(render_text(&report), 0)`（ultra 不彙整 token，與現有輸出完全一致）；ultra.rs 相應解構，無行為改變。
- background.rs：`Notification` 新增 `tokens: u64`，`<usage>` 輸出 `<tokens>{tokens}</tokens>`；`State` 新增 `started_at`/`running_command`，僅在 0→1 時記錄，歸 0 時清除；新增 `running_count()`/`running_elapsed()`/`running_command()`。
- mode_line.rs：`track()` 新增 `background_reviews` 參數；執行中追加 ` · code-review Ns`（或 ` · review Ns`），完成後消失；單一呼叫站 goal_command.rs 已同步改簽名，`skill_manager.background_reviews` 欄位存在且 Clone（slash_commands.rs:50,61,711）。
- print_code_review.rs 與三筆整合測試已用 `.map(|(o, _)| o)` 解構新回傳型別；background/tests.rs 新增 `running_review_is_visible_until_it_finishes` 並補 `tokens: 0` 於既有測試建構子。

符合 REQ-276 FR-276-11「背景任務列顯示審查進行中與已耗時間；完成顯示耗時」及 task notification `<usage>` 結構；`<tokens>` 為結構延伸，不違既有 AC。無刪除既有行為、無與任務無關改動、無憑證、無 unsafe/unwrap-on-user-input 可見缺陷。建置/測試/lint 之 CI 結果由腳本另判，本審查不自行執行 cargo（環境無建置工具存取）。

**備註：**
- swe 筆記（docs/notes/swe/D-139.md「修改」項）曾列 `scripts/py/ommd_screen.py`（NEW_MODE_RE 增 `code-review \d+s`／`review \d+s`、classify 判 working）並聲稱手動驗證，但本 PR diff 未包含該檔；以 diff 為準，視為筆記與實作不符的文件小瑕，不列為 FAIL，建議 follow-up 補該檔或修正筆記。
- swe 筆記聲稱 `cargo test -p oh-my-moda-agent --lib` 1549 passed、`--lib code_review` 27 passed 等本機結果，未由本審查獨立複驗；以 CI 腳本判定為準。
