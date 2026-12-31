**Task ID:** PR-1153-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-418 的 PR #1153（swe 分支 `D-418-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 07cc12b0f66b3e179f5b2edd8c9990efcbc23c86
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-418 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-418-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/PR.diff | 182／446 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `07cc12b0f66b3e179f5b2edd8c9990efcbc23c86`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1153-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 07cc12b0f66b3e179f5b2edd8c9990efcbc23c86
**Review：** PASS

D-418 符合交接單做法與 REQ-121 的 PM 修訂（2027-01-01）：`crates/` 內 `skill.install` 只剩 `report_install_commands` 一處使用，只寫 stderr 並經 `printable`；目錄、zip／網址、git 安裝與 `plugin update` 都經過它；`--json` 兩欄固定 `false`。移除的測試都只測已刪除的執行點或由 d276 案例承接。此結論來自靜態審查，build／test／lint 由腳本另外判定。

**備註：**
- `docs/usage.md:5307` 仍寫「外掛自帶的安裝命令照原本規則執行」，與本次行為及同檔第 714 行矛盾，建議優先改掉。
- `docs/usage.md` 第 509、4934、6163、6283、6299 行附近仍把「外掛安裝命令」列為會執行的子程序，需一併清理。
- 程式註解過時：`crates/oh-my-moda-cli/src/commands/plugin/install/archive.rs:46`（「安裝並執行」）、`crates/oh-my-moda-agent/src/skills.rs:50`（「依此執行」）；`crates/oh-my-moda-config/src/env/subprocess.rs:18`、`crates/oh-my-moda-config/src/shell.rs:7` 仍提及外掛安裝命令。
- 驗收腳本 `tests/acceptance/SA-121.sh`、`SA-130.sh`、`D-116.sh`（項目 6）、`D-266.sh`（項目 3）仍預期命令會執行，重跑會失敗，需由 qa 依 REQ-121 修訂更新。
- REQ-121 的 FR-121-02／03 與 AC-121-01、03、04 原文仍留在條文中，僅由上方 PM 修訂段取代。
- git clone 子行程不帶金鑰沒有專屬測試（lead 已註明另行登錄）。
- 自動檢查列出的 `docs/usage.md:4833`（private-key）是 PEM 標頭名稱的說明文字，不是憑證，也不在本次 diff 內。
