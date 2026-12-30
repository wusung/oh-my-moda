**Task ID:** PR-1052-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-346 的 PR #1052（swe 分支 `SA-346-swe-20262699`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6363ad7791a6c5385373686a7f8f6d2aeb7c5578
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1052/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-346 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-346-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1052/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1052/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1052/PR.part-02.diff | 2529／94 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1052/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1052/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6363ad7791a6c5385373686a7f8f6d2aeb7c5578`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1052-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6363ad7791a6c5385373686a7f8f6d2aeb7c5578
**Review：** PASS

審查摘要：PR #1052（SA-346-swe-20262699，head 6363ad7791a6c5385373686a7f8f6d2aeb7c5578）實作 REQ-309 批次 2 `UserPromptSubmit` hook：使用者訊息送給模型前執行，支援 `block`／exit 2 擋下、`continue: false` 停止、`additionalContext`／純文字附加內容、`sessionTitle` 命名會話，適用互動模式、`-p`、stream-json 輸入、工作中排入的訊息與遠端控制；預設逾時 30 秒且預設放行，必須設 `onFailure: "block"` 才擋下；`-p` 被擋下時印出說明並以結束碼 0 不送出請求；`/goal` 被擋下時不設定目標；技能在取出時才檢查。實作新增 `oh-my-moda/crates/oh-my-moda-hooks/src/hook/user_prompt.rs`（執行、判定與合併）、`oh-my-moda/crates/oh-my-moda-cli/src/prompt_hook.rs`（`-p`、互動與遠端控制共用入口）、`oh-my-moda/crates/oh-my-moda-agent/src/loop_/prompt_hook.rs`（回合中附加 hook 內容）、`oh-my-moda/crates/oh-my-moda-cli/src/input_queue/checks.rs`（排隊背景檢查）、`oh-my-moda/crates/oh-my-moda-cli/src/interactive/submission.rs`（互動送出前檢查）、`oh-my-moda/crates/oh-my-moda-cli/src/remote_control/prompt_gate.rs`（遠端控制），並將中途訊息信箱改為非同步以於取出時檢查；另新增 `cli_session_store::set_name`、將 `UserPromptSubmit` 從不支援事件移至支援清單（hook_events.rs）、更新 `docs/usage.md` 與 `docs/notes/swe/SA-346.md`。測試新增 `sa346_prompt_interactive/policy/print/queue/remote/stream/support` 六支整合測試、`hooks/user_prompt/tests.rs`、`input_queue/tests.rs` 檢查案例，並修正 `d201_hook_events.rs` 的不支援事件範例；與合併單引用的 CI run 結果一致。未發現可重現的缺陷、未達成的驗收條件、刪除既有行為、資料遺失或安全問題；亦無與任務無關的改動、對 scripts／hooks／.claude／.github／AGENTS.md 的變動、備份暫存檔或巢狀重複目錄。

**備註：**
- 多個 hook 同時設定 `sessionTitle` 時，若較後的 hook 未給標題，會保留較早的標題（文件僅概括說「最後一個生效」）。
- `-p` 一般輸出模式下，hook 執行失敗的 Notice 不印到 stdout（以 refusal 訊息作為回傳結果），與文件「失敗不顯示」一致。
- 單一控制字元（如 BEL）的 `sessionTitle` 會被 `strip_terminal_controls` 剝除後判為空白而拒絕，與 `sa346_prompt_policy.rs` 的 `session_title_names_the_session` 預期一致。
- CI 的 build／test／lint 與 merge-guard 由合併腳本另行判定，本審查不過問；以交接單引用之 run 結果為參考。
