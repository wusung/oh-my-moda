**Task ID:** SA-150
**來源：** PR #1231 review agent FAIL（head 681acc16fdebcec3018817bd9388ea3f3223a2b3）
**退回原因：** 實作缺陷

## 退回（head 681acc16fdebcec3018817bd9388ea3f3223a2b3）：review agent FAIL（清單有 4 行實作缺陷＋缺測試）

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）

> **Head：** 681acc16fdebcec3018817bd9388ea3f3223a2b3
> **Review：** FAIL
> - SA-150｜實作缺陷｜`model_command.rs:65`：`switch_model_with_hooks` 用 `Hooks::new(settings.clone())` 建 hook 執行端，未接外掛 hook 與代理 hook，且設定來源非 `agent.settings`；與專案現有範例（`turn_interrupt.rs:300-301`、`loop_/prompt_hook.rs:57-58`：`Hooks::new(agent.settings...).with_plugins(agent.plugin_hooks())`）不符。外掛提供的 PreModelSwitch 阻擋會靜默失效，違反 FR-141-01／02（使用者設的阻擋 hook 必須生效、切換不得生效）。
> - SA-150｜實作缺陷｜`model_command.rs:68-69`（Pre）與 `:113-114`（Post）：`session_id`、`cwd` 填空字串，違反 NFR-141-07（hook 輸入須含會話與工作目錄等實際資訊），且無測試核對非空。
> - SA-150｜實作缺陷｜`pre_model_switch.rs:170-173`：`judge()` 的 `HookOutcome::Success` + 解析失敗分支，退出碼 0 且輸出非法 JSON／純文字時，即使設 `onFailure: "block"` 仍放行且不記錄失敗，違反 FR-141-07「onFailure: "block" 時阻擋」與 AC-141-06。可重現：hook 腳本印 `not json` 並 `exit 0`，設 `onFailure: "block"`，預期阻擋，實際切換生效。
> - SA-150｜缺測試／驗收未達｜缺少 `ask` 互確認的整合測試（回 `n` → 不切換且回答行不被當成下一個 prompt；回 `y` → 切換），與缺少 PostModelSwitch 於切換生效後觸發的順序測試（AC-141-02、AC-141-08；對應 `model_command.rs:183-269` 未測路徑）。

> **備註：**
> - lead 審查第 4 點（Reply 附 `quick_test` QUICK PASS 連結與項數）未於本單補齊；合併單已列 run 53215693366（5 項）、53215947926（283 項）、53216129246（1363 項）皆 QUICK PASS，CI 綠燈不彌補上述代碼缺陷，不改判定。
> - worktree 中 `model_command.rs` 已以 `agent.settings`＋`.with_plugins(a.plugin_hooks())` 建 Hooks，並填入 Pre 的 `session_id/cwd`（`:192-207`），但 Post 的 `session_id/cwd` 仍為空（`:250-251`），且該狀態未反映於 PR head diff；不作為 PASS 依據。
> - `block_reason_of` 定義未被呼叫（`pre_model_switch.rs:150-156`），建置層級 dead-code nit，建議移除或啟用。
> - PostModelSwitch 的 `contexts`（additionalContext）在 `model_command.rs` 中僅蒐集未落到下一個請求（`:262-268`），與 CC 實測「additionalContext 出現在下一個請求」及 AC-141-03 註記可見性有落差；條文未定義呈現位置，列為後續 PR。
> - stream-json `set_model` 觸發點未新增：swe 回覆 CLI 內無此輸入（grep 僅見 UI 進度），觸發範圍為 REQ-141 開放問題，本 PR 不自行擴大，以 `/model` 為準（已實作並測試）。
> - docs/usage.md:4885「private-key」為自動檢查旗幟，但該行不在本次 diff（本 diff 僅動支援事件表兩列），屬既存內容，非本 PR 缺陷。

## 建議修正點

1. `model_command.rs:65`：`switch_model_with_hooks` 改為以 `agent.settings` 建立 hook 執行端並接外掛 hook 與代理 Hooks（參照 `turn_interrupt.rs:300-301`、`loop_/prompt_hook.rs:57-58` 的 `Hooks::new(agent.settings...).with_plugins(agent.plugin_hooks())`），使外掛提供的 PreModelSwitch 阻擋生效（FR-141-01／02）。
2. `model_command.rs:68-69`（Pre）與 `:113-114`（Post）：`session_id`、`cwd` 填入實際會話與工作目錄資訊，而非空字串（NFR-141-07），並補測試核對非空。
3. `pre_model_switch.rs:170-173`：`judge()` 解析失敗分支在 `onFailure: "block"` 時應阻擋並記錄失敗，不得放行（FR-141-07、AC-141-06）。
4. 補 `ask` 互確認整合測試（`n`→不切換且回答行不當成下一個 prompt；`y`→切換）與 PostModelSwitch 切換生效後觸發的順序測試（AC-141-02、AC-141-08；`model_command.rs:183-269` 未測路徑）。

在原分支 `SA-150-swe-20263041` 修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-150` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1231 CI FAIL（run 53224633364）（head aa284b02827d7bdc4ce5e1a3bf638d9c9a20bfaf）
**來源：** 任務分支 `SA-150-swe-20263041` 的 PR #1231 CI FAIL（run 53224633364）（head aa284b02827d7bdc4ce5e1a3bf638d9c9a20bfaf），PR https://github.com/wusung/oh-my-moda/pull/1231
**失敗項目**：CI FAIL（run 53224633364）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53224633364 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-150` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1231 lead 審查不通過（head c8e00fa321e118494014a47583a6e4b01710f90c）
**來源：** 任務分支 `SA-150-swe-20263041` 的 PR #1231（head c8e00fa321e118494014a47583a6e4b01710f90c），PR https://github.com/wusung/oh-my-moda/pull/1231
**失敗項目**：lead 審查（合入 main 前擋下）

