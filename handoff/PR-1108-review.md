**Task ID:** PR-1108-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-116 的 PR #1108（swe 分支 `SA-116-swe-20262790`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f1fe1ead7da5a981b86644b1aaf659e322194f8f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1108/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-116 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-116-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1108/PR.diff | 341／25 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1108/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1108/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f1fe1ead7da5a981b86644b1aaf659e322194f8f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1108-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f1fe1ead7da5a981b86644b1aaf659e322194f8f
**Review：** PASS

SA-116（PR #1108，head f1fe1ead7）：實作「回應進行中立即顯示 /status」（REQ-097 FR-097-03）。
- `input_queue.rs` / `input_queue/instant.rs`：`push` 在 `Source::Turn ∧ Kind::Slash ∧ !invalid ∧ run_instant(&item.text)` 時直接回傳空 `Vec`，不排隊、不佔預載緩衝；`Source::Between` 不變。`instant::run` 僅比對第一個空白分隔字是否為 `/status`（`/statusline` 不算），先放開 `STATUS` 鎖再呼叫 handler；`Installed` Drop 後恢復排隊。即時路徑不取 agent 鎖，不中斷回合，模型請求數不增加（AC-097-03）。
- `status_view.rs`：`collect` 重構為 `snapshot_inner`（產出 `Snapshot`）＋ `describe`，閒置與即時路徑共用；輸出欄位 Version、Session name、Session ID（未保存為 `not saved`）、Directory、Session kind、Model、Provider、Account、Connection（最後一列），與 FR-097-01 及 docs/usage.md /status 範例一致。`check_connection` 5 秒逾時，逾時顯示 `unknown (no response within 5s)`，非連線列先顯示並 flush（NFR-097-02、AC-097-04）。顯示文字皆經 `strip_terminal_controls`，不洩漏金鑰、標頭值、網址帳號密碼與查詢字串；供應商停用時顯示 `failed (<原因>)` 且不送請求。
- `goal_loop.rs`：`run_turn` 與 `turn` 在取 agent 鎖後註冊 `during_turn`，`_status` 活到回合結束；資料以回合開始時的快照取得（`model`/`settings`/`session`/`name`），`snapshot_inner` 接受 `&Agent` 不再 `lock`，無自鎖死結。
- `goal_command.rs`：`repl_bottom_prompt` 每次呼叫 `status_view::set_name(name)`，即時路徑由快照取名，避免回合進行中取 agent 鎖。
- 測試：新增 `input_queue::tests::instant_status_does_not_queue_during_turn`；新增端到端 `sa116_status_during_turn`（立即顯示／`/stickers` 排隊對照／輸入列草稿保留／回合後再顯示，`#[cfg(target_os = "linux")]`）與 `sa116_status::line_output_mode_shows_the_session_name`；`d236_live_position.rs` 僅將 `text`/`pieces`/`gated` 提升為 `pub(crate)`，供新測試模組複用，無行為變更。`tests/it/main.rs` 已登記新模組。
- 同一 head CI 已於 PR 說明記錄通過：`--lib` 319 項、`sa116_` 11 項、`d198_` 26 項、`d236_` 8 項、`d185_` 2 項。未發現可重現缺陷、未刪除既有行為、無與任務無關的改動、無 scripts／hooks／備份暫存檔／巢狀重複目錄／crates/ 外 .rs 檔；checks.md 列出的 docs/usage.md:4820 private-key 非本 diff 改動範圍。

**備註：**
- handoff/SA-116-merge-platform.md 記錄「暫緩合併：lead 要求補上驗收發現的 Version、Model 兩個欄位修正，由 lead 解除後合併」。本 diff 已含 Version 與 Model 欄位（`status_view.rs` `render()` / `show()`），且與 docs/usage.md 的 /status 範例一致；靜態審查未能確認尚缺哪一項修正，故不列為 FAIL。如 lead 有進一步欄位補正，請另行提交後再依流程合併。
