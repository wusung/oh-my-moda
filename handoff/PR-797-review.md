**Task ID:** PR-797-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-017 的 PR #797（swe 分支 `SA-017-swe-20262361`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 733c9a51de266fb8b3341ef2eeab1aa10d4717e5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-017 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/PR.part-01.diff | 843／410 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `733c9a51de266fb8b3341ef2eeab1aa10d4717e5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-797-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 733c9a51de266fb8b3341ef2eeab1aa10d4717e5
**Review：** FAIL

- SA-017｜實作缺陷｜REQ-016 OQ-5（PM 裁決 2026-12-20）要求設定檔 `tools` 鍵保留一版並印 deprecation、文件標示棄用；`crates/oh-my-moda-config/src/settings/from_file.rs:48` 的 `parse_tools_value` 與讀取路徑無任何 deprecation 輸出，`docs/usage.md` 新增的「設定檔 `tools`」段也未標示棄用。733c9a51d 相對前次退回的 3f882691f 未改 from_file.rs（files.txt 無此檔），PR 說明的未做清單亦未列出此項。

### Review 摘要

判定依據（唯讀，以讀碼為準，未執行 cargo）：

已核對通過：AC-016-01～08、AC-016-10；AC-016-09 三案（資源工具受 `--tools` 與裸名過濾，`mcp__*` 不移除）；AC-016-04 別名與 stderr deprecation 與 REQ-016 OQ-1 裁決一致；OQ-4（init 顯示 `Task`、請求為 `Agent`）；AC-050-01～03、AC-050-05、AC-050-12；四個子命令入口已補 `remove_denied_tools`（3f882691f）。

依裁決豁免、不計為缺陷：AC-050-04（lead 2026-12-25 裁決延後到 SA-331）；AC-016-11 SessionStart 實測（PM 2026-12-25 釐清，等 SA-346 部署後補驗）。

需求待釐清（另案，未列為任務行）：AC-016-09 第四案原文要求 `ReadMcpResourceDirTool` 仍在；ommd 目前無此工具，PR 依 REQ-250 範圍略過，測試未斷言。需 PM 裁定豁免或修訂 AC。

非判定項的觀察：`--tools` 改為 `num_args = 1..`（符合 FR-016-01）後，`ommd --tools Read plugin list` 會把 `plugin`、`list` 吞為工具名；`d182_remove_fs_tool.rs` 改為 `--tools=fs` 以迴避。建議 PM 確認此行為可接受。
