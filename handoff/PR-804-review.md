**Task ID:** PR-804-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-187 的 PR #804（swe 分支 `D-187-swe-20262397`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 723db3470fc2f14c9529a25bfd96da78a945baf9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-187 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/PR.part-01.diff | 1212／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `723db3470fc2f14c9529a25bfd96da78a945baf9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-804-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 723db3470fc2f14c9529a25bfd96da78a945baf9
**Review：** FAIL
- D-187｜需求待釐清｜清理腳本的使用中判斷範圍縮小，需裁定保護範圍。改動前 scripts/py/tmp_gc.py 以 /proc/<pid>/{cwd,exe,fd/*} 判斷 TMP 下 ommd-* 目錄是否使用中；本 PR 後 ommd 行程讀不到這些連結，tmp_gc.py 改只讀 ommd 登記（active_registry.rs 只寫 cwd）。因此 ommd 以 exe 或開啟檔案占用的 TMP 內 ommd-* 目錄不再受保護，閒置達 TMP_GC_AGE（預設 6 小時）即可被 --apply 刪除。PR 說明與 docs/usage.md 未把這點列為已知限制，docs/notes/swe/D-187.md 的教訓也要求列出所有 /proc 消費者並同 PR 處理。請 swe 補上 fd／exe 保護，或由 lead 明確裁定只保護 cwd 並把限制寫進文件。

檢查結果：驗收 R1–R5 對應測試存在；登記格式、pid_start 判定、讀取失敗時 exit 1 且 --apply 拒絕、mount_check 的 statx → name_to_handle_at 退回路徑、wt-cleanup.sh 的 SELF_DIR 相對路徑（scripts/../scripts/py/ommd_active.py）均與 PR 說明一致。未執行測試（review tab 只讀），判定只依讀碼。另外兩點不阻擋：（1）登記目錄由 XDG_STATE_HOME／HOME 決定，若 ommd 與清理腳本執行環境不同，腳本會讀到不存在的目錄並視為無登記（fail-open）；（2）PR 已交 coordinator 的 wt_sweommd.py、wt_target_gc.py、park_wait.py 仍以 /proc 判斷使用中，合入 main 後同類缺口仍在，建議與上列一併裁決。
