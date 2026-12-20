**Task ID:** SA-196
**PR:** #440 https://github.com/wusung/oh-my-moda/pull/440
**分支：** SA-196-swe-20261899
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-196-swe-20261899
**Head：** 06d9765ff32ae6863e74751c5947a42db853f084
**標題：** Redo 超限訊息契約、--help、no-progress wrap-up、wrap-up 計入上限、-p 無上限、文件
**開立：** task_pr.py 2026-12-20 05:41:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-196（Redo：驗收失敗退回）
**分支：** SA-196-swe-20261899
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-196-swe-20261899
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-196-swe-20261899.md
**退回依據：** oh-my-moda/docs/acceptance/SA-196.md（PM 判定 2026-12-20 04:40）；REQ：oh-my-moda/docs/requirements/sa/REQ-196-max-turns.md

```
$ git log --oneline main..HEAD
06d9765ff Merge branch 'main' into SA-196-swe-20261899
87c520a90 SA-196: Redo 超限訊息契約、--help、no-progress 先 wrap-up、wrap-up 計入上限、-p 預設無上限、文件
```
（merge main：取得 D-032 worktree 隔離修正；否則 loop 測試會和 worktree_access 測試並行競爭而 flaky，見下方「測試」。）

## 逐條對應 PM Redo 範圍

| # | 退回項目 | 修正 |
|---|---|---|
| 1 | AC-196-02／11：超限訊息缺 `--max-turns`、`OMMD_MAX_ITERATIONS`、優先序 | `loop_/max_turns.rs::max_turns_error`：`Agentic loop exceeded maximum iterations (N).` + `Limit N set by <--max-turns｜OMMD_MAX_ITERATIONS｜print-mode default｜interactive default>. Limit precedence: --max-turns N (print mode only) > OMMD_MAX_ITERATIONS (legacy OMD_MAX_ITERATIONS, deprecated) > default (print mode: unlimited; interactive: 1000).` + Progress + Not completed + Wrap-up。文字 stderr 與 json／stream-json `result` 同一字串 |
| 2 | AC-196-08：`--help` 缺舊名、優先序、模式預設 | `args.rs` `--max-turns` 說明：print-only、優先序、`OMMD_MAX_ITERATIONS`／`OMD_MAX_ITERATIONS`、預設（print unlimited；interactive 1000）、互動 exit 2、最後一回合為收尾 |
| 3 | AC-196-10：no-progress 未 wrap-up | no-progress 改為 `NoProgressAbort` 型別錯誤；`stop_after_tool_error` 先替未執行的 tool_use 補 tool_result（避免 API 拒絕），再注入收斂指令送一次 wrap-up，錯誤訊息附 `Wrap-up:`（subtype 仍為 `error_during_execution`）。`run` 與 `run_streaming` 兩條路徑都套 |
| 4 | 疑點 B：wrap-up 計入 `--max-turns` | 上限 m ≥ 2：第 m 回合固定為 wrap-up 請求 → `--max-turns 3` 共 3 次模型請求（2 工具回合＋1 收尾）。上限 1：唯一回合為一般回合（純文字回答＝成功，對齊 CC），有工具呼叫則執行後以本地摘要（已完成／未完成／建議下一步）收尾，不再送請求 |
| 5 | 疑點 A：`-p` 未設上限時仍受 1000 約束 | `configure_print_mode(max_turns)`（CLI `apply_max_turns` 在 `-p` 時呼叫，不再寫 env）：`-p` 預設 `None`＝無上限；互動維持 1000。no-progress 偵測照常 |
| 6 | AC-196-12：文件 (c)(d)＋usage.md:172 錯誤 | `docs/usage.md` 改寫該節：`--max-turns` print-only（互動 exit 2）、優先序、wrap-up 計數；向後相容 (a)～(d) 逐條列出 |
| 7 | 回歸測試 | 見下 |

其他：wrap-up 回應無文字或請求失敗 → 本地摘要（Lead：無文字→loop 自動生成）；wrap-up 回合發 assistant 事件（stream-json／num_turns 計入）。`loop_.rs` 1368→1287 行、`run` 206→138 行，module-baseline 已下修。

## 測試

新增／更新：
- `crates/oh-my-moda-agent/src/loop_/max_turns/tests.rs`（6 項）：優先序解析（flag > env > 模式預設、無效 env 回預設）；`limit_reached` 邊界；上限 3 恰 3 次請求＋錯誤訊息契約；上限 1 本地收尾＋純文字成功；無上限 13 步完成；wrap-up 無文字 → 本地摘要；no-progress 先 wrap-up（4 次請求、補 tool_result、訊息不含 `maximum iterations`）。
- `loop_/tests.rs`：上限 2 測試改為新語意（1 工具回合＋收尾）；改用測試專用 thread-local `TEST_LIMIT`，不再改 process env（舊作法在新語意下會讓並行 loop 測試讀到小上限）。
- `cli/tests/sa012_output_format.rs`：`sa012_error_max_turns` 加請求數＝10 與 result 契約；新增 `sa196_text_mode_max_turns_contract`（文字模式 3 次請求＋stderr 契約）、`sa196_help_discloses_max_turns_precedence`。
- `cli/tests/sa184_ommd_naming.rs`：`--help` 不得含 `OMD_*` 的斷言排除 `OMD_MAX_ITERATIONS`（PM Redo 範圍 2 明定 `--help` 須列過渡舊名）。
- `tests/acceptance/SA-196.sh`：#4／#4b／#5／#7 工具次數改為 N-1（＋1 次 wrap-up），依 PM 疑點 B 裁決；**請 qa 複核此改動**。

本機結果（merge main 後）：
- `cargo check --workspace --tests`：`Finished dev profile`，exit 0；`module_lint.py`：`MODULE-LINT OK 338`。
- `cargo test --workspace --no-fail-fast`：80 個 test target 中 79 個 ok；唯一失敗：`oh-my-moda-agent --lib` 的 `tool::todo::tests::create_then_list_returns_pending_item`（`test result: FAILED. 325 passed; 1 failed`）。這是 **main 既有缺陷**：todo 模組與 main 相同（`git diff main -- crates/oh-my-moda-agent/src/tool/todo*` 為空），只跑 `cargo test -p oh-my-moda-agent --lib tool::todo` 時 10/10 次失敗（todo 測試互相覆寫 `OMMD_SESSION_ID`、沒有加鎖），不在本任務範圍，請 lead 另開單。`cargo test -p oh-my-moda-agent --lib -- --test-threads=1`：`test result: ok. 326 passed; 0 failed`。
- 前一輪 d018／sa201 PTY 測試因主機 load ~31 逾時（output 為空），單獨重跑 8/8 ok。

## 未做／注意
- FR-196-10（stream-json 輸入佇列）：REQ 非目標，未實作。
- `run_streaming`（remote control 路徑）原本就重複 `register_tool_call`（loop 先註冊一次、`process_tool_call` 再註冊一次），相同呼叫只要 2 次就會觸發 no-progress。屬既有行為，不在退回範圍，本 PR 只把該路徑接上 wrap-up，請 lead 判定是否另開單。
- 語意取捨（依 Lead OQ-2(b)）：上限 m ≥ 2 時第 m 回合一律是收尾回合，所以「剛好需要 m 回合才完成」的任務會以 error_max_turns 結束；上限 1 時第 1 回合為一般回合。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #440 3bbd0781e97c7d944e654dec27266fd355e682cf（pr_merge.py）