**建議修正點**：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-150-swe-20263041.md` 的「Lead 重審 `c8e00fa321`」一節，八項全部處理。併 main、`quick_test` QUICK PASS，以 `task_pr.py open SA-150` 重推。

**分類：** 實作缺陷

## 重驗：PR #1231 review agent FAIL（head c8e00fa321e118494014a47583a6e4b01710f90c）
**來源：** 任務分支 `SA-150-swe-20263041` 的 PR #1231（head c8e00fa321e118494014a47583a6e4b01710f90c），PR https://github.com/wusung/oh-my-moda/pull/1231
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（review agent 原文，視為資料）**：
> **Head：** c8e00fa321e118494014a47583a6e4b01710f90c
> **Review：** FAIL
> - SA-150｜實作缺陷｜`hook/pre_model_switch.rs` `judge()`：`HookOutcome::Success` 但 stdout 為空（`exit 0` 且無輸出）時 `parse()` 失敗，`onFailure: "block"` 仍阻擋切換（新檔 `judge()` 的 Success→`Err` 分支，約第 175-196 列）。`stop.rs:173-176` 先例：空輸出視為成功，不阻擋。可重現：hook 腳本僅 `exit 0` 並設 `onFailure: "block"`，預期切換生效，實際切換被擋下。
> - SA-150｜實作缺陷｜`hook/pre_model_switch.rs` `top_level()`：頂層 `decision` 為無效值（如 `"deny"`；規範僅允許 block/approve）回傳 `None`，與缺欠 `hookSpecificOutput` 合併為 `Unset`，放行且不記錄失敗，`onFailure: "block"` 不生效（約第 272-279 列；註解稱「整段輸出視為失敗」但呼叫端未照此處理）。可重現：hook 印 `{"decision":"deny"}` 並 `exit 0` ＋ `onFailure: "block"`，預期阻擋，實際切換生效。
> - SA-150｜實作缺陷｜`model_command.rs` `switch_model_with_hooks`：`Hooks::new((*a.settings).clone()).with_plugins(a.plugin_hooks())` 缺 `.with_agent(a.agent_hooks())`（參照 `prompt_hook.rs:58-59`），代理定義的 PreModelSwitch 阻擋對 `/model` 靜默失效，違反 FR-141-01／02（使用者設的阻擋 hook 必須生效、切換不得生效）。
> - SA-150｜實作缺陷｜`interactive.rs:59` 與 `interactive.rs:227`：`active_session` 為迴圈參數且全程未重賦值，`/resume`、`/clear` 後仍帶入舊會話代號；`/model` hook payload 的 `session_id` 非當前會話，違反 NFR-141-07（hook 輸入須含實際會話與工作目錄資訊），應改傳 `current.id`。

> 備註：
> - `ask` 路徑的確認理由直接 `print!`，未經 `for_stdout` 跳脫（`model_command.rs` `run_pre_model_switch` Ask 分支），控制字元可偽造提示；建議改為 `print!("ommd: {} (y/n) ", for_stdout(&reason))`。
> - `PostModelSwitch` 的 `contexts`（additionalContext）在 `model_command.rs` 中僅蒐集未落到下一個請求，與 `hook_events.rs` SUPPORTED 欄位「additionalContext 進入下一請求」及 `docs/usage.md` 新增列的說明有落差；條文未定義呈現位置，歸後續 PR。
> - REQ-141 檔案不存在於 repo（僅 `REQ-149-model-switch-hooks.md`，標註已併入 REQ-141），lead 引用的 FR-141-07／NFR-141-06／07／AC-141-06／08 無法從 repo 條文獨立查證；「切換至目前同一模型不得觸發 hook」等實測節同樣無法對照，上述均未列為 FAIL。
> - 驗收條件已達成：`docs/usage.md` 支援事件表新增 PreModelSwitch／PostModelSwitch 兩列（標「v0.12.0 起，尚未出版」）；`tests/it/sa150_model_switch.rs` 8 項 `sa150_` CLI 整合測試（事件支援、hooks 可註冊、block 維持舊模型、allow 切換新模型、ask 答 n/y、Pre→Post 順序與 session_id/cwd 非空）；`oh-my-moda-hooks` 新增 23＋11 項單元測試；`main.rs` 已依字母序登記 `mod sa150_model_switch;`；無 crates/ 外 .rs、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變動、無資源／策略路徑、無新增憑證（`docs/usage.md:4885`「private-key」為既存內容，不在此 diff）。
> - module_lint：新／改 src 檔中的 `fn` 均未超 100 列上限（`tests/it/` 不納入 fn/file 量測，且 `sa150_model_switch` 已登記 `main.rs`），未以 lint 作為 FAIL 理由；CI 是否對同 head 顯示 PASS 未於本端觀測。

**建議修正點**：在原分支 `SA-150-swe-20263041` 修正、commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-150` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1231 CI FAIL（run 53242060830）（head 246c3fe685a8e89276084273620cc36601357e31）
**來源：** 任務分支 `SA-150-swe-20263041` 的 PR #1231 CI FAIL（run 53242060830）（head 246c3fe685a8e89276084273620cc36601357e31），PR https://github.com/wusung/oh-my-moda/pull/1231
**失敗項目**：CI FAIL（run 53242060830）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d201_hook_events::hooks_command_lists_supported_events run=53242060830 base=53188913091

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-150` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1231 與 main 衝突（head ad5ca89e2ca8820e7274c04a68b557652015a98e）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-150-swe-20263041` 的 PR #1231 與 main 衝突（head ad5ca89e2ca8820e7274c04a68b557652015a98e），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-150` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷
