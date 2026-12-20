**Task ID:** SA-202
**PR:** #491 https://github.com/wusung/oh-my-moda/pull/491
**分支：** SA-202-swe-20261956
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-20261956
**Head：** 1f68b324196f3f7eecb9ccd7a4ad4ba62c3a925e
**標題：** Redo -p 接上 --append-system-prompt、tools 清單單行排序、修正驗收腳本
**開立：** task_pr.py 2026-12-20 13:03:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-202（PR 檢查沒過：與 main 衝突，修正）
**Branch:** SA-202-swe-20261956
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-20261956
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-swe-20261973.md
**退回檔:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-verify-fail.md

```
1f68b3241 Merge branch 'main' into SA-202-swe-20261956
7aa6a4175 Merge branch 'main' into SA-202-swe-20261956
ed1e2e3e1 SA-202: 合併 main 解 module-baseline 衝突（loop_.rs 取合併後實際 1266）
0a2338f56 SA-202: Redo -p 接上 --append-system-prompt、tools 清單每回合單行排序、修正驗收腳本
```

## 本次修正（swe-20261973）

| 退回原文 | 根因 | 修正 |
|---|---|---|
| 「PR #491 與 main 衝突，GitHub 無法合併」 | `scripts/module-baseline.json` 的 `loop_.rs` 基準：本分支下修為 1266、main 為 1269，同一行雙方改動 | `git merge main`（不 rebase）；取合併後實際行數 1266（`wc -l`），`module_lint.py` → `MODULE-LINT OK 414`。其餘檔自動合併。之後 main 前進兩次，再 merge main 兩次（無衝突） |

功能改動與上一輪相同（未新增行為變更）；對 main 的 diff 只剩 SA-202 自身 10 個檔。

## 驗證（合併後 head）
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：116 個 test result，passed=1587 failed=0，exit 0
  - 第一次全量（第一次合併後）`d018_pretyped_input_not_double_echoed` 並行下 20s 逾時（主機 load 10～26）；`--test-threads=1` 4/4 通過；該測試檔本分支未改動；第二次全量通過
- module_lint：OK

## 上一輪內容（沿用）
- `-p` 接上 `--append-system-prompt`（`commands/default.rs`）
- `OMMD_DEBUG` tools 清單改為實際送出的工具定義、依名稱排序、一回合一行（`loop_/debug_tools.rs`），刪 agent.rs 重複輸出
- 驗收腳本 `tests/acceptance/SA-202.sh` 修正（env 前置、擷取端點檢查 system／tools、AGENTS.md 階層）
- 新增測試：`tests/sa202.rs`、`tests/sa202_interactive_tools.rs`、`loop_/debug_tools/tests.rs`

## 未做項目
- AC-202-02 檔案修改：依賴 D-057（`-p` 套用 `--permission-mode`，他單），範圍規則不實作。
- 觀察（未改）：stream-json `init.tools` 為設定層清單，與實際送出不一致；屬 REQ-012，建議 lead 另評估。

## 驗收條件
REQ-202 AC-202-01～08（docs/requirements/sa/REQ-202-agent-loop-parity.md）；重驗：`bash oh-my-moda/tests/acceptance/SA-202.sh <沙盒> ommd-moda ommd`，設 `OMMD_REPO` 以跑 1c／7。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #491 f96173efe2afa84a3a362bfa4328a1b231039712（pr_merge.py）
