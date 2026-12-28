**Task ID:** PR-924-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-035 的 PR #924（swe 分支 `SA-035-swe-20262539`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8613f94c6b0bde50fcfa3881226c7588ce118311
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-924/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-035 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-924/PR.diff | 817／47 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-924/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-924/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8613f94c6b0bde50fcfa3881226c7588ce118311`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-924-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8613f94c6b0bde50fcfa3881226c7588ce118311
**Review：** FAIL
- SA-035｜實作缺陷｜`--agents-file` 使用時未印 deprecation（違反 REQ-035 OQ-1 PM 裁決與本單 docs/usage.md「使用時 stderr 印一次 deprecation」，亦導致本單自測 `ac035_flag_agents_file_deprecated` 無法通過）。六處呼叫點（agent_prompt.rs:32、default.rs:385、session/mod.rs:35、subagent/mod.rs:19、subagent/create.rs:6、interactive.rs:249）僅在 `AgentsLoad::Deprecated` 印 `DEPRECATION_NOTICE`；`--agents-file` 指向含有效 JSON 物件的檔案時回 `Loaded`，直接登記，stderr 靜默。重現：`ommd -p go --agents-file --agents ./agents.json`（agents.json 為 `{"reviewer":{"description":"d","prompt":"p"}}`）→ exit 0，stderr 無「已棄用」／「deprecated」。根因在 definitions.rs 的 `AgentsLoad` 設計未區別 `--agents-file` 使用。
- SA-035｜實作缺陷｜`subagent create` 路徑不略過 `--safe-mode`（違反 FR-035-01／AC-035-19：safe mode 應整個忽略 `--agents`、不驗證、exit 0）。`create::run` 無 `safe_mode` 參數與守衛，subagent/mod.rs:25 呼叫 `create::run(agent_type, isolation, agents, agents_file, &agent)` 未傳入 `args.safe_mode`。重現：`ommd --safe-mode subagent create x --agents '{bad'` → exit 1（`Error: Invalid --agents configuration:\ninvalid JSON: …`），預期 exit 0、不送模型請求。文件：oh-my-moda/crates/oh-my-moda-cli/src/commands/subagent/create.rs，subagent/mod.rs:25。

**備註：**
- AC-035-02、10～16、20（`--agent` 主會話套用）屬第 2 段，本單不實作亦不測試，符合合併單「本段不做」與第 2 段由 lead 裁決派工的約定；不列為本單缺陷。
- `ac035_18_interactive_file_rejected` 之所以通過，是因為未給 `-p` 而進入 `interactive_loop`，`load_agents(..., interactive=true)` 才回 `FileInInteractive`；同樣的檔案路徑搭配 `-p` 不會被拒絕，這是設計行為（CC t27 僅規範互動模式），非缺陷。
- `sa035_agents.rs` 測試 helper 先 `env("OMMD_SETTINGS_FILE", …)` 隨即 `env_remove("OMMD_SETTINGS_FILE")`，無實際效果，屬代碼小瑕，建議第 2 段一併清理。
