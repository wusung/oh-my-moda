**Task ID:** PR-1119-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-254 的 PR #1119（swe 分支 `D-254-swe-20262791`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9a22b800809a74d375988b63d294e96d594ffa9f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1119/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-254 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-254-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1119/PR.diff | 492／26 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1119/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1119/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9a22b800809a74d375988b63d294e96d594ffa9f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1119-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9a22b800809a74d375988b63d294e96d594ffa9f
**Review：** PASS

讀碼範圍：PR.diff 全部，以及 worktree 的 `placeholder.rs`、`mounts.rs`。未發現可重現的缺陷。目錄刪除需同時滿足獨佔鎖、`same_node`、「建立者或有標記」，且只用 `remove_dir`，使用者原有的空 `.claude` 沒有標記而保留。`Mounts::drop` 反向釋放，檔案先刪、目錄後刪。backlog 的驗收情境（兩種結束順序各 20 次、仍在使用時保留、使用者空目錄保留、並行啟動子行程下 50 次）都有對應測試。本 tab 只讀，未執行任何測試；測試結果以 CI 為準。

**備註：**
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/sandbox/placeholder/tests.rs` 中 `leftovers_are_adopted_under_concurrent_subprocesses` 的說明寫「Drop LOCK_UN 並同一節點重試」，實作沒有重試。
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/sandbox/mounts/tests.rs` 的段落標題與 `d254_overlapping_mounts_claude_dir_cleanup` 說明仍寫「預期失敗」「不持 .claude 鎖」，是修正前的狀態。
- `docs/notes/swe/D-254.md` 末行「不寫測試結果。」是派工指示，不是筆記內容。
- 推測性風險（未重現）：`hold_parents` 現在會對上層的空目錄取阻塞式 `LOCK_SH`。若外部程式對該目錄持有獨佔 `flock`（例：對空的專案目錄執行 `flock <dir> ommd`），沙箱建立會一直等待。
