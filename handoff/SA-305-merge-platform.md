**Task ID:** SA-305
**PR:** #492 https://github.com/wusung/oh-my-moda/pull/492
**分支：** SA-305-swe-20261957
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957
**Head：** 116374a2bf3b03080bcd3c03b70dfe55e364f692
**標題：** SA-305: MCP tools/list 接線，以 mcp__<server>__<tool> 個別工具提供（REQ-287）
**開立：** task_pr.py 2026-12-20 19:22:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-305　**分支:** SA-305-swe-20261957　**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-305-swe-20261957

## 本次修正（2026-12-20 swe-20262044，退回原因：與 main 衝突，head 770af63e5）
`git merge main`（main 0de0b1b71，不 rebase）後處理：
| 項目 | 處置 | 原因 |
|---|---|---|
| `oh-my-moda-agent/src/loop_.rs` `permission_gate`（唯一文字衝突） | `apply_gate(self.plan_mode.get(), …)` 取 main；`let rule = accepted_program_gate::apply(…, if let Some(d) = mcp_tool::rule_decision(…) { d } else { evaluate_rules(…) })` 取本分支 | main SA-203（3bd41c6f9）改用 session plan_mode 作為 gate 的 mode，同時帶回 SA-117 舊版內層的通用 `mcp`／`evaluate_mcp_for_tool_args` 分支；本分支依 FR-287-08 已移除通用 `mcp`，改以 FR-287-09 `rule_decision` 全名比對。逐個參數取捨，不整段擇一 |

語意衝突檢查：`git diff 770af63e5...MERGE_HEAD -- oh-my-moda` 新增的程式碼中，用到通用 `mcp`（`"mcp"`／`evaluate_mcp_for_tool_args`／`call_tool`）的只有上述衝突行；其餘命中都在文件和驗收證據。`sa203_redo_plan_toggle` 9 passed。

```
$ git log --oneline main..HEAD
116374a2b SA-305: merge main 解衝突（loop_.rs：apply_gate 取 main SA-203 session plan_mode，rule 判定保留 mcp_tool::rule_decision）；筆記
770af63e5 SA-305: merge main 解衝突（loop_.rs：SA-117 accepted_program_gate::apply 包住 mcp_tool::rule_decision 判定）
6d549a0ed SA-305: sa305 整合測試設 OMMD_MODEL（D-064 移除預設模型後 15 項 CI 失敗）
ff77c34f4 SA-305: merge main 解衝突（module-baseline.json：取 main decide 108、刪已符合的 register_effective_tools）
11d85ac75 SA-305: merge main 解衝突（loop_.rs：SA-202 debug_tools::announce 包住 synced_tool_definitions）
b8a1a049b SA-305: merge main 解衝突（pool.rs slot＋SA-016 debug log 並存；FR-287-06 細節接 --debug=mcp）
9ca05065b SA-305: merge main 解衝突（D-052 測試改用 mcp__<server>__echo）
1a4496aa0 SA-305: MCP tools/list 接線，以 mcp__<server>__<tool> 個別工具提供（REQ-287）
```

本輪驗證：
- `cargo check --workspace --tests`：Finished（EXIT 0）
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 463（SHRINK `oh-my-moda-config/src/settings.rs` 1496→1490 是 main 既有狀況，該檔與 main 相同，不屬本任務，不動基準檔）
- `cargo test --workspace --no-fail-fast`：136 個 test result，134 個 ok。本任務相關全部 ok：sa305_name_limit_test 4、sa305_mcp_permissions 3、sa305_mcp_tools_list 12、d036_mcp_shutdown 1、d052_mcp_session_load 5、mcp_stdio_tool_test 4、mcp_strict_test 5 passed; 0 failed。
- FAILED 的 2 個 binary：`oh-my-moda-cli/tests/d060_max_tokens.rs`（0/3：a/b/d）、`oh-my-moda-model/tests/d060_max_tokens.rs`（6/8：f_moda×2），stderr 都是 `no model configured`。兩個測試檔與 main 相同，不在本分支改動清單內，與 `handoff/D-060-unblock-main-swe.md` 記載、由 PR #514 修的 5 項完全一致。**屬 main 既有失敗，是其他任務，本 PR 不修**；#514 合入前，CI 在這 5 項仍會 FAIL。上一輪的 d057／sa104／sa133／sa202 失敗已隨 #513 進 main，本輪都通過。
- CI 為最終判定。

