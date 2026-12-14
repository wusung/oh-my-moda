**Task ID:** PR-108-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-172 的 PR #108（swe 分支 `SA-172-swe-20261302`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** eb6c4798b5191b6416cd18624257869289c2c697
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-108/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-172 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-108/PR.diff | 579／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-108/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-108/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `eb6c4798b5191b6416cd18624257869289c2c697`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-108-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** eb6c4798b5191b6416cd18624257869289c2c697
**Review：** PASS

判定摘要：PR #108（SA-172-swe-20261302，head eb6c4798b5191b6416cd18624257869289c2c697）實作 REQ-172 working-directory 圍欄（blockReads／blockWritesOutsideWorkingDirectories），並將 block_decision 接入 loop_.rs 權限閘門，與 main 端 REQ-197-02 scratchpad 豁免併存。

審查要點：
- 程式碼：新增 crates/oh-my-moda-config/src/block.rs（343 行）與 block/tests.rs（185 行），lib.rs 註冊 `pub mod block`；loop_.rs 僅插入 block_decision 呼叫並移除 14 行空行（行為無異動）。
- 與 REQ-172／驗收條件對照：任一層 true 即生效（any-true-wins、AC-172-03）；false／未設不放行、非布林鍵僅警告忽略不 fail-open（FR-172-01／AC-172-10）；bypassPermissions 不繞過（檢查置於 `permission::decide` 之前，AC-172-02）；allow 規則不穿透（AC-172-04）；settings 檔自我保護（`.claude/settings.json`、`.claude/settings.local.json`、`ommd.json\|yaml\|yml`、`.claude/settings.yaml\|yml`、`$OMD_SETTINGS_FILE`、`~/.claude/settings.json`、managed 層，AC-172-05）；repo layer additionalDirectories 不匯入 working directories（OQ-2／AC-172-06）；canonicalize 先行、失敗 fail-closed（FR-172-14／AC-172-08）；symlink 經 canonicalize 判定（AC-172-07）；元件邊界（`/work/proj2` 不屬於 `/work/proj`，FR-172-15／AC-172-14）；memory 讀納入 blockReads（OQ-8）；拒絕訊息單行且僅含鍵名／被拒路徑／解除方式，無憑證（FR-172-07／17／AC-172-11）；managed 層解析失敗 fail-closed（FR-172-11／AC-172-12）；零模型請求／零網路 I/O／零檔案寫入副作用（FR-172-16）。
- 測試：block::tests 10 題分別對應 path_component_boundary、read_outside_denied、read_inside_allowed、write_outside_denied、write_inside_allowed、any_true_wins、allow_does_not_penetrate、settings_file_write_protected、unset_no_change、canonicalize_fail_closed_denied、memory_read_blocked，覆蓋 AC-172-01/02/03/04/05/07/08/14。
- 缺陷檢查：未發現明顯正確性 bug（無邏輯錯、無使用者輸入處的 unwrap/panic、無被吞錯誤）；未刪除既有行為；未改 scripts／hooks／.claude／.github／AGENTS.md；無備份／暫存檔；無巢狀重複目錄；無 crates/ 外不會編譯的 .rs；無憑證。兩份 `docs/notes/swe/SA-172.md` 為任務相關的 swe 修正筆記。

說明（非阻塞）：
1. FR-172-09 讀取例外（`~/.claude/` skills/plugins/rules/agents/commands/CLAUDE.md 等）的具體路徑盤點，本 PR 明確標註歸 Lead 派工，未在本輪實作，現行為以 fail-closed 基準為準。
2. `block_decision` 在 loop_.rs 中置於 scratchpad 豁免之前：scratchpad 位於 working directories 外時，blockWrites 仍會拒絕；兩規格併存，若需將 scratchpad 納入 block 豁免清單，由後續任務調整。
