**Task ID:** PR-342-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-086 的 PR #342（swe 分支 `SA-086-swe-20261744`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4e2e47c84a4663a33b715414173ea2498e30419d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-342/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-086 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-086-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-342/PR.diff | 267／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-342/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-342/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4e2e47c84a4663a33b715414173ea2498e30419d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-342-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
本 PR 僅增量新增測試與說明文件（267 新增、0 刪除），不修改程式行為，不退回既有行為。對應 REQ-066（AC-066-01～06）：clap 路由測試 8 個（args/tests.rs）驗證 mcp list/add/add-json/login --no-browser/reset-project-choices/get/remove 全數解析為 Commands::Mcp，未被 prompt 位置參數吞入互動模式；run 層測試 4 個（commands/mcp/tests.rs）驗證 add→list 伺服器可列、remove→get 回傳非零並含「找不到」、未核准伺服器顯示 Pending approval 且 list 不崩潰、reset-project-choices 清除核准狀態；add_json 測試新增 TEST_CWD_MUTEX 序列化行程全域 env::current_dir，消除 bin 目標內測試 cwd 賽跑。改動僅觸及 crates/ 內 Rust 檔與 docs/notes/swe/SA-086.md 說明，未涉 scripts／hooks／.claude／.github／AGENTS.md、無巢狀重複目錄、備份暫存檔、衝突標記、憑證，亦無 crates/ 外 .rs。merge-platform 自檢：cargo check --workspace --tests、cargo test（cli bin 179 測試、0 失敗）、module_lint 全通過；CI 仍以 release-bin 實際執行檔重驗 acceptance。無實作缺陷，無需求待釐清。
**Head：** 4e2e47c84a4663a33b715414173ea2498e30419d
**Review：** PASS
