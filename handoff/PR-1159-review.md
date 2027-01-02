**Task ID:** PR-1159-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-358 的 PR #1159（swe 分支 `D-358-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e5ed851e03d97cd91bfabbf0ff65497e8d653414
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1159/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-358 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-358-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1159/PR.diff | 257／29 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1159/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1159/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e5ed851e03d97cd91bfabbf0ff65497e8d653414`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1159-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e5ed851e03d97cd91bfabbf0ff65497e8d653414
**Review：** PASS

任務 D-358（D-358-swe-20262788，PR #1159）：diff 全讀（21 檔、+257/−29）。裸模式在 `Args::apply` 內由 `apply_bare_env`（cli/setup/settings_env.rs）於啟動時判定一次並寫回 `args.bare`，同時將 `OMMD_SIMPLE`／`CLAUDE_CODE_SIMPLE` 寫為 `1` 讓子程序與 hook 繼承；之後 `load_settings(..., args.bare)`（經 `load_with_report_bare` 關閉非 managed 層 hooks，FR-021-02）、`resolve_mcp_config`（bare 時僅保留 `--mcp-config` 伺服器，FR-021-06）、`collect_startup_warnings`，以及 `context`/`setup_token`/`agent_prompt`/`forward_subagent`/`plugin/install`/`plugin/mod`/`subagent`/`ultrareview` 的呼叫皆使用同一 `args.bare`，並以 `.with_bare(args.bare)` 將 agent 工具縮減為 Bash／Read／Edit。`bare_requested()` 僅從 managed／custom（`--settings`）／使用者層與啟動環境判定；`merge.rs` 已跳過專案與 local 層的 env 區段，故專案／local 不能啟用 bare（AC-021-13），符合 REQ-021 FR-021-01／06；`context` 指令傳遞 bare 參數（REQ-080 相關管線）。背景工作階段紀錄透過 `trust::keep_bare` 保留 `--bare`。新增測試 `d358_bare_env`（5 項）與 `d359_bare_mcp`（1 項）分別對應 AC-021-08／09、AC-021-13 與 FR-021-06；同 head CI 已回報 d358_ 5 項、d359_ 1 項 QUICK PASS。`docs/usage.md` 說明已同步，`docs/notes/swe/D-358.md` 記錄判定，`session` 子命令衝突已以 main 純分派鑑解決（合併單註記）。未發現可重現缺陷、未達成的驗收條件、安全或資料遺失問題，亦無與任務無關的改動、備份暫存檔、巢狀重複目錄、crates/ 外的 .rs 或憑證。

**備註：**
- docs/usage.md:4883 被自動檢查標記為疑似憑證（private-key），實為文件已知限制敘述中的詞彙，非實際金鑰，且不在本次改動範圍（本次改動行 237–246），不列為問題。
- 判定未以「測試會失敗」作 FAIL 理由：同 head CI 已回報 d358_ 與 d359_ QUICK PASS（依單上步驟 4）。
