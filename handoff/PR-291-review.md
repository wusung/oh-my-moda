**Task ID:** PR-291-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-093 的 PR #291（swe 分支 `SA-093-swe-20261647`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f76c92db6afeb0e7712e9e893953a53f0e1fc83a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-291/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-093 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-291/PR.diff | 472／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-291/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-291/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f76c92db6afeb0e7712e9e893953a53f0e1fc83a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-291-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f76c92db6afeb0e7712e9e893953a53f0e1fc83a
**Review：** PASS

審查步驟均已執行：checks.md 與 files.txt、SA-093 合併單、REQ-073 需求文件（REQ-073-sandbox.md，AC-073-01／02／04／05、FR-073-01～04、07、08、NFR-073-04）與 PR.diff 全文；並核實 `normalize_path`/`path_within`（permission.rs:126/147）、`SandboxSettings` 欄位與 `bash_deny_reason` 簽名皆存在。實作逐項對應驗收條件：`sandbox.enabled=false` 直接放行，不執行任何攔截（FR-073-08）；寫入限制以預設 cwd、系統暫存目錄、每使用者暫存目錄為可寫根，`allowWrite` 擴充，`denyWrite` 優先檢查並命中即拒（FR-073-01／02）；錯誤訊息帶被拒目標與設定鍵 `sandbox.filesystem.denyWrite` / `sandbox.filesystem`（FR-073-07、NFR-073-04）；網路僅放行 `allowedDomains` 內網域（支援 `*.example.com` 子網域比對），未列入者拒絕並指出網域（FR-073-03）；`excludedCommands` 以 `*`／完整命令／首個執行檔比對，命中者完全繞過沙箱，其餘命令仍受限（FR-073-04）。`loop_.rs` 僅新增 `bash_deny_reason` 呼叫，`shown` 與 `memory_dir` 改寫為等價縮寫，無行為改變；沙箱邏輯已拆入 `tool/sandbox.rs`，`permission_gate` 無邏輯殘缺。新增 `sandbox/tests.rs` 12 個純函式單元測試，涵蓋上述各點，無 I/O 與 OS 隔離依賴。baseline 僅下修 `loop_.rs` 1369→1368，未調高任何上限，符合 AGENTS.md 基準棘輪規則。無憑證、無備份暫存檔、無巢狀重複目錄、無衝突標記、無與任務無關的改動（`scripts/module-baseline.json` 僅為所述基準下修）。判定 PASS，可由 platform 以 merge commit 合入 main。
