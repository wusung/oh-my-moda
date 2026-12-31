**Task ID:** PR-1108-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-116 的 PR #1108（swe 分支 `SA-116-swe-20262790`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6ae01e33518bf464e3d0bf30b34f6dcf25a71118
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1108/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-116 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-116-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1108/PR.diff | 410／27 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1108/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1108/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6ae01e33518bf464e3d0bf30b34f6dcf25a71118`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1108-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6ae01e33518bf464e3d0bf30b34f6dcf25a71118
**Review：** PASS

審查對象：任務 SA-116，PR #1108（分支 SA-116-swe-20262790），15 個檔案，新增 410 / 刪除 27；PR.diff 全文已讀完。對照 REQ-097（FR-097-01/02/03，AC-097-01～04，NFR-097-01/02）與合併單驗收條件逐項核對：回應進行中立即執行 `/status`，`input_queue` 新增 `instant` 模組；`push` 在上限檢查前，於 `Source::Turn` 且 `Kind::Slash` 且有效時，直接呼叫已登記 handler 並回空 `Vec` 不入隊（`input_queue.rs:69-71`）；`/statusline`、`/stickers` 與 `Source::Between` 不變；`Installed` 的 `Drop` 回復排隊（`instant.rs:91-95`）。不取 agent 鎖：`goal_loop` 的 `run_turn`/`turn` 在回合開始以快照取得 `model`/`settings`/`session`/`name`，`during_turn` 僅 `spawn` 顯示工作，避免與 `run_turn` 持有的 agent 鎖互斥而死鎖（`goal_loop.rs:84-87, 92-95`；`status_view.rs:340-364`）。欄位與版本：`status_view` 收合為 `Snapshot` + `describe`，`Version` 共用 `welcome::version_line` 與 `ommd --version` 一致（`main.rs:176-178`，`welcome.rs:139-142`）；未設定模型（含空白名稱）顯示 `not set`（`status_view.rs:303`）；`Session kind` 固定 `interactive`；`Connection` 為最後一列並即時檢查（`status_view.rs:359`）。會話 ID：`session_switch` 启动時寫入 `SESSION`（`session_switch.rs:30-31`），首個輸入為 `/goal` 的新會話，回合中與中斷後閒置的 `/status` 均顯示實際 Session ID；`--no-session-persistence` 顯示 `not saved`。文件：`docs/usage.md` 的 `/status` 說段改為「固定底部區且模型回合進行中立即顯示；逐行輸出與 `/compact` 維持排隊」；`docs/notes/swe/SA-116.md` 補第 2 段與 Version/Model 驗收修正記錄。測試：`input_queue/tests.rs` 單元測試（不入隊、`/status x` 亦即時、`drop` 後恢復）；`sa116_status.rs` 新增 Version 比對、`Model not set`、line-output 顯示 session name；`sa116_status_during_turn.rs` 新增 5 終端測試（立即顯示且模型請求數不變、`/stickers` 排隊、草稿保留、回合後仍可用、首個 `/goal` Session ID 與 `not saved` 對照）；`d236_live_position.rs` 僅調整測試輔助函式可見度。PR 回報測試皆通過（`--lib` 319、`sa116_` 15、`d198_` 26、`d236_` 8、`d185_` 2）。未發現可重現缺陷、未達成驗收條件、安全或資料遺失問題、與任務無關的改動、改 `scripts`/`hooks`/`.claude`/`.github`/`AGENTS.md`、備份暫存檔、巢狀重複目錄、衝突標記或憑證（`docs/usage.md:4876` 的 `private-key` 為 Bash 工具章節既有文字，非本 PR 改動區段）。

**備註：**
- `/status x`（帶參數）同樣走即時路徑：`instant::run` 僅比對第一個空白分隔字，此為測試明確斷言的設計取捨，非缺陷。
- `sa116_status_during_turn.rs` 加 `#[cfg(target_os = "linux")]`，非 Linux 平台不編入該終端測試，已知限制。
- lead 先前「暫緩合併：要補上 Version、Model 欄位修正」已於本 PR（`welcome::version_line`、`snapshot_inner` 空白視為未設定）補完，可解除暫緩。
