**Task ID:** SA-294
**PR:** #432 https://github.com/wusung/oh-my-moda/pull/432
**分支：** SA-294-swe-20261894
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-294-swe-20261894
**Head：** d94551ebf68dcfc793ebcd52eacf672a7a27b944
**標題：** SA-294: /code-review 基礎指令與 /review 別名（REQ-276）
**開立：** task_pr.py 2026-12-20 04:53:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-294（REQ-276，P1／L）
**分支：** SA-294-swe-20261894
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-294-swe-20261894
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-294-swe-20261894.md（裁決：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-294-lead.md）

## git log
d94551ebf SA-294: /code-review 基礎指令與 /review 別名（REQ-276）

## 改動檔與原因
| 檔案 | 原因 |
|---|---|
| `crates/oh-my-moda-agent/src/code_review.rs` | 沿用 Finding；新增 `Tag`（Pre-existing／Nit／Security／REVIEW.md）與 `ReviewFinding`（Finding＋標籤＋建議修法）、子模組宣告 |
| `code_review/level.rs`＋`level/tests.rs` | lead OQ-1 對應表 `fn plan(level) -> ReviewPlan { reviewers, verify, max_findings, show_minor }`，逐 level 單元測試 |
| `code_review/args.rs` | `[<level>] [<target>] [flags]` 解析；未知旗標點名並列有效旗標（FR-276-10）；`ultra` |
| `code_review/session.rs` | level 與 `--max-findings` 會話沿用（FR-276-02／07）；行程層級狀態（斜線命令跑在暫存 agent 上） |
| `code_review/target.rs` | 無 target＝merge-base..HEAD 已提交變更；PR／MR（`gh pr diff`／`glab mr diff`，失敗即停）；分支（不 checkout）；範圍＋`plus uncommitted changes`（含未追蹤檔）；路徑；merge-base 失敗提示 `git fetch --unshallow`（NFR-276-01） |
| `code_review/engine.rs` | 審查 subagent 各自在 tokio task 以獨立 prompt 呼叫模型（不寫主對話，FR-276-11）；xhigh／max 3 並行；high 以上驗證一輪；JSON 解析、去重 |
| `code_review/format.rs` | 編號清單（檔案:行號、標籤、Suggested fix）、`Code review found no issues.`、Nit／Pre-existing 篩選、上限 |
| `code_review/comment.rs` | `--comment`：`gh api .../pulls/<n>/comments` inline、GitLab `glab mr note`；無 PR 明確報錯；`.git/ommd-code-review-posted` 記錄避免重試重複發布（NFR-276-03） |
| `code_review/fix.rs` | `--fix`：subagent 產生 unified diff，`git apply` 套用 |
| `code_review/command.rs` | 指令入口；`ultra` 回「雲端審查未支援（REQ-060）」並以 Err 結束 |
| `slash_commands.rs` | 分派清單依字母序各一行 `/code-review`、`/review`；`/help` 一行 |
| `agent.rs` | 斜線命令回 Err 時也把 skill_manager 放回（原本 `?` 早退會遺失已載入 skill）；行數不變 |
| `tests/code_review_command_test.rs`、`tests/code_review_gh_test.rs`、`tests/code_review_common/mod.rs` | 整合測試；假模型依 diff 新增行回報 finding；`gh` 以 PATH 假執行檔注入 |

## AC 對應測試
| AC | 測試 |
|---|---|
| AC-276-01 | `ac01_code_review_and_review_alias_dispatch` |
| AC-276-02 | `ac02_default_target_reviews_all_commits_not_uncommitted` |
| AC-276-03 | `ac03_range_plus_uncommitted_reports_all` |
| AC-276-04 | `ac04_unreadable_pr_stops_without_fallback`（假 gh 回非零，模型呼叫 0 次） |
| AC-276-05 | `ac05_path_target_limits_findings` |
| AC-276-06 | `ac06_no_issues_and_numbered_list` |
| AC-276-07 | `ac07_medium_hides_nit_until_flag` |
| AC-276-08 | `ac08_comment_posts_inline_once_per_finding`（檔案、行號 2／4、commit_id；重跑 0 次新發布） |
| AC-276-09 | `ac09_unknown_flag_names_flag_and_lists_valid` |
| AC-276-10 | `ac10_level_sticks_within_session` |
| AC-276-11 | `ac11_ultra_does_not_review_locally` |
| AC-276-12 | `ac12_max_shows_all_tags`（另斷言 max＝3 subagent＋1 驗證＝4 次呼叫） |
| OQ-1 | `code_review::level::tests::*`（6 項） |
| 其他 | `branch_target_reviews_named_branch`、`max_findings_persists_until_default`、`merge_base_failure_is_explicit`、`fix_applies_patch_to_worktree`、`comment_without_pr_errors` |

## 本機驗證
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：1324 passed／1 failed。失敗項 `tool::todo::tests::mark_complete_sets_completed` 為既有測試以 `env::set_var` 平行競態（每輪失敗項不同；`--test-threads=1` 6/6 通過），與本單無關。首輪另有 `install_command_timed_out_sets_command_failed`、`d018_*` 時序失敗，單獨重跑皆通過。
- 本單測試：code_review_command_test 14/14、code_review_gh_test 3/3、lib code_review 12/12。
- `scripts/py/module_lint.py`：MODULE-LINT OK 344

## 已知限制
- FR-276-11：審查在 tokio task 背景執行、中間輸出不進主對話；互動迴圈仍等待結果後才顯示（真正非阻塞需改 `interactive.rs`，該檔 799 行已達上限，未動）。
- FR-276-13：本指令只在斜線命令分派，不註冊為 tool，模型無法自行啟動。
- `--stack`（SA-271）、REVIEW.md（SA-119）不在本單。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #432 bd83ddd64fee4426980e68846defe499e588fb62（pr_merge.py）
