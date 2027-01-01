**Task ID:** PR-1231-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-150 的 PR #1231（swe 分支 `SA-150-swe-20263041`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 681acc16fdebcec3018817bd9388ea3f3223a2b3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-150 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-150-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/PR.part-01.diff | 1413／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `681acc16fdebcec3018817bd9388ea3f3223a2b3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1231-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 681acc16fdebcec3018817bd9388ea3f3223a2b3
**Review：** FAIL
- SA-150｜實作缺陷｜`model_command.rs:65`：`switch_model_with_hooks` 用 `Hooks::new(settings.clone())` 建 hook 執行端，未接外掛 hook 與代理 hook，且設定來源非 `agent.settings`；與專案現有範例（`turn_interrupt.rs:300-301`、`loop_/prompt_hook.rs:57-58`：`Hooks::new(agent.settings...).with_plugins(agent.plugin_hooks())`）不符。外掛提供的 PreModelSwitch 阻擋會靜默失效，違反 FR-141-01／02（使用者設的阻擋 hook 必須生效、切換不得生效）。
- SA-150｜實作缺陷｜`model_command.rs:68-69`（Pre）與 `:113-114`（Post）：`session_id`、`cwd` 填空字串，違反 NFR-141-07（hook 輸入須含會話與工作目錄等實際資訊），且無測試核對非空。
- SA-150｜實作缺陷｜`pre_model_switch.rs:170-173`：`judge()` 的 `HookOutcome::Success` + 解析失敗分支，退出碼 0 且輸出非法 JSON／純文字時，即使設 `onFailure: "block"` 仍放行且不記錄失敗，違反 FR-141-07「onFailure: "block" 時阻擋」與 AC-141-06。可重現：hook 腳本印 `not json` 並 `exit 0`，設 `onFailure: "block"`，預期阻擋，實際切換生效。
- SA-150｜缺測試／驗收未達｜缺少 `ask` 互確認的整合測試（回 `n` → 不切換且回答行不被當成下一個 prompt；回 `y` → 切換），與缺少 PostModelSwitch 於切換生效後觸發的順序測試（AC-141-02、AC-141-08；對應 `model_command.rs:183-269` 未測路徑）。

**備註：**
- lead 審查第 4 點（Reply 附 `quick_test` QUICK PASS 連結與項數）未於本單補齊；合併單已列 run 53215693366（5 項）、53215947926（283 項）、53216129246（1363 項）皆 QUICK PASS，CI 綠燈不彌補上述代碼缺陷，不改判定。
- worktree 中 `model_command.rs` 已以 `agent.settings`＋`.with_plugins(a.plugin_hooks())` 建 Hooks，並填入 Pre 的 `session_id/cwd`（`:192-207`），但 Post 的 `session_id/cwd` 仍為空（`:250-251`），且該狀態未反映於 PR head diff；不作為 PASS 依據。
- `block_reason_of` 定義未被呼叫（`pre_model_switch.rs:150-156`），建置層級 dead-code nit，建議移除或啟用。
- PostModelSwitch 的 `contexts`（additionalContext）在 `model_command.rs` 中僅蒐集未落到下一個請求（`:262-268`），與 CC 實測「additionalContext 出現在下一個請求」及 AC-141-03 註記可見性有落差；條文未定義呈現位置，列為後續 PR。
- stream-json `set_model` 觸發點未新增：swe 回覆 CLI 內無此輸入（grep 僅見 UI 進度），觸發範圍為 REQ-141 開放問題，本 PR 不自行擴大，以 `/model` 為準（已實作並測試）。
- docs/usage.md:4885「private-key」為自動檢查旗幟，但該行不在本次 diff（本 diff 僅動支援事件表兩列），屬既存內容，非本 PR 缺陷。
