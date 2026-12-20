**Task ID:** PR-475-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-117 的 PR #475（swe 分支 `SA-117-swe-20261935`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 85d2bc3daeb6600d54b9da42d4aab41626a8bdbf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-475/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-117 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-117-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-475/PR.diff | 405／60 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-475/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-475/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `85d2bc3daeb6600d54b9da42d4aab41626a8bdbf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-475-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 85d2bc3daeb6600d54b9da42d4aab41626a8bdbf
**Review：** FAIL
- SA-117｜實作缺陷｜`accepted_programs::command_programs` 會略過開頭的 `VAR=value` 才取程式名稱，`resolve_program` 用的是 ommd 行程自己的 PATH；但 Bash 工具（tool/bash.rs:86 `sh -c`）實際執行時會套用命令內的環境變數設定。所以 `PATH=./evil git status` 會被判定成已受理的 /usr/bin/git（大小與 SHA-256 相符）而回 Allow，實際卻執行 ./evil/git。`LD_PRELOAD=./x.so git …` 同理，可以注入任意程式碼。例如在 acceptEdits 模式下，模型先在 cwd 寫入 evil/git，再用這種前綴呼叫，就能免詢問執行任意程式。這等於繞過 Redo 範圍要求的「核對 SHA-256／大小，符合時才放行」，也和 PR 說明的「保守設計」相反。修正方向：任一段帶環境變數設定前綴時回 NotAccepted（至少要涵蓋 PATH、LD_*、DYLD_*），並補測試證明 `PATH=<dir> mytool` 與 `LD_PRELOAD=… mytool` 不會自動放行。

其餘部分核對通過：權限閘門插在規則評估後、decide() 前，sandbox、REQ-248 安全閘、REQ-172 工作目錄圍欄、Auto 分類器都仍在 allow 之前或之後生效；deny／ask 規則與非 Bash 工具不受影響；含 `$(`、反引號、`<(`、`>(` 的命令，以及 `cd`、`export` 這類 builtin，都不會自動放行；CLI 搬移資料模型後行為不變；module-baseline 只把 process_tool_call 基準從 120 下修到 119，和本任務的行數變動一致。另有兩點屬設計選擇，不算缺陷：受理後的程式一旦變更，即使有 allow 規則或在 bypass 模式下也會被拒；`> file` 這類重導向沒有另外檢查，語意和 `Bash(git:*)` allow 規則一樣。
