**Task ID:** PR-501-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-066 的 PR #501（swe 分支 `D-066-swe-20261982`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d649008b9f0e9ac9e5ccd6737c0ec59ab909bc06
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-501/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-066 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-066-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-501/PR.diff | 227／17 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-501/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-501/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d649008b9f0e9ac9e5ccd6737c0ec59ab909bc06`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-501-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d649008b9f0e9ac9e5ccd6737c0ec59ab909bc06
**Review：** PASS

D-066 符合驗收條件。classify_tool 對 write／edit 改走 scope::classify_file_edit：讀 path（相容 file_path），相對 cwd 展開，對最長既存前綴 canonicalize 以解析 symlink，其餘部分以詞法正規化處理 `..`，無法解析時視為範圍外（fail-closed）。工作目錄集合沿用 block::working_directories（cwd ∪ user/managed/custom additionalDirectories，不含 project 層），與 REQ-172 圍欄語意一致。acceptEdits／Accept 對範圍外路徑回 Prompt，訊息對標 CC；其他類別的矩陣不變。Manual／Plan／Auto／Bypass／DontAsk 的 decide 分支都用 ReadOnly／`_` 比對，新增的 variant 不改變其行為，scope/tests.rs 的 other_modes_unchanged_for_outside_edit 已涵蓋。拿掉 ToolClass 的 Copy 後，全 crates 只有 loop_.rs 一處呼叫端，該處以值傳入 decide，無影響。測試涵蓋 cwd 內放行、cwd 外 Prompt、file_path 鍵、additionalDirectories、`../` 逃逸、symlink（目錄與檔案）。loop_/tests.rs 的修改屬行數壓縮與斷言更新，語意等價且補了 cwd 外的案例。scripts/module-baseline.json 只把 decide 基準從 115 下修到 108，對應 decide 縮小，屬任務範圍內。docs/notes/swe/D-066.md 是 swe 筆記。沒有備份檔、巢狀目錄或憑證。非阻擋備註：classify_file_edit 不展開 `~`，與 write 工具現行不展開 `~` 的行為一致；`--add-dir` 已在 PR 說明列為另案。
