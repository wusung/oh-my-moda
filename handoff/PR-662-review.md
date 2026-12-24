**Task ID:** PR-662-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-197 的 PR #662（swe 分支 `SA-197-swe-20262278`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** dd6c4636dae005a020055f701089107801beca9c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-662/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-197 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-197-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-662/PR.diff | 576／103 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-662/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-662/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `dd6c4636dae005a020055f701089107801beca9c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-662-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** dd6c4636dae005a020055f701089107801beca9c
**Review：** PASS

審查方式：讀完整份 diff、REQ-197、驗收檔與相關原始碼；未執行測試（本 tab 只讀），測試結果以 CI 為準。

退回項核對：3c 啟動失敗後以 `scratchpad_disabled` 記錄，`Agent::run` 不再重試，警告每個行程只印一次。6b 保留期清理會刪除過期 session 的 scratchpad，沒有會話紀錄者依整棵樹最新 mtime 判斷；仍有紀錄或逐字稿者不刪，purge 不刪，符合 FR-197-04 現行條文。7 由 `ommd-<uid>` 到 `scratchpad` 逐層以 `symlink_metadata` 檢查型別與屬主，不符即停用。FR-197-10 的 `--help` 說明已補齊。4c 屬 D-164，main 已修正。

另行確認：以 `--resume`／`--continue`／`--session-id` 續接過期 session 時，載入階段先更新 `last_used_unix`，之後才啟動清理，不會誤刪使用中的 scratchpad。`-p` 改用與逐字稿相同的 id，是 6b 清理能對應目錄的必要修正。`SA-176.sh` 只加 `OMMD_TMPDIR` 隔離，避免清理碰到真實 `/tmp`，與本任務相關。

不擋合併的備註：FR-197-02 的兩個 block 鍵豁免（REQ-172 FR-172-09）本 PR 未做，PR 說明已列明不在本次重做範圍，需由其他任務追蹤。不同 HOME 或 `OMMD_SESSIONS_DIR` 共用同一 `/tmp` 時，另一邊超過保留期未修改的 scratchpad 會被視為無紀錄而刪除；PR 已揭露，與 FR-197-04 條文一致。
