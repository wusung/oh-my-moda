**Task ID:** PR-1185-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-188-pr2 的 PR #1185（swe 分支 `D-188-pr2-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4e71f6bcec6e1d01ccf4e1d56a6ba3243a44ea42
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1185/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-188-pr2 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-188-pr2-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1185/PR.diff | 385／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1185/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1185/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4e71f6bcec6e1d01ccf4e1d56a6ba3243a44ea42`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1185-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4e71f6bcec6e1d01ccf4e1d56a6ba3243a44ea42
**Review：** PASS

本 PR（D-188 第 2 張，head 4e71f6bcec）僅改動「互動模式的 Interrupt hook 背景執行」，與 FR-109-13／AC-109-12 及 lead 裁決一致：`turn_interrupt.rs` 僅在 `watch_keyboard && !print`（即互動模式、非 `-p`）時 `drop(trap)` 後 `tokio::spawn` 背景執行 hook，並擷取中斷當下的 `Hooks`、`session_id`、`cwd`、`scratchpad_dir`、`source`，固定不隨後續 `/clear` 或換會話變更；`-p`、`--bg`、非互動路徑仍等待 hook 結束、未動到。`turn_interrupt/background.rs` 新增只裝一次、不拆除的訊號處理函式：第一次進入呼叫 `kill_live_trees()`、還原原處置、重送；第二次進入同一訊號直接 `SIG_DFL` 再 `raise`，避免處置循環；`process_tree/live.rs` 新增 256 格 pgid 登記表，`wait` 回收後立刻清除，`kill_live_trees()` 可在訊號處理函式與 `atexit` 中呼叫；`prompt_sigint.rs` 兩處 `libc::_exit(0)` 路徑在 `_exit` 前呼叫 `kill_live_trees()`，避免背景 hook 殘留；`spawn.rs` 僅對 `Interrupt` 事件以事件的 `scratchpad_dir` 設定／移除 `OMMD_SCRATCHPAD_DIR`。
測試：新增 `d188_next_prompt.rs`（下一句在 hook 執行中即送達並被 stub 接收；`sleep 7`／`sleep 0` 對照；SIGTERM／SIGHUP 在中斷當下與下一回合皆無殘留子行程；`/exit` 時背景 hook 被終止；hook 輸出訊息時輸入內容不變；`/clear` 後 hook 看到的仍為中斷當下的會話；hook 跑完後送 SIGTERM 行程仍於時限內以該訊號結束，且正常結束的 hook 留下的背景程序存活；`SessionEnd` hook 跑完後背景 hook 才被終止）。既有 `d188_interrupt_end`、`d217_interrupted_history`、`d218_prompt_escape` 改為等待 hook 寫出後再比對，斷言未放寬。CI 在同一 head 已顯示綠燈：`oh-my-moda-hooks --lib` 254 通過，`oh-my-moda-cli d188_` 16、`d217_` 13、`d218_` 9、`sa118_` 11、`sa346_` 141 通過。文件：`docs/usage.md`「與 Claude Code 的差異」段標註 v0.12.0 起（尚未出版）的背景執行行為；`docs/notes/swe/D-188.md` 檔尾追記第 2 張 PR 做法。未碰到 `scripts`／`hooks`／`.claude`／`.github`／`AGENTS.md`，無巢狀重複目錄、無備份暫存檔、無衝突標記、無資源／策略路徑、無新增憑證。

**備註：**
- `docs/usage.md:4844` 被自動檢查標記為疑似憑證（`private-key`），但該行係 `CLAUDE_CODE_CLIENT_KEY` 環境變數的說明文件，不在本 diff 變更區間內，為既有內容，非本 PR 引入，不列為 FAIL。
- `turn_interrupt.rs` 新增匯入 `kill_live_trees`，但該檔未參考此符號，僅會產生未使用匯入警告，不影響編譯與行為；可於下一輪清理。
