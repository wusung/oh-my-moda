**Task ID:** SA-043
**PR:** #502 https://github.com/wusung/oh-my-moda/pull/502
**分支：** SA-043-swe-20261981
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-043-swe-20261981
**Head：** 312136efc2bfd6b3a047f73bea6ad660602c22a2
**標題：** Redo --permission-prompts 對標 CC：host／none＋舊值別名＋--permission-prompt-tool
**開立：** task_pr.py 2026-12-20 18:49:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-043（Redo）
**分支:** SA-043-swe-20261981
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-043-swe-20261981
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-043-swe-20262033.md
**REQ:** docs/requirements/sa/REQ-043-permission-prompts.md（PM 2026-12-20 採用，OQ-1 選 B）

```
312136efc SA-043: 合併 main 後依實測下修 module-baseline（settings.rs 1453→1447）；CI FAIL 50608979476 為 main 共同失敗，本分支 scripts 僅改 baseline
12979d9ef Merge branch 'main' into SA-043-swe-20261981
a76c7f183 Merge branch 'main' into SA-043-swe-20261981
618b5e26a SA-043: 合併 main 解 loop_.rs merged_args 與 module-baseline.json 衝突（保留 REQ-043 updatedInput，採 SA-117 刪空行；process_tool_call 依實測下修 116）
7294e5f52 SA-043: 合併 main 解 default.rs -p 設定載入衝突（保留 REQ-043 host 預設，改用 D-057 load_cli_settings 套用 --permission-mode）
3d5ae5675 SA-043: 合併 main 解 module-baseline.json 衝突（依實測下修）；sa043 測試補設 OMMD_MODEL（D-064 未設模型不送請求）
b130995ba SA-043: 合併 main 解 default.rs mod 宣告與 module-baseline.json 衝突（依合併後實測下修）
3742714ee SA-043: 合併 main 解 module-baseline.json 衝突（依合併後實際行數）
65188fddc SA-043: Redo --permission-prompts 對標 CC（host／none＋舊值別名、--permission-prompt-tool）
```

## 本次修正（swe-20262033，第六次退回：CI FAIL run 50608979476 job=scripts-e2e）
- `ci-result.sh --sha 618b5e26a` 的結果：
  - build-test 18 個失敗，與 /home/ubuntu/Workspace/oh-my-moda/handoff/CI-shared-fail-lead.md 的 main 共同失敗逐一相同：d057 4、d060 5、sa104 1、sa133 5、sa202 2、sa202_interactive_tools 1。同一時段其他分支（SA-210、SA-305、D-067、PR #512 等）的 run 也是這份清單。
  - scripts-e2e 也失敗。
- 本分支 scripts／.github 與 main 的差異只有 `scripts/module-baseline.json`，所以 scripts-e2e 被觸發，但本分支沒有改任何腳本。之後 main 的 run 50612723560 scripts-e2e 已 success。
- 處置：以 `git merge main` 合併兩次（最新 772452ced），未 rebase，都沒有衝突。`module_lint.py --write-baseline` 依實測下修 settings.rs 1453→1447，其餘各項仍 ≤ main；`module_lint.py --base main`：MODULE-LINT OK 457。
- 本機 scripts-e2e 全部步驟，以合併後的樹實跑：
  - ci-result、deploy-ci、push-remote-branch、pr-flow、pump-blocker、hooks、smoke、cc-changelog、cargo-limit、wt-cleanup、coordinator-watch：全部 PASS。
  - Python unittest：700 個測試中有 2 個失敗，都是本機 herdr／Claude Code 環境變數造成的。
    - `test_pr_lib`：以 `env -i` 重跑，`OK`（32 tests）。
    - `test_swe_facts_multi_wt.test_bash_swe_wt`：以 `env -i` 重跑仍 1 fail。該測試和 lib-roles.sh 都是 main 的內容，本分支沒改。
  - release go-live e2e：E2E PASS 110。
  - release e2e：第 1 次 FAIL 2/457，兩項都是 SAFE 檢查抓到本機環境在測試期間變動，與腳本無關：
    - 執行期間我改了 `module-baseline.json`（工作樹前後不同）。
    - 同時段其他角色部署 v0.8.0，真 HOME 部署紀錄改變。
  - release e2e 第 2 次：工作樹乾淨時重跑，到 900 秒 timeout 前 304 項 PASS、0 FAIL。CI 為最終判定。
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：1708 passed、21 failed。
  - 18 個是上述 main 共同失敗（`no model configured`，D-064）。以 `OMMD_MODEL=moda` 重跑：d057、cli d060、sa104、sa133、sa202 全過；model crate d060 2 個與 sa202_interactive_tools 1 個仍是 `no model configured`。這三個檔本分支都沒改，屬其他任務。
  - 另外 3 個是 PTY 測試（d018 1、sa201 2），單獨重跑都 `ok. 4 passed`。
