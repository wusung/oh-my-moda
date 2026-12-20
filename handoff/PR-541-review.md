**Task ID:** PR-541-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-130 的 PR #541（swe 分支 `SA-130-swe-20262082`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2a3a79198d2a30a632e234f8030e549799c9d12b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-541/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-130 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-130-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-541/PR.diff | 182／38 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-541/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-541/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2a3a79198d2a30a632e234f8030e549799c9d12b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-541-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2a3a79198d2a30a632e234f8030e549799c9d12b
**Review：** PASS

SA-130（PR #541）審查摘要：已全讀 PR.diff（3 檔，新增 182／刪除 38）、checks.md、files.txt、SA-130-merge-platform.md，並對照 REQ-121 與 SA-130 驗收條件（AC-121-01～06，其中 AC-121-06 為本次 Redo 範圍）。

AC-121-06 / REQ-121 FR-121-01、FR-121-05、FR-121-06 已修正：純名稱分支的 `println!("註冊外掛 '{}'（來源：{}）")` 現以 `if !json` 抑制；`persist_plugin_entry` 新增 `json: bool` 參數，`--force` 的「Force 重新安裝外掛：…」同樣僅在非 --json 印出；`emit_install_report` 使 --json 時 stdout 僅含單一 JSON 物件（`commandPrinted`、`commandFailed` 兩 JSON boolean），jq 可解析，無人類可訊息污染。

module_lint 新違規已消除：`run` 將註冊條目建構拆為 `build_plugin_entry`、JSON 報告輸出拆為 `emit_install_report`，`run` 降至 100 行以下；非 --json 人類可訊息、錯誤處理、exit 1 語義與 registry 寫入邏輯皆未變更，行為不變。

新增整合測試 `crates/oh-my-moda-cli/tests/sa130_plugin_install_json.rs` 2 筆（name@marketplace、--force 重複安裝），斷言 stdout 僅一行 JSON 物件並含兩個 boolean 欄位、無污染訊息，直接對應 AC-121-06。

審查檢查項皆無問題：無 crates/ 外的 .rs、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源類／策略面路徑、無憑證；`docs/notes/swe/SA-130.md` 為 checks.md 列明的預期檔。

CI build／test／lint 與 merge-guard 最終判定由腳本另行執行；本審查僅就內容判定 PASS，無需修正，任務不退回。
