**Task ID:** SA-060
**PR:** #448 https://github.com/wusung/oh-my-moda/pull/448
**分支：** SA-060-swe-20261909
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-20261909
**Head：** 480afe91e00dc66900a9176458637b6404dbf1e4
**標題：** Redo 實作 ommd ultrareview 本機多代理審查並接上 /code-review ultra
**開立：** task_pr.py 2026-12-20 06:40:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-060（Redo：驗收失敗退回）
**Branch:** SA-060-swe-20261909
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-20261909
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-20261909.md
**REQ：** docs/requirements/sa/REQ-060-ultrareview.md（main 最新版 0d4984339，AC-060-01～13）；lead OQ-3 裁決 handoff/SA-060-lead.md

## Commits（main..HEAD）
```
480afe91e SA-060: Redo 實作 ommd ultrareview（本機 4 審查＋1 驗證代理）並將 /code-review ultra 接上本機審查
```

## 退回原因 → 修正
| 退回項（docs/acceptance/SA-060.md，c5ad76799 重驗） | 修正 |
|---|---|
| AC-060-01 ❌ `ommd help ultrareview` → `unrecognized subcommand`；`ommd ultrareview` 進入互動模式 | 新增 `Commands::Ultrareview`（`cli/src/commands/ultrareview.rs`，dispatch 一行），`ommd --help` 列出 |
| AC-060-02／03 ❌ `ommd ultrareview --help` 印出頂層用法 | 專屬 clap Args：`Usage: ommd ultrareview [target] [options]`，選項 `--json`／`--post`／`--no-post`／`--timeout <minutes>`（預設 45）／`--trust-workspace` |
| AC-060-04 ❌ 無審查結果 | `oh_my_moda_agent::code_review::ultra`：沿用 REQ-276 引擎，`level::ultra_plan()`＝4 並行審查代理（correctness／security／conventions：AGENTS.md・CLAUDE.md・REVIEW.md／tests-regression）＋1 驗證代理，max_findings=all、show_minor=true |

## 實作重點
- target（FR-060-04）：純數字（可加 `#`）→ `gh pr diff`／`glab mr diff`，失敗即停、不審 checked-out 分支；其他 → 基礎分支 `<base>...HEAD`，分支不存在報錯；未給 → 預設分支（同 REQ-276）。
- FR-060-08：`tokio::time::timeout` 包住 4＋1 代理（`join_all` 同一 future，逾時丟棄即中止全部請求），逾時非零、不印 findings。
- FR-060-12：成功審查代理 ≥2 繼續並在文字輸出與 `--json.failed_agents` 註明；<2 非零、不印結果、不跑驗證。
- FR-060-09：未加 `--trust-workspace` 且資料夾未列在 `~/.config/ommd/trusted-folders` 時，非 TTY 直接報錯；TTY 詢問並記住。
- FR-060-07：`--post` 僅 PR target，`gh pr comment <n> --body …`／`glab mr note` 一則一般留言；非 PR target 先報錯。
- engine：拆出 `run_reviewers`（逐代理結果）與公開 `verify_findings`；`run_review`（/code-review）行為不變，任一代理失敗仍回錯。
- `/code-review ultra [target]`（REQ-276 FR-276-12／AC-276-11，OQ-2）：改呼叫本機 ultrareview；移除 `command.rs` 的「雲端審查未支援」常數與 `args.rs` 註解；與 `--comment`／`--fix`／`--include-*`／`--max-findings` 併用明確報錯。

## 驗收條件對應測試
| AC | 測試 |
|---|---|
| 01、02、11 | `cli/tests/sa060_ultrareview.rs::ac01_02_11_cli_surface`（實跑 ommd 執行檔） |
| 03 | `cli/tests/sa060_ultrareview.rs::ac03_end_to_end_four_plus_one`（本機假端點收 4 審查＋其後 1 驗證）；`agent/tests/ultrareview_test.rs::ac03_*` |
| 04 | `ultrareview_test.rs::ac04_pr_target_uses_gh_and_stops_on_failure`（假 gh） |
| 05 | `ultrareview_test.rs::ac05_base_branch_target`；CLI `errors_are_explicit_and_nonzero` |
| 06 | `ultrareview_test.rs::ac06_no_changes` |
| 07 | `ultrareview_test.rs::ac07_json_payload`；CLI `ac07_json_stdout_only` |
| 08 | `ultrareview_test.rs::ac08_post_single_comment`；CLI 非 PR `--post` 報錯 |
| 09 | `ultrareview_test.rs::ac09_timeout_stops_review`（以 200ms 逾時代替 1 分鐘） |
| 10 | CLI `errors_are_explicit_and_nonzero`（未信任＋stdin /dev/null） |
| 12 | `ultrareview_test.rs::ac12_partial_failure`（2 失敗→完成並註明；3 失敗→錯誤） |
| 13 | `ultrareview_test.rs::ac13_all_minor_findings_shown`（32 筆含 Nit／Pre-existing 全顯示） |
| AC-276-11 | `code_review_command_test.rs::ac11_ultra_runs_local_ultrareview`（mock 收 5 個請求） |

## 本機驗證
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：rc=0，合計 passed 1382、failed 0
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 352
- 本機 `cargo build` 被 CARGO-GATE 擋，黑箱驗證改由 CLI 整合測試（`CARGO_BIN_EXE_ommd`）在 cargo test 內實跑。

## 未做
- 串接雲端審查服務／遠端託管：PM 裁決不做（moda 平台例外）。
- AC-060-09 的「約 1 分鐘」真實時長未在測試中等待（以短逾時驗證同一路徑），留待 qa 黑箱實測。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #448 62b367211db6cb5ef11c5e8b07af7db59610032c（pr_merge.py）