---
（以下為前一輪 PR 說明）

## 本次修正（2026-12-20 swe-20262024，退回原因：與 main 衝突，head 6d549a0ed）
`git merge main`（main 2e85869bf，不 rebase）後處理：
| 項目 | 處置 | 原因 |
|---|---|---|
| `oh-my-moda-agent/src/loop_.rs` `permission_gate`（唯一文字衝突） | `let rule = accepted_program_gate::apply(tool_name, tool_args, &cwd, if let Some(d) = mcp_tool::rule_decision(…) { d } else { evaluate_rules(…) });` | main SA-117 #475 以 accept-program 允許清單包住規則判定（只作用於 bash）；main 內層仍有通用 `mcp` 的 `evaluate_mcp_for_tool_args` 分支，本分支已依 FR-287-08 移除通用 `mcp`，改以 FR-287-09 `rule_decision` 全名比對。外層取 main、內層取本分支 |

語意衝突檢查：`git diff $(git merge-base 6d549a0ed main) main -- '*.rs' '*.sh'` 新增行中使用通用 `mcp`（`"mcp"`／`call_tool`／`HUB_KEY`／`evaluate_mcp_for_tool_args`）的只有上述衝突行。

```
$ git log --oneline main..HEAD（SA-305 commit）
770af63e5 SA-305: merge main 解衝突（loop_.rs：SA-117 accepted_program_gate::apply 包住 mcp_tool::rule_decision 判定）
6d549a0ed SA-305: sa305 整合測試設 OMMD_MODEL（D-064 移除預設模型後 15 項 CI 失敗）
ff77c34f4 SA-305: merge main 解衝突（module-baseline.json：取 main decide 108、刪已符合的 register_effective_tools）
11d85ac75 SA-305: merge main 解衝突（loop_.rs：SA-202 debug_tools::announce 包住 synced_tool_definitions）
b8a1a049b SA-305: merge main 解衝突（pool.rs slot＋SA-016 debug log 並存；FR-287-06 細節接 --debug=mcp）
9ca05065b SA-305: merge main 解衝突（D-052 測試改用 mcp__<server>__echo）
1a4496aa0 SA-305: MCP tools/list 接線，以 mcp__<server>__<tool> 個別工具提供（REQ-287）
```

本輪驗證：
- `cargo check --workspace --tests`：EXIT 0
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 455
- `cargo test --workspace --no-fail-fast`：131 個 test result；本任務相關全部 ok：sa305_name_limit_test 4、sa305_mcp_permissions 3、sa305_mcp_tools_list 12、d036_mcp_shutdown 1、d052_mcp_session_load 5、mcp_stdio_tool_test 4、mcp_strict_test 5 passed; 0 failed。
- FAILED 的 7 個 binary：`d057_print_permission_mode`（0/4）、`d060_max_tokens`（0/3、6/8）、`sa104_background_flow`（2/3）、`sa133_unchecked_action`（0/5）、`sa202`（1/3）、`sa202_interactive_tools`（0/1）——stderr 皆 `ommd: no model configured …`（14 處），測試檔都不在 `git diff main --name-only -- '*/tests/*'` 清單內（與 main 相同）。**屬 main 既有失敗（D-064 後未設 OMMD_MODEL），其他任務，本 PR 不修**；d057 由 MAIN-CI-fail-b3edeebdc874（PR #513）處理。
- CI 為最終判定。

---
（以下為前一輪 PR 說明）

## 本次修正（2026-12-20 swe-20262014，退回原因：CI FAIL run 50601107596，head ff77c34f4）
| 項目 | 處置 | 原因 |
|---|---|---|
| `cli/tests/sa305_support/mod.rs` `run()` | 啟動 ommd 時加 `.env("OMMD_MODEL", "moda")`（與 `d052_mcp_session_load.rs` 相同做法） | CI NEWFAIL 15 項（sa305_mcp_permissions 3、sa305_mcp_tools_list 12）皆為 `ommd: no model configured …`：D-064（452c795f8）移除預設模型後，本分支測試未指定模型，ommd 向 mock 取模型清單失敗即退出。產品碼未改 |

與 main（285b7b956）：`git merge-tree --write-tree main HEAD` 無衝突，未 merge main；main 新進改動僅 docs 歷史 log 出現通用 `mcp`，無語意衝突。

