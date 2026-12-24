**Task ID:** PR-629-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-137 的 PR #629（swe 分支 `D-137-swe-20262232`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2b90fcd4b2ba9b079247b93cfa8d70d8ae53b27f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-629/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-137 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-137-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-629/PR.diff | 707／137 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-629/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-629/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2b90fcd4b2ba9b079247b93cfa8d70d8ae53b27f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-629-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2b90fcd4b2ba9b079247b93cfa8d70d8ae53b27f
**Review：** PASS

摘要：依 diff 與 worktree 原始碼靜態核對，未執行測試；測試數字以 PR 說明與 CI 為準。

符合派工單規則 1～6：`from_layers()` 對 `local`／`project` 層只取拒絕清單，標籤與 `candidate_settings_paths()` 的專案內路徑一致；`enableAllProjectMcpServers` 先略過專案層再取第一個有設定的層。session 載入與 `mcp list`／`mcp get` 都經 `user_choices::load`，拒絕優先。互動回答只寫 `~/.ommd.json` 的 `projects.<cwd>`，沿用既有讀檔與原子寫入並保留其他鍵；reset 同時清除新舊位置；忽略提示只走 stderr。`local_store.rs` 只放寬可見性，未動 `save_to`。

測試涵蓋派工單列出的各項情境，既有測試的改寫與 PR 說明一致，沒有以刪除斷言來通過。改動範圍未超出 Scope；checks.md 列出的兩個 crates/ 外檔案（筆記、usage.md）屬派工單要求。

不阻擋合入的備註：（一）`tests/acceptance/D-052.sh`、`D-086.sh` 仍用舊的核准位置，合入後會失敗，須依 handoff/D-137-accept-scripts-qa.md 同批改寫。（二）既有行為：`state_path()` 在取不到家目錄時退回目前目錄，此時專案內的 `.ommd.json` 會被當成使用者紀錄；同一檔案的 local scope 伺服器原本就有相同問題，非本 PR 引入，建議另立項目。
