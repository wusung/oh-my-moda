**Task ID:** PR-740-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-226 的 PR #740（swe 分支 `D-226-swe-20262345`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e82cc0987712d5900e3ebf1762013651990f6607
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-226 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-226-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-01.diff | 1699／171 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e82cc0987712d5900e3ebf1762013651990f6607`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-740-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** e82cc0987712d5900e3ebf1762013651990f6607
**Review：** FAIL
- D-226｜實作缺陷｜`allowWrite` 或附加目錄的路徑無法解析時，沙箱照常執行命令，卻不固定、也不登記該路徑，命令因此能留下指向外部的連結，下一個會話會把新目標當成可寫（違反 FR-073-21、FR-073-23；含 D-227a）。位置：`tool/sandbox/policy.rs:95` 的 `filter_map(walk)` 直接略過 `None`；另 `tool/sandbox/restore.rs` 的 `(None, Err(_)) => Ok(None)` 把讀取失敗當成「不是連結」並移除登記。情境與修正方向見下文。

以下由讀碼推得，審查環境不能執行命令，尚未實測。

**情境一（單一會話，前後兩個命令）：** 設定 `allowWrite: ["a/b"]`，`a/b` 是既有目錄。命令一執行 `chmod 000 a`。命令二開始時，`walk` 對 `a/b` 的 `symlink_metadata` 得到 EACCES 而回 `None`，所以 `a/b` 不進 `roots`：`a` 沒有 Pin，`a/b` 也沒有登記，而且沒有錯誤。命令二執行 `chmod 755 a; mv a old; mkdir a; ln -s "$HOME/secret" a/b`，結束後沒有東西可還原。新的會話在 `fix_paths` 解析 `a/b`，得到 `$HOME/secret` 並列為可寫。

**情境二（兩個命令同時執行）：** 設定 `allowWrite: ["build"]`，`build` 不存在。命令 A 登記 `build` 為「不得是連結」，再建立連結並繼續執行。命令 B 此時開始，`walk` 因該登記回 `None`，所以 B 不登記 `build`。A 結束時移除連結與登記；仍在執行的 B 再建立一次，B 結束後連結留存，新的會話即把目標當成可寫。這也不符合「最後一個使用者結束後才移除」。

**情境三（還原）：** 設定 `allowWrite: ["a/b"]`，`a` 不存在。命令執行 `mkdir a; ln -s "$HOME/secret" a/b; chmod 000 a`。`restore` 的 `read_link` 得到 EACCES，被當成沒有連結，登記隨即移除而連結留下。後續命令執行 `chmod 755 a` 時，同樣因情境一的原因不會登記 `a/b`，新的會話就會跟隨它。

**修正方向：** 可寫根無法解析時，比照受保護路徑拒絕執行命令並說明原因；若是因為已登記的位置現在是連結，後來的命令也要登記同一位置，或拒絕執行。`restore` 只有在 `NotFound`、`InvalidInput`（不是連結）等確定不是連結的情況才回 `Ok(None)`，其他錯誤要回 `Err`，讓登記保留。三個情境各補一項測試。

**其他核對結果：** diff 已全部讀完。受保護的設定檔在無法解析時會拒絕執行命令，沒有上述問題。登記檔的權限、原子寫入、鎖、擁有者判斷與損毀處理符合 FR-073-23。AC-073-41～44 都有對應測試。沒有看到與任務無關的改動、scripts／hooks 改動、暫存檔或憑證；`docs/` 的三個檔案都與本任務相關。