```
$ git log --oneline main..HEAD
6d549a0ed SA-305: sa305 整合測試設 OMMD_MODEL（D-064 移除預設模型後 15 項 CI 失敗）
ff77c34f4 SA-305: merge main 解衝突（module-baseline.json：取 main decide 108、刪已符合的 register_effective_tools）
11d85ac75 SA-305: merge main 解衝突（loop_.rs：SA-202 debug_tools::announce 包住 synced_tool_definitions）
b8a1a049b SA-305: merge main 解衝突（pool.rs slot＋SA-016 debug log 並存；FR-287-06 細節接 --debug=mcp）
9ca05065b SA-305: merge main 解衝突（D-052 測試改用 mcp__<server>__echo）
1a4496aa0 SA-305: MCP tools/list 接線，以 mcp__<server>__<tool> 個別工具提供（REQ-287）
```

本輪驗證：
- `cargo test -p oh-my-moda-cli --test sa305_mcp_permissions --test sa305_mcp_tools_list`：3 passed; 0 failed／12 passed; 0 failed（修正前本機 sa305_mcp_permissions 0 passed; 3 failed，tools_list 因前一個 binary 失敗未執行，以 CI 清單為準）
- `cargo check --workspace --tests`：EXIT 0
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 446
- `cargo test --workspace --no-fail-fast`：130 個 test result，FAILED 的 binary：`d060_max_tokens`（0/3、6/8）、`sa104_background_flow`（2/3）、`sa133_unchecked_action`（0/5）、`sa202`（1/3）、`sa202_interactive_tools`（0/1）——stderr 皆 `no model configured`，測試檔與 main 相同（本分支未改），與前一輪在 main detached worktree 實測結果一致，CI 的 NEWFAIL 清單也未列入，**屬 main 既有失敗（D-064 後未設 OMMD_MODEL），其他任務，本 PR 不修**；`sa201_paste_collapse`（2/4，PTY 10 s 逾時）單獨重跑 2 次 4/4 ok。
- CI 為最終判定。

---
（以下為前一輪 PR 說明）

## 本次修正（2026-12-20 swe-20262009，退回原因：與 main 衝突，head 11d85ac75）
`git merge main`（main a65d72003，不 rebase；合併後與 main e77385c2d 已無衝突）後處理：
| 項目 | 處置 | 原因 |
|---|---|---|
| `scripts/module-baseline.json`（唯一文字衝突） | `permission.rs::decide` 取 main 的 108；刪除 `tools.rs::register_effective_tools` 列 | 基準只能下修；`module_lint.py` 回報 `SHRINK … register_effective_tools 103 -> 已符合` |

語意衝突檢查：`git diff c506716a4 main -- '*.rs' '*.sh'` 中 main 新進程式與測試沒有使用通用 `mcp` 工具（只有 `docs/bootstrap/regress-cfb2fef21.md` 歷史 log 出現）。

```
$ git log --oneline main..HEAD（SA-305 commit）
ff77c34f4 SA-305: merge main 解衝突（module-baseline.json：取 main decide 108、刪已符合的 register_effective_tools）
11d85ac75 SA-305: merge main 解衝突（loop_.rs：SA-202 debug_tools::announce 包住 synced_tool_definitions）
b8a1a049b SA-305: merge main 解衝突（pool.rs slot＋SA-016 debug log 並存；FR-287-06 細節接 --debug=mcp）
9ca05065b SA-305: merge main 解衝突（D-052 測試改用 mcp__<server>__echo）
1a4496aa0 SA-305: MCP tools/list 接線，以 mcp__<server>__<tool> 個別工具提供（REQ-287）
```

本輪驗證：
- `cargo check --workspace --tests`：EXIT 0
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 446
- `cargo test --workspace --no-fail-fast`：130 個 test result，失敗 6 個：
  - `d060_max_tokens`（3）、`sa133_unchecked_action`（5）、`sa202`（2）、`sa202_interactive_tools`（1）、`sa104_background_flow`（1）：stderr 為 `ommd: no model configured …`。**main 既有失敗，非本分支引入**：測試檔與 main 相同（`git diff main` 0 行），在 main e77385c2d 的 detached worktree 實跑同一批測試，結果相同（0/3、0/5、1/3、0/1、2/3 passed）。來源為 D-064（452c795f8）移除預設模型後這些測試未設 `OMMD_MODEL`；屬其他任務，本 PR 不修，請 lead 另行派工。
  - `d018_input_echo`（2，PTY `prompt never appeared`，平行負載逾時）：單獨重跑 2 次 4/4 ok。
