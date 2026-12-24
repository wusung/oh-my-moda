**Task ID:** PR-804-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-187 的 PR #804（swe 分支 `D-187-swe-20262397`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e1ea711e0ed461482374f0633d6cf4b46877579e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-187 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/PR.part-01.diff | 1280／33 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-804/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e1ea711e0ed461482374f0633d6cf4b46877579e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-804-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e1ea711e0ed461482374f0633d6cf4b46877579e
**Review：** FAIL
- D-187｜實作缺陷｜登記的 cwd 只在啟動時寫一次（oh-my-moda/crates/oh-my-moda-cli/src/active_registry.rs:338-341），之後 EnterWorktreeTool 以 set_current_dir 切換目錄（oh-my-moda/crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs:76）不更新登記。重現：以絕對路徑啟動 ommd（例 /home/ubuntu/.local/bin/ommd，cwd＝主 repo），以 path 參數經核准進入 /home/ubuntu/Workspace/oh-my-moda-wt/X；X 乾淨、分支已合入、閒置滿 6 小時且無其他 ACTIVE 條件，ommd 停在提示列。結果：/proc cwd 讀不到，登記仍是主 repo，proc_guard 的證據只有啟動時的絕對路徑（scripts/py/proc_guard.py:67-75，不涵蓋 X），wt-cleanup.sh 判 X 為 MERGED，--apply 移除執行中 ommd 的工作目錄。改動前 /proc/<pid>/cwd 指向 X，判為 ACTIVE。違反 PM 驗收「ommd 執行中時，兩支腳本都不清除其工作目錄」（D-187-verify-fail.md「釐清完成 2026-12-24」），且 docs/usage.md 的已知限制只列 fd。

修正方向：ommd 切換目錄後（EnterWorktree、ExitWorktree、--worktree）同步改寫登記檔的 cwd 列，並補「切換目錄後登記跟著更新」的測試。上述重現由讀碼推得，本輪為只讀審查，未實際執行。

**備註：**
- lead 2026-12-24 指定的方法是「啟動時寫入」，實作照此完成；若 lead 改裁定為不追蹤 chdir，需將此限制寫入 docs/usage.md 與 docs/changelog.md。lifecycle.md §7 接受的「chdir 不更新」殘餘風險針對 proc_guard 的啟動快照，未見涵蓋本 PR 的登記檔。
- 前輪指出的 wt_target_gc.py、wt_sweommd.py 已由 lead 排除於本 PR；sandbox_gc.py 依 PM「不擴大保護範圍到其他 TMP 以外的目錄」不列缺陷。三支都已引用 proc_guard，請 lead 確認 GC-ommd-proc-hidden 是否仍需追蹤 sandbox_gc.py。
- 登記檔以 fs::write 非原子寫入（active_registry.rs:263），清理腳本可能讀到空檔而整輪拒絕刪除；改寫登記時建議用暫存檔加 rename。
- cwd 或執行檔路徑含換行字元時，登記檔格式錯誤，兩支腳本在該 ommd 結束前都拒絕刪除（偏保守）。
- scripts/wt-cleanup.sh 新行用 $SELF_DIR/../scripts/py，相鄰行用 $(dirname "$0")/py，寫法不一致。
- docs/changelog.md 由 swe 寫入，與「只由 PM 寫」規則不同；swe 回報依 PM 裁定，且本 PR 走使用者合併。