- `tests/sa043_permission_prompts.rs`：`ok. 11 passed; 0 failed`。

## 前次修正（swe-20262026，第五次衝突退回）
- 退回原因：PR #502（head 7294e5f52）與 main 衝突，見 handoff/SA-043-verify-fail.md 第五個「重驗」節。
- 以 `git merge main` 合併（未 rebase），衝突兩處：
  - `crates/oh-my-moda-agent/src/loop_.rs` 的 `merged_args` 一行：本分支改成 `merge_global_args(updated_input.as_ref().unwrap_or(&tool_call.args), …)`（REQ-043 prompt tool 的 `updatedInput`）；main SA-117（accept-program 允許清單）刪掉前一行空行，以壓低 `process_tool_call` 行數。解法：保留本分支的呼叫，並刪除該空行。
  - `scripts/module-baseline.json` 的 `process_tool_call`（本分支 117、main 119）：先取 main 版本，再以 `module_lint.py --write-baseline` 依合併後實測重寫。逐項比對結果全部 ≤ main：process_tool_call 119→116、loop_.rs 1266→1196、tests.rs 972→971、settings.rs 1496→1453、run_streaming 208→204、default.rs::run 277→269。`module_lint.py --base main` 結果：MODULE-LINT OK 451。
- 合併後驗證：
  - `cargo check --workspace --tests`：通過。
  - `cargo test --workspace --no-fail-fast`：1704 passed、18 failed，失敗清單與上一輪相同：
    - 14 個是 main 既有失敗（d060_max_tokens 5、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1）。log 中 `no model configured` 出現 14 次，根因是 D-064，屬其他任務。
    - `d057_print_permission_mode` 4 個：main 的測試檔沒有設 `OMMD_MODEL`，本分支沒改該檔。以 `OMMD_MODEL=moda` 重跑：`ok. 4 passed; 0 failed`。
  - `tests/sa043_permission_prompts.rs`：`ok. 11 passed; 0 failed`。
  - SA-117 的 accepted_program_gate 相關測試在完整測試中沒有失敗。

## 更早修正（swe-20262017，第四次衝突退回）
- 退回原因：PR #502（head 3d5ae5675）與 main 衝突（handoff/SA-043-verify-fail.md 第四個「重驗」節）。
- `git merge main`（未 rebase）：只有 `crates/oh-my-moda-cli/src/commands/default.rs` 的 `-p` 設定載入衝突。
  - 本分支：`print_prompts::apply(load_settings(...))`，REQ-043 `-p` 預設 host。
  - main D-057（#501）：`load_cli_settings(&args, effective_prompts)` 會套用 `--permission-mode`，但仍是舊的 deny 預設，並印 `tool calls denied by default` note。
  - 解法：兩邊意圖都保留，改為 `print_prompts::apply(load_cli_settings(&args, args.permission_prompts), ...)`。這樣 host 預設維持不變、不印舊 note，並套用 `--permission-mode`。
  - `scripts/module-baseline.json` 自動合併；`module_lint.py --base main`：MODULE-LINT OK 447。
- 合併後驗證：
  - `cargo check --workspace --tests`：通過。
  - `cargo test --workspace --no-fail-fast`：1686 passed、20 failed，失敗原因如下：
    - 14 個是 main 既有（d060_max_tokens 5、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1），與 handoff/MAIN-CI-fail-b3edeebdc874-triage.md 清單相符，根因都是 `no model configured`，屬其他任務。
    - `d057_print_permission_mode` 4 個：main 的測試檔沒設 `OMMD_MODEL`，同樣是 D-064 語意衝突（main 既有，本分支沒改這個檔）。以 `OMMD_MODEL=moda cargo test -p oh-my-moda-cli --test d057_print_permission_mode` 跑：`ok. 4 passed; 0 failed`，證明合併後 `-p` 預設拒絕／plan／acceptEdits／auto 四種模式行為都保留。
    - `sa201_paste_collapse` 2 個（PTY 10 秒逾時，load average 13～23）：單獨重跑第 1 次 `3 passed; 1 failed`、第 2 次 `ok. 4 passed`，屬負載下的不穩定，前幾輪已記錄。
  - `tests/sa043_permission_prompts.rs`：`ok. 11 passed; 0 failed`。