- CI 為最終判定。

---
（以下為前一輪 PR 說明）

## 本次修正（2026-12-20 swe-20261999，退回原因：與 main 衝突，head b8a1a049b）
`git merge main`（main c506716a4，不 rebase）後處理：
| 項目 | 處置 | 原因 |
|---|---|---|
| `oh-my-moda-agent/src/loop_.rs`（唯一文字衝突，`run` 與 `run_streaming` 各一處） | 改為 `debug_tools::announce(self.synced_tool_definitions().await)` | main SA-202 #491 以 `announce` 包住送出的工具定義（FR-202-04）；本分支在同一行先同步 MCP 工具。兩者組合：先同步再印，`OMMD_DEBUG` 印出的清單含 `mcp__<server>__<tool>` |

語意衝突檢查：`git diff $(git merge-base b8a1a049b main) main -- oh-my-moda` 中 main 新進程式與測試（含 sa202*.rs、debug_tools/tests.rs、SA-202.sh）沒有使用通用 `mcp` 工具（`"mcp"`／`call_tool`／`HUB_KEY`）。

```
$ git log --oneline main..HEAD
11d85ac75 SA-305: merge main 解衝突（loop_.rs：SA-202 debug_tools::announce 包住 synced_tool_definitions）
b8a1a049b SA-305: merge main 解衝突（pool.rs slot＋SA-016 debug log 並存；FR-287-06 細節接 --debug=mcp）
9ca05065b SA-305: merge main 解衝突（D-052 測試改用 mcp__<server>__echo）
1a4496aa0 SA-305: MCP tools/list 接線，以 mcp__<server>__<tool> 個別工具提供（REQ-287）
```

本輪驗證：
- `cargo check --workspace --tests`：EXIT 0
- `cargo test --workspace --no-fail-fast`：EXIT 0；128 個 test result 全部 ok，0 failed
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 441（loop_.rs 1266 行＝main 基準）

---
（以下為前一輪 PR 說明）

## 本次修正（2026-12-20 swe-20261990，退回原因：與 main 衝突，head 9ca05065b）
`git merge main`（不 rebase）後處理：
| 項目 | 處置 | 原因 |
|---|---|---|
| `oh-my-moda-mcp/src/pool.rs`（唯一文字衝突） | 保留本分支每 server 一個 `slots`（NFR-287-02 平行連線），併入 main SA-016 的 `debug::log("mcp", …)`（pool 建立、啟動、失敗、連線成功四行） | 兩邊改同一函式 |
| `agent/src/tool/mcp_tool/report.rs` | FR-287-06 除錯細節：`--debug` 類別 `mcp` 啟用時寫 `debug::log("mcp", …)`，否則沿用 `OMMD_DEBUG` | SA-016 合入後 ommd 已有 `--debug [filter]`（對標 CC），原 PR 說明「ommd 沒有 `--debug` 旗標」不再成立 |
| `cli/tests/sa305_mcp_tools_list.rs` | 新增 `ac_287_06_debug_flag_mcp_category_writes_detail` | 驗證 `--debug=mcp` 輸出 `[DEBUG] [mcp] MCP server "t": command=…` 與 `-32042`，stdout 不含 |

語意衝突檢查：`git diff 914c66bfe main -- oh-my-moda/crates` 中 main 新進程式與測試沒有使用通用 `mcp` 工具（`"operation": "call_tool"`／`HUB_KEY`）。

```
$ git log --oneline main..HEAD
b8a1a049b SA-305: merge main 解衝突（pool.rs slot＋SA-016 debug log 並存；FR-287-06 細節接 --debug=mcp）
9ca05065b SA-305: merge main 解衝突（D-052 測試改用 mcp__<server>__echo）
1a4496aa0 SA-305: MCP tools/list 接線，以 mcp__<server>__<tool> 個別工具提供（REQ-287）
```

