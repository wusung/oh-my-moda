**Task ID:** SA-348
**PR:** #948 https://github.com/wusung/oh-my-moda/pull/948
**分支：** SA-348-swe-20262577
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262577
**Head：** e393da919f828894f38200b2a171e945553e5eae
**標題：** SA-348: 執行外掛附的 hook（批次 1b）
**開立：** task_pr.py 2026-12-29 07:00:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

REQ-311 批次 1b：外掛附的 hook 會執行（PreToolUse、Stop、Interrupt），與設定檔 hook 共用同一套執行端。

**行為變更（給 changelog）：升級後，已安裝外掛的 hook 會開始執行。** 升級後第一次啟動，已啟用且含 hook 的外掛會在 stderr 顯示一次告知（名稱、事件與數量、停用指令），之後登錄檔記錄為已告知。

## 裁決對照（handoff/SA-348-1b-lead.md）

- 裁決 1 一套執行端；子代理無條件沿用外掛（不依賴 Skill 工具）；解壓縮目錄 `Arc<TempDir>` 共用。
- 裁決 2 只在 `HookScope::All` 執行；`--bare`、`--safe-mode`、`disableAllHooks`、`allowManagedHooksOnly` 不執行（managed 強制啟用外掛未做，見下）。
- 裁決 3 同名外掛只執行先載入者。
- 裁決 4 資料目錄 `~/.ommd/plugins/data/<id>/`（0700，第一次執行時建立）；uninstall 刪除（符號連結只移除連結）；update 保留。
- 裁決 5 `${user_config.` 不執行。裁決 6 外掛目錄不存在依 onFailure。
- 裁決 7 不支援項目：**不支援的事件**（如 SessionStart、UserPromptSubmit）略過並警告；**已知但不支援的類型**（prompt、agent、mcp_tool）略過並警告，但 **PreToolUse 且 `onFailure: "block"` 會保留並擋下符合的工具呼叫**（不可放行）；**不明類型**：PreToolUse／PermissionRequest 整個外掛不載入，其他事件略過該筆；`if`、`async` 警告後照常執行（忽略 `if`，帶 `if` 的 hook 會對所有符合 matcher 的呼叫執行）。D-201 的整體警告已移除。
- 裁決 8 exit 2 理由：`PreToolUse:<工具> hook error: [<命令>]: <stderr>` + 空行 + `This hook comes from the <名稱> plugin.`
- 裁決 9 `ommd hooks` 列出已啟用外掛的 hook；`plugin details` 列出事件、matcher、命令（http 只列網址）。
- 裁決 10 install／update 列出事件與數量；`install --json` 增加 `hooks`；啟用、停用、解除安裝說明進行中會話不受影響。
- 裁決 11 登錄檔選用欄位 `hooks_notified`（缺少時會話啟動告知一次並寫回，保留未知欄位；政策不允許時不顯示、不寫回）。
- 裁決 12 互動模式未信任時不執行外掛 hook（E9 驗證）；本批沒有新的信任機制。
- 裁決 13 HTTP hook 沿用既有網址與變數清單限制。

## E1～E13 對應的測試（crates/oh-my-moda-cli/tests/it/）

- E1 宣告形式、zip、已安裝外掛的新會話：`sa348_install.rs`、`sa348_run_hooks.rs`
- E2 三個變數、0700、`$(touch evil)` 與引號：`sa348_run_hooks.rs`（shell 與 args 兩種寫法）
- E3 exit 2 理由送進模型、ask 的 `[plugin:g]`、allow／deny 合併、同命令計數：`sa348_run_hooks.rs`、`sa348_ask.rs`
- E4 無執行權限、會話中移走目錄、載入期目錄不存在：`sa348_run_hooks.rs`、`sa348_install.rs`；**失敗的畫面顯示**：`sa348_pty.rs`（互動模式）
- E5 `--bare`、`--safe-mode`、`disableAllHooks`、`allowManagedHooksOnly`，對照組：`sa348_run_hooks.rs`
- E6 告知先於執行、stdout 不變、唯讀登錄檔：`sa348_notice.rs`
- E7 環境不含金鑰、逐項警告各一次、http 允許清單：`sa348_run_hooks.rs`、`sa348_load_hooks.rs`
- E8 子代理（matcher Bash、exit 2 與 exit 0 對照）、.zip 腳本在子代理中執行、同名外掛只執行一個：`sa348_subagent.rs`
- E9 未信任不執行（pty，`sb.hits()==0`）、停用後同會話仍執行、新會話不觸發：`sa348_trust.rs`
- E10 Interrupt 的外掛 hook（SIGINT）：`sa348_interrupt.rs`
- E11 uninstall 刪除資料目錄、符號連結只移除連結：`sa348_install.rs`
- E12 `${user_config.}` 不執行；block 擋下，理由含 user_config：`sa348_run_hooks.rs`、`sa348_pty.rs`
- 另：`sa348_model.rs` 是測試共用的 stub（跳過 GET /v1/models，依序回覆）。

## 測試結果

- `sa348_` 整組（final head `e393da919`）：quick run **52403832438**，53 passed、0 failed、**0 SKIPPED**（log 已檢查）。
- 先前在 `8ec60c784` 跑的五組：hooks lib hook（run 52400939379，79 passed）、agent lib plugin（run 52401178876，69 passed）。`e393da919` 之後只改 `sa348_*` 測試，依 lead 指示不重跑其餘組。
- `cli d201_`、`cli d177_`、`cli plugin` 三組在 `8ec60c784` 之後沒有在最終 head 重跑；`cli plugin` 在更早的一次 run 失敗於 git safe directory 的環境訊息（與本單的測試無關，但尚未在最終 head 確認）。

## 已知限制與未做項目

- **批次 4（FR-311-14）、`/reload-plugins`、managed 強制啟用外掛：未做**（裁決 14）。
- `-p` 不顯示非阻擋的 hook 失敗、也不送進模型（D-075 既有規則）；需要擋下時請設 `onFailure: "block"`（已寫進 usage.md）。
- `if` 欄位被忽略（警告，但照常執行）；`if` 的語意之後實作。
- 外掛 hook 的 `Interrupt` 只驗證 SIGINT 管道（E10）；timeout 與 `ommd stop` 管道未測。
- 測試環境沒有 socat（沙箱不可用，Bash 無沙箱執行）；測試以 `sandbox unavailable` 警告的方式仍可通過。

## 測試中發現並修正的寫法問題（非產品缺陷）

- d214 stub 把 GET /v1/models 也算進回覆順序（改用 `sa348_model.rs`）。
- sa341 stub 的回覆計數跟著 Env 走（每個形式獨立 Env）。
- 本機路徑安裝的登錄名稱是目錄名稱，manifest 的 name 不同（e9 的停用指令改用登錄名稱）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