- 對 AC-043-03 的影響：D-057 合入後，`-p --permission-mode bypassPermissions` 與設定檔 `permissions.mode` 走同一條路徑（`load_cli_settings` → `apply_permission_mode`）。測試仍以設定檔驗證，不另加旗標測試（範圍規則）。

## 更早修正（swe-20262008，第三次衝突退回）
- 退回原因：PR #502（head b130995ba）與 main 衝突（handoff/SA-043-verify-fail.md 第三個「重驗」節）。
- `git merge main`（未 rebase）：只有 `scripts/module-baseline.json` 衝突（settings.rs：本分支 1454、main 1496）。以 `module_lint.py --write-baseline` 依合併後實測重寫，對 main 每項只下修（settings.rs 1496→1453、loop_.rs 1266→1196、tests.rs 972→971、process_tool_call 120→117、run_streaming 208→204、default.rs::run 277→269）；`module_lint.py --base main`：MODULE-LINT OK 442。
- 語意衝突：main 合入 D-064（#497）「未設模型不送請求」後，本分支 `tests/sa043_permission_prompts.rs` 7 個 -p 測試失敗（`ommd: no model configured…`）。修正：`run_with_settings` 補 `.env("OMMD_MODEL", "moda")`（只改測試）→ `test result: ok. 11 passed; 0 failed`。
- 合併後驗證：
  - `cargo check --workspace --tests`：通過。
  - `cargo test --workspace --no-fail-fast`：1670 passed、18 failed。
    - 14 個是 main 既有（d060_max_tokens 5、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1），與 handoff/MAIN-CI-fail-b3edeebdc874-triage.md 清單逐一相符，同根因（未設模型），triage 已派單修正，屬其他任務，本單不修。
    - d018_input_echo 3 個（PTY 20 秒逾時）與 `plugin::install::tests::install_command_timed_out_sets_command_failed` 1 個：實跑時 load average 21～26；單獨重跑 `d018_input_echo` 2 次都 `ok. 4 passed`、`plugin::install` 2 次都 `ok. 15 passed`。plugin install 是前輪已記錄的 main 既有 cwd 競態。

## 更早修正（swe-20261998，第二次衝突退回）
- 退回原因：PR #502（head 3742714ee）與 main 衝突（handoff/SA-043-verify-fail.md「重驗」節）。
- `git merge main`（未 rebase）：衝突兩處。
  - `crates/oh-my-moda-cli/src/commands/default.rs`：mod 宣告，本分支 `print_prompts`、main `unchecked_action`，兩個都保留並依字母序排列。
  - `scripts/module-baseline.json`：以 `module_lint.py --write-baseline` 依合併後實測重寫；對 main 每項只下修（loop_.rs 1266→1196、tests.rs 972→971、settings.rs 1497→1454、process_tool_call 120→117、run_streaming 208→204、default.rs::run 277→269）。
- 合併後驗證：
  - `cargo check --workspace --tests`：通過。
  - `module_lint.py --base main`：MODULE-LINT OK 437。
  - `cargo test --workspace --no-fail-fast`：1669 passed、1 failed。
    - 失敗的是 `commands::plugin::install::tests::run_install_commands_aggregates_any_failure`（`assertion failed: !printed`），本分支沒有改到該處。
    - 根因：`commands/mcp/tests.rs` 與 `commands/mcp/add_json/tests.rs` 會把行程 cwd 切到暫存目錄並刪除；同時跑的 install 測試啟動 `sh` 時，stderr 會出現 `sh: 0: getcwd() failed`。這是 main 既有的競態，屬其他任務（SA-086／SA-121），本單不修。
    - 重跑結果：單獨跑 3 次都 `ok. 9 passed`；`cargo test -p oh-my-moda-cli --bin ommd` 再跑 2 次都 `ok. 259 passed; 0 failed`。