本輪驗證：
- `cargo check --workspace --tests`：EXIT 0
- `cargo test -p oh-my-moda-cli --test sa305_mcp_tools_list --test d052_mcp_session_load --test sa016_debug`：12／5／8 passed; 0 failed
- `cargo test --workspace --no-fail-fast`：124 個 test result 中 123 個 ok；唯一失敗 `d018_input_echo`（`d018_per_key_echo_visible_before_enter`、`d018_backspace_edits_line`：`prompt never appeared; output: ""`，PTY 在平行負載下 10 s 逾時；本分支未改 d018 路徑），單獨重跑 3 次 4/4 ok。CI 為最終判定。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 433

---
（以下為前一輪 PR 說明）
## 本次修正（2026-12-20 swe-20261974，退回原因：與 main 衝突）
`git merge main`（不 rebase）後處理：
| 項目 | 處置 | 原因 |
|---|---|---|
| `oh-my-moda-config/src/lib.rs` | `mcp_rules`、`mcpjson_choices` 兩 mod 並存 | 兩邊各新增一個模組 |
| `oh-my-moda-model/src/anthropic.rs` | `tool_name_limit` 與 D-049 `generate` 文件註解並存 | 同一位置各自新增 |
| `scripts/module-baseline.json` | loop_.rs 取 main 的 1269；loop_.rs 把 `use std::pin::Pin;`／`use std::future::Future;` 合為一行 | 基準只能下修；合併後因 `mod mcp_sync;` 多 1 行 |
| `oh-my-moda-cli/tests/d052_mcp_session_load.rs`（main 新進 D-052） | 改呼叫 `mcp__<server>__echo`；未載入 server 以 `Tool mcp__<server>__echo not found` 判定；刪除 `strict-mcp-config: MCP server 'proj'` 斷言 | 通用 `mcp` 工具已依 FR-287-08 移除，未載入的 server 不提供工具；strict 時的拒絕改由「工具不存在＋未 spawn」驗證 |

D-052 的 scope 合併設定（`setup.rs::resolve_mcp_config`）經 `mcp_tool::install` 傳入 hub，行為面無需改動。

```
$ git log --oneline main..HEAD
9ca05065b SA-305: merge main 解衝突（D-052 測試改用 mcp__<server>__echo）
1a4496aa0 SA-305: MCP tools/list 接線，以 mcp__<server>__<tool> 個別工具提供（REQ-287）
```

本輪驗證：
- `cargo check --workspace --tests`：EXIT 0
- `cargo test -p oh-my-moda-cli --test d052_mcp_session_load`：5 passed; 0 failed
- `cargo test --workspace --no-fail-fast`：118 個 test result 中 117 個 ok；唯一失敗 `commands::plugin::install::tests::run_install_commands_aggregates_any_failure`（`assertion failed: !printed`，只執行 `exit 0`／`exit 1`，`run_install_command` 本分支未改，與前一輪同類平行負載偶發），單獨重跑 3 次 9/9 ok。CI 為最終判定。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 421

---
（以下為原 PR 說明）

## 摘要
每個 MCP server 完成 initialize 後平行呼叫 `tools/list`，把每個工具以 `mcp__<server>__<tool>` 個別工具提供給模型；呼叫走 D-036 stdio transport；失敗的 server 不註冊工具並在 stderr 說明；權限規則以全名、依 Claude Code 語意比對。需求：`oh-my-moda/docs/requirements/sa/REQ-287-mcp-tools-list-wiring.md`。

