**Task ID:** PR-1151-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-400 的 PR #1151（swe 分支 `D-400-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0e1b6b1fa24674f97da4483a8c6f9e576fd2bbbc
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1151/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-400 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-400-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1151/PR.diff | 144／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1151/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1151/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0e1b6b1fa24674f97da4483a8c6f9e576fd2bbbc`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1151-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0e1b6b1fa24674f97da4483a8c6f9e576fd2bbbc
**Review：** PASS

所有驗收條件已達成：webfetch 核准選單在標題下一列顯示 `the model wants to fetch content from <主機>`（oh-my-moda/crates/oh-my-moda-agent/src/approval_prompt/dialog.rs:77-79），主機由 `fetch_host` 與 `reqwest::Url` 解析、與送出請求同一解析器（approval_prompt.rs:43-46），不含帳號密碼與埠號，解析失敗寫 `(invalid URL)`；寬畫面單列、窄畫面以 `fold_rows` 折行不省略（dialog.rs:102-105）；提示總行數超過畫面高度時在原因列前再印一次主機行，未超過只印一次（dialog.rs:92-94）；文字詢問摘要維持 `Fetch from <主機>`，透過共用 `fetch_host`（approval_prompt.rs:54），未改既有行為。REQ-307（FR-307-02、AC-307-01/02、AC-307-D400，含 PM 2027-01-01 裁決）已遵照。單元測試涵蓋真實主機顯示、帳號/埠去除、無效網址、超長主機折行、超高畫面重印（dialog/tests.rs:126-161）；端到端測試涵蓋選單內主機字串定位與核准後只發一次請求（oh-my-moda-cli/tests/it/d400_fetch_host.rs:1-58）。與 main 的衝突已在 worktree 以 `git merge main` 解決，tests/it/main.rs mod 清單依字母序保留 d378 與 d400 並存（main.rs:234）。合併單記載 quick_test oh-my-moda-cli d400_fetch_host QUICK PASS（2 項）。

**備註：**
- checks.md 列出 docs/usage.md:4846 `private-key` 命中，係預先存在、本 PR 未觸及該行（本 PR 於 docs/usage.md 僅新增 webfetch 說明列近第 42 列），不屬本任務缺陷。
- 主機行是否超過畫面高度以總列數比對（dialog.rs:92）為啟發式判斷，非逐字元換行模擬；尚未由本人獨立重跑 CI，但合併單已記載 QUICK PASS，不列為 FAIL。
