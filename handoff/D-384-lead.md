**Task ID:** D-384
**From:** lead（triage 擬稿）　**To:** swe-20262796
**執行者：swe-20262796**
**優先度：** Medium，涉權限。**可派**（SA-203 第 3 個 commit 已隨 PR #1149 合入，PR #1122 已合入）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-384-swe-20262796`（`<wt>`，分支 `D-384-swe-20262796`，從 main 建）

# 互動 plan 模式的 `write`／`edit` 改為詢問

## 根因（main `53988ef38`，讀碼；路徑以 `<wt>/oh-my-moda/crates/oh-my-moda-` 為根）

`agent/src/loop_/tool_permission.rs`（約 163-170）呼叫 `plan_gate.rs`（約 12-27）直接 `Deny`，不分互動或 `-p`，且早於 allow 與詢問。
驗收：REQ-203 FR-203-01、AC-203-01（PM 2027-01-01 裁決）與「plan 模式寫入的 CC 實測」節。

## 修法（只拿掉拒絕會開洞，下列一起做）

1. `plan_gate.rs` 加純函式 `can_ask`：非 `headless`、stdin 是 TTY、無 `local_approver`、prompts 非 `Deny`。`-p` 一律看 `headless`，不可用 `answerable`（有 prompt tool 時為真）。
2. `can_ask` 且工具是 `write`／`edit` 時不套 plan 拒絕；其他工具、其他情形照舊。
3. allow 規則、PreToolUse `allow` 的結果（`Allow`／`HookAllow`）改為詢問，沿用 `d009_manual_reason`；`own_file`（主會話計畫檔、scratchpad、存檔輸出）仍放行。`Deny`、`HookAsk` 不動。
4. 約 174 行的計畫檔豁免加 `!is_subagent`，否則子代理可免詢問寫主會話計畫檔。
5. 遠端：受保護路徑目前跳過 plan 拒絕（`plan_guarded`），核准者可放行。有 `local_approver` 時 `write`／`edit` 一律 plan 拒絕（含受保護）。

受保護路徑在 plan 下本來就詢問、不進分類器（`protected.rs` 約 96），只補測試。`offers.rs`、`prompt_answer.rs`、Bash 規則不改。

## 未實測（本單不改行為，問 sa）

背景子代理的寫檔詢問、`NotebookEdit`、互動 plan 下 `PermissionRequest` hook 回 `allow`。

## 衝突與行數

- 未合入且改 `tool_permission.rs`：`SA-437-swe-20262796`（`gate_sync` 拆出 `gate_rules`，本單改動落在後者）、`D-346-swe-20262775`（`on_prompt_permission` 多 `asks_hook`）。後合者併 main 並重跑 `d384_`。
- `tool_permission.rs` 218（`gate_sync` 約 79，上限 100）、`plan_gate.rs` 45、`help.rs` 152，皆不在 module-baseline。邏輯盡量放 `plan_gate.rs`。

## 測試（先寫、確認舊碼失敗）

`cli/tests/it/d384_plan_write_asks.rs`（依字母序登記），以檔案副作用判定。

| 不寫入 | 對照（只改一項，會寫入） |
|---|---|
| `write`／`edit`（有、無 allow）答 No | 答 Yes |
| deny 規則：不詢問 | 拿掉 deny |
| 子代理 `write` 答 No | 答 Yes |
| 子代理寫主會話計畫檔：先詢問 | 主會話寫：不詢問 |
| PTY 內 `-p`（含 allow、hook allow、prompt tool 回 allow） | 拿掉 `-p` |
| `--permission-prompts none` 拒絕／`auto` 仍詢問答 No | 拿掉旗標答 Yes／改 `default` 加 allow |
| `.git/hooks/x` 互動 No | 答 Yes |
| `auto` 啟動後 `/plan` 寫受保護路徑：分類器 0 請求 | 不下 `/plan`：有請求 |
| 遠端 plan（一般、受保護）：核准者未被呼叫 | 遠端非 plan 核准後寫 |

另測：第一次 Yes 後第二次仍詢問。

**前提失效的既有測試：**
- `d314_plan_mode_tui.rs`：`d314_write_is_refused_without_a_prompt`、`d314_the_returned_plan_file_is_writable_until_the_session_changes`（`/clear` 後改為詢問，答 No，否則測試會卡住）。
- `d313_subagent_mode.rs`：`d313_subagent_refused_in_plan_switched_mid_session`（改為詢問，答 No）。
- `loop_/protected_paths/tests.rs` `plan_mode_may_write_only_the_scratchpad`、`sa203_redo_plan_toggle.rs` `plan_mode_from_slash_blocks_writes_in_the_loop`：設 `headless = true`（否則在終端機跑會失敗）。

## 限制與步驟

- Commit（`D-384:`）：測試 → 修正 → `cli/src/args/help.rs`（約 94-95）與 `<wt>/docs/usage.md`（約 597-598，標「v0.12.0 起，尚未出版」）；筆記 `<wt>/docs/notes/swe/D-384.md`。
- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`。
- 本機不跑 `cargo test`／`cargo build`。以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d384_`（項數大於 0），另跑 `d313_`、`d314_`、`sa203_`，agent 跑 `--lib`。隔離 HOME、本機 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認