## FR／AC 對照（路徑相對 `oh-my-moda/crates/`）
| 項目 | 實作（檔:行） | 測試 |
|---|---|---|
| FR-287-01 tools/list＋nextCursor 分頁＋MCP_TIMEOUT | oh-my-moda-mcp/src/client.rs:88 `list_all_tools`；平行連線 agent/src/tool/mcp_tool/discover.rs:17 | sa305_mcp_tools_list `ac_287_04_*`、`nfr_287_02_servers_start_in_parallel` |
| FR-287-02 命名正規化（含 plugin 形式） | agent/src/tool/mcp_tool/naming.rs:7,14,19 | `ac_287_03_*` |
| FR-287-03 description／inputSchema 原樣 | agent/src/tool/mcp_tool/adapter.rs:31 | `ac_287_01_*`、`ac_287_04_*`（description 缺漏時為空字串） |
| FR-287-04 呼叫用原始名稱、走 stdio | adapter.rs:75 | `ac_287_02_*`、`ac_287_03_*`、d036_mcp_shutdown |
| FR-287-05／06 失敗不註冊、stderr 一行、debug 細節 | hub.rs:62,72；report.rs:19 | `ac_287_05_*`、`ac_287_06_*`、`ac_287_07_*` |
| FR-287-07 名稱衝突兩者都不註冊 | discover.rs:44 | `ac_287_11_*` |
| FR-287-08 通用 mcp 工具移除 | tool/mcp.rs（改為資源工具）；loop_.rs:341 hub 項目不送給模型 | `ac_287_01_*` 斷言不含 `mcp` |
| FR-287-09 權限全名比對（CC 語意） | oh-my-moda-config/src/mcp_rules.rs:86,102；loop_.rs:419；mcp_tool/mod.rs:68 | mcp_rules/tests.rs（8 項）、loop_/mcp_permission.rs（5 項）、sa305_mcp_permissions `ac_287_08/09/10` |
| FR-287-10 預設需核准 | 沿用 permission_gate（classify Other） | `ac_287_09_*`（無 allow 規則 → 拒絕） |
| FR-287-11 list_changed 重取、失敗保留先前清單 | oh-my-moda-mcp/src/reader.rs:48；hub.rs:87 | `ac_287_12_*` |
| NFR-287-01 單一註冊點 | mcp_tool/mod.rs:37 `install`（tools.rs:152、interactive.rs:131 與各子命令都改呼叫它） | — |
| NFR-287-02 平行啟動 | oh-my-moda-mcp/src/pool.rs:69（每個 server 一個 slot）；discover.rs:17 join_all | `nfr_287_02_*`（3×2 s → < 4.5 s） |
| NFR-287-03 名稱長度上限 | discover.rs:50 | `nfr_287_03_*`、sa305_name_limit_test |
| NFR-287-04 | `cargo test --workspace` | 見下 |

AC-287-01 在舊碼（main 78499b4bb）上 FAIL：tools 只有 `"mcp"`，沒有 `mcp__t__echo`。

## Lead 裁決落點
1. 通用 `mcp` 移除：`agent/src/tool/mcp.rs` 改為 `ListMcpResourcesTool`／`ReadMcpResourceTool`，只在至少一個 server 連線時註冊（discover.rs:64）；`KNOWN_TOOLS` 加入兩個名稱（permission_rules.rs）；`/mcp`、`ommd mcp` 未改。
2. 名稱上限：`oh-my-moda-model/src/traits.rs:89,91` 常數＋`Model::tool_name_limit`（traits.rs:83 預設 64；anthropic.rs:390 為 128）；超過時不註冊並寫 stderr 一行（含 server、原始名、長度、上限）。兩種端點各有測試（sa305_name_limit_test）。
3. 單一註冊點 `tool::mcp_tool::install`。工具探索需要 async I/O，在 loop 送請求前執行（loop_/mcp_sync.rs）；adapter 放在 `tool/mcp_tool/` 目錄，一個功能一個檔。`tool/builtin.rs` 在 repo 中不存在，以此作為 MCP 擴充點。
4. AC-287-10 只以 `--disallowedTools` 驗證；SA-272 參數級語意不變（共用 `pattern_matches`）。
5. AC-287-13（真實模型 10 次）**留給 qa**；本 PR 沒有跑真實模型。

## 驗證
- `cargo check --workspace --tests`：EXIT 0
- `cargo test --workspace --no-fail-fast`：112 個 test result 中 111 個 ok；唯一失敗 `plugin::install::tests::install_command_exit_zero_no_stderr_both_false` 屬平行負載偶發（只執行 `exit 0` 指令，與本改動無關；前一輪全綠），單獨重跑 3 次 9/9 通過。
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 404；基準下修（loop_.rs 1278→1270；register_effective_tools 已符合上限）。

## 注意
- `tests/acceptance/D-036.sh`、`SA-272.sh` 仍以通用 `mcp` 工具撰寫（prompt 與 stub），需由 qa 更新後再執行 AC-287-13。
- FR-287-06 的除錯細節以 `--debug`／`--debug=mcp`（SA-016 合入後）或 `OMMD_DEBUG=1` 輸出；JSON-RPC 錯誤碼也已包含在一般的 stderr 行內。（2026-12-20 swe-20261990 更新）
- 互動模式的 MCP 連線時機在第一次送出 prompt 時，不在啟動時。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
