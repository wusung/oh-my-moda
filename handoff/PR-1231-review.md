**Task ID:** PR-1231-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-150 的 PR #1231（swe 分支 `SA-150-swe-20263041`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c8e00fa321e118494014a47583a6e4b01710f90c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-150 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-150-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/PR.part-01.diff | 1720／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c8e00fa321e118494014a47583a6e4b01710f90c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1231-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c8e00fa321e118494014a47583a6e4b01710f90c
**Review：** FAIL
- SA-150｜實作缺陷｜`hook/pre_model_switch.rs` `judge()`：`HookOutcome::Success` 但 stdout 為空（`exit 0` 且無輸出）時 `parse()` 失敗，`onFailure: "block"` 仍阻擋切換（新檔 `judge()` 的 Success→`Err` 分支，約第 175-196 列）。`stop.rs:173-176` 先例：空輸出視為成功，不阻擋。可重現：hook 腳本僅 `exit 0` 並設 `onFailure: "block"`，預期切換生效，實際切換被擋下。
- SA-150｜實作缺陷｜`hook/pre_model_switch.rs` `top_level()`：頂層 `decision` 為無效值（如 `"deny"`；規範僅允許 block/approve）回傳 `None`，與缺欠 `hookSpecificOutput` 合併為 `Unset`，放行且不記錄失敗，`onFailure: "block"` 不生效（約第 272-279 列；註解稱「整段輸出視為失敗」但呼叫端未照此處理）。可重現：hook 印 `{"decision":"deny"}` 並 `exit 0` ＋ `onFailure: "block"`，預期阻擋，實際切換生效。
- SA-150｜實作缺陷｜`model_command.rs` `switch_model_with_hooks`：`Hooks::new((*a.settings).clone()).with_plugins(a.plugin_hooks())` 缺 `.with_agent(a.agent_hooks())`（參照 `prompt_hook.rs:58-59`），代理定義的 PreModelSwitch 阻擋對 `/model` 靜默失效，違反 FR-141-01／02（使用者設的阻擋 hook 必須生效、切換不得生效）。
- SA-150｜實作缺陷｜`interactive.rs:59` 與 `interactive.rs:227`：`active_session` 為迴圈參數且全程未重賦值，`/resume`、`/clear` 後仍帶入舊會話代號；`/model` hook payload 的 `session_id` 非當前會話，違反 NFR-141-07（hook 輸入須含實際會話與工作目錄資訊），應改傳 `current.id`。

備註：
- `ask` 路徑的確認理由直接 `print!`，未經 `for_stdout` 跳脫（`model_command.rs` `run_pre_model_switch` Ask 分支），控制字元可偽造提示；建議改為 `print!("ommd: {} (y/n) ", for_stdout(&reason))`。
- `PostModelSwitch` 的 `contexts`（additionalContext）在 `model_command.rs` 中僅蒐集未落到下一個請求，與 `hook_events.rs` SUPPORTED 欄位「additionalContext 進入下一請求」及 `docs/usage.md` 新增列的說明有落差；條文未定義呈現位置，歸後續 PR。
- REQ-141 檔案不存在於 repo（僅 `REQ-149-model-switch-hooks.md`，標註已併入 REQ-141），lead 引用的 FR-141-07／NFR-141-06／07／AC-141-06／08 無法從 repo 條文獨立查證；「切換至目前同一模型不得觸發 hook」等實測節同樣無法對照，上述均未列為 FAIL。
- 驗收條件已達成：`docs/usage.md` 支援事件表新增 PreModelSwitch／PostModelSwitch 兩列（標「v0.12.0 起，尚未出版」）；`tests/it/sa150_model_switch.rs` 8 項 `sa150_` CLI 整合測試（事件支援、hooks 可註冊、block 維持舊模型、allow 切換新模型、ask 答 n/y、Pre→Post 順序與 session_id/cwd 非空）；`oh-my-moda-hooks` 新增 23＋11 項單元測試；`main.rs` 已依字母序登記 `mod sa150_model_switch;`；無 crates/ 外 .rs、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變動、無資源／策略路徑、無新增憑證（`docs/usage.md:4885`「private-key」為既存內容，不在此 diff）。
- module_lint：新／改 src 檔中的 `fn` 均未超 100 列上限（`tests/it/` 不納入 fn/file 量測，且 `sa150_model_switch` 已登記 `main.rs`），未以 lint 作為 FAIL 理由；CI 是否對同 head 顯示 PASS 未於本端觀測。