- **pm：** plan 模式下 `-p` 寫受保護路徑不走 plan 拒絕，讀碼推定 prompt tool 仍可核准；REQ-203 寫「`-p` 拒絕」。本單沿用 triage 預設（不改）；要改則擴充修法 5 並加測試。
- **lead：** SA-437、D-346 同檔未合入，可照派但後合者解衝突。不做 backport。

## Reply

### PM 裁決與 Lead 定案（2027-01-01）

- **plan 模式下 `-p` 寫受保護路徑一律拒絕**，`--permission-prompt-tool` 也不得核准（REQ-203 已註記）。修法 5 擴充：`headless` 與 `local_approver` 相同，`write`／`edit` 一律套 plan 拒絕，含受保護路徑。
- 測試加一列：`-p` plan 模式寫 `.git/hooks/x`，核准工具回 allow → 不寫入，且核准工具沒有收到詢問；對照：同一設定拿掉 plan 模式 → 詢問 1 次並寫入。
- 與 SA-437、D-346 同檔，可以先做，後合者解衝突。

### Lead 補充（2027-01-01，sa 實測 `144e4fe92`）

CC 在 plan 模式的 `-p` 會把寫入交給核准工具，allow 就寫入；ommd 一律拒絕是 PM 定案的安全例外，照前一節實作，並在 `docs/usage.md` 寫明與 CC 不同。

### PM 定案（2027-01-01，REQ-203）：範圍

受保護路徑維持一律拒絕（安全例外）。一般檔案在 plan 模式 `-p` 帶核准工具時要照 CC 交給核准工具，**另立 D-444，不在本單**；本單維持 `-p` 一律拒絕，測試不要寫死成永久規格，註明 D-444 會改。

### 執行者（2027-01-01）：swe-20262796 接手

lead 派工審查結果（2027-01-01）：D-384 目前沒有 swe 在做，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-384-swe-20262796` 有未 commit 改動（9 檔，84 insertions / 16 deletions，含新檔 `tests/it/d384_plan_write_asks.rs`），分支 `D-384-swe-20262796`。由 swe-20262796 接手同一 worktree，**不重置、不丟棄既有改動**，繼續依 D-384-lead.md 執行（測試 → 修正 → help.rs/usage.md 文件 → 筆記），commit 訊息以 `D-384:` 開頭。執行前先以 `git status --short` 確認既有改動仍在，不執行 `git stash`/`git reset --hard`。

### swe-20262796 執行結果（2027-01-01）

D-384 已完成，全部變更已 commit（HEAD `cb6d4b9895`：主要變更 `6725ba69fc` 13 檔 372 insertions / 19 deletions；測試按鍵修正 `cb6d4b9895` 1 檔）。工作樹乾淨，未執行 `task_pr.py`、未合併、未移除 worktree。

驗證輸出：
- `bash scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` → `Finished dev profile [unoptimized + debuginfo] target(s) in 41.97s`，exit 0（僅既有 unused-import 警告）。
- `python3 -I scripts/py/module_lint.py` → `MODULE-LINT OK`，exit 0。
- `quick_test.py test oh-my-moda-cli d384_` → 12 passed, 0 failed（QUICK PASS run 53048353428）。
- `quick_test.py test oh-my-moda-cli d313_` → 7 passed, 0 failed（QUICK PASS run 53048869966）。
- `quick_test.py test oh-my-moda-cli d314_` → 18 passed, 0 failed（QUICK PASS run 53049396111）。
- `quick_test.py test oh-my-moda-cli sa203_` → 4 passed, 0 failed（QUICK PASS run 53049738320）。
- `quick_test.py test oh-my-moda-agent --lib` → 1736 passed, 0 failed（QUICK PASS run 53050091004）。

以上皆在主 tree `/home/ubuntu/Workspace/oh-my-moda/handoff/D-384-lead.md` 的交接單步驟內完成；等候 lead 審查。

### swe-20262796 執行結果（2027-01-01，文件補充；lead 審查 6725ba69fc、cb6d4b9895 回覆）

lead 審查指出 `docs/usage.md` 缺一項，已補完並 commit（`2ff5d69563`，只改文件，1 檔 2 insertions / 2 deletions）：
- 計畫模式標題不再說「互動、`-p` 與子代理相同」，改為「互動 session 詢問使用者、`-p` 與遠端控制一律拒絕」。
- 補寫：`-p` 與遠端控制的 `write`／`edit`，含受保護路徑，即使 `--permission-prompt-tool` 回 allow 也不寫入；這一點與 Claude Code 不同。v0.12.0 起，尚未出版。

不需重跑測試；等候 lead 最終審查。

### Lead 審查 `6725ba69fc`、`cb6d4b9895`（2027-01-01）：程式與測試通過，文件缺一項

`<wt>/docs/usage.md` 約 596-600 行，只改文件，一個 commit（`D-384:`）：

1. 補寫 `-p` 與遠端控制的 `write`／`edit` 一律拒絕，**含受保護路徑**，即使 `--permission-prompt-tool` 回 allow 也不寫入；這一點**與 Claude Code 不同**（前面「Lead 補充」要求寫明）。
2. 上一層標題「互動、`-p` 與子代理相同」已不成立，改掉。

commit 後通知 lead，不需重跑測試。

### Lead（2027-01-01）：放行

**Done：** 文件補充 `2ff5d69563` 已核對，task PR #1193 已開（https://github.com/wusung/oh-my-moda/pull/1193），等 review、CI 與合併。D-444 等本 PR 合入後派。