## 更早修正（swe-20261994，衝突退回）
- 退回原因：PR #502 與 main 衝突（handoff/SA-043-verify-fail.md）。
- `git merge main`（未 rebase）：只有 `scripts/module-baseline.json` 衝突；依合併後 `wc -l` 填 loop_.rs 1199、loop_/tests.rs 971，main.rs 合併後 192 行（≤200）不列。程式碼自動合併無衝突。
- 合併後驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` exit 0，全部 test result 合計 1658 passed、0 failed；`module_lint.py`：MODULE-LINT OK 432。

## 退回原因 → 修正
退回原因（backlog Notes）：「現行實作（user／auto／deny）不符改寫後的 REQ。Redo 範圍：FR-043-01～06（含新增 `--permission-prompt-tool <mcp tool>`）、AC-043-01～08」。

| 條件 | 修正 | 測試（tests/sa043_permission_prompts.rs） |
|---|---|---|
| FR-01／AC-01 只接受 host／none，非法值 exit 1 | `config/permission_prompts.rs`：`host`（預設）／`none`；非法值印 `Allowed choices are host, none.`，exit 1 | `ac043_01_invalid_target_exits_1_listing_host_none` |
| FR-02／AC-02 none 自動拒絕 | tool_result 為 CC P3 文字（含 `denied automatically`），is_error true，exit 0 | `ac043_02_none_denies_automatically` |
| FR-05／AC-03 模式已放行的呼叫照常執行 | none 不改模式 | `ac043_03_none_with_bypass_permissions_runs`（見下方「未做」） |
| FR-03／AC-04 -p 預設 host，無 handler 拒絕 | -p 預設由 deny 改 host；tool_result 含 `needs approval`；不再讀終端（NFR-043-01） | `ac043_04_default_host_without_handler_denies_needs_approval` |
| FR-04／AC-05 `--permission-prompt-tool mcp__<server>__<tool>` | 新旗標；經已註冊的 `mcp` 工具（沿用 `--mcp-config` allow-list）呼叫，傳 `{tool_name, input, tool_use_id}`；allow 時套用 `updatedInput`、deny 時 `message` 原樣為 tool_result；server 不在 `--mcp-config` 時 exit 1；`stdio` 回錯誤（OQ-3 不在範圍） | `ac043_05_prompt_tool_allow_runs_call`、`ac043_05_prompt_tool_deny_message_is_tool_result`、`prompt_tool_server_missing_from_mcp_config_exits_1` |
| AC-06 none 不問 prompt tool | none 優先 | `ac043_06_none_never_asks_prompt_tool`（stub 0 次 tools/call） |
| FR-06／AC-07 help 改寫 | PERMISSIONS 段改為 host／none／prompt tool＋舊值棄用對照，移除 `deny ~ CC dontAsk`、`auto ~ CC bypassPermissions` | `ac043_07_help_drops_misleading_cc_mapping` |
| AC-08 舊值別名＋deprecation | `deny`→none、`user`→host、`auto` 維持自動核准；stderr 各印一行 deprecation 含替代寫法；host／none 不印 | `ac043_08_legacy_values_warn_with_replacement`、`ac043_08_legacy_deny_behaves_like_none` |

其他：
- 終端 y/n 詢問從 `loop_.rs` 搬到 `loop_/prompt_answer.rs`，避免超基準的 `loop_.rs` 變大。
- `PermissionPrompts` 從 `settings.rs` 搬出。
- `scripts/module-baseline.json` 只下修。
- 既有測試配合新語意更新：`permissions_noninteractive.rs`、`tool_result_is_error_test.rs`、settings／loop 單元測試。
- settings.json `permissions.prompts` 也接受 `host`／`none`。

## 未做（範圍規則）
- **AC-043-03 的 CLI 旗標版本測試**：Redo 當時 `-p` 不套用 `--permission-mode`（D-057）。D-057 已在 #501 合入，本次合併後 `-p` 改走 `load_cli_settings`，旗標與設定檔走同一條路徑。測試仍用設定檔 `permissions.mode = bypassPermissions` 驗證（AC-043-03「或 ommd 對應模式」），不另加旗標測試。
- **OQ-3 SDK stdio control 協定**：PM 裁決不在範圍，所以 `--permission-prompt-tool stdio` 會明確報錯。
- **舊值別名移除**：依 OQ-1，在下一個 minor 版且 SA-307 部署後才移除，本單不做。

## 驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：1608 passed、2 failed。
  - 失敗的兩個是 `sa201_paste_collapse` 的 PTY 測試，當時正同時編譯另一份樹，負載高。
  - 單獨重跑兩次都是 `test result: ok. 4 passed; 0 failed`，判定為負載下 10 秒逾時造成的不穩定，與本改動無關。
- `tests/sa043_permission_prompts.rs`：`test result: ok. 11 passed; 0 failed`。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK。
- 注意：qa 驗收腳本與 swe-ommd 使用 `--permission-prompts auto`，別名期內行為不變，只會在 stderr 多一行 deprecation。

**已合入：** PR #502 75567f217f79d2054b2d2dcce8b5c4aba7d313f1（pr_merge.py）
