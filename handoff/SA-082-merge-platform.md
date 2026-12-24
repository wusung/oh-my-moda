**Task ID:** SA-082
**PR:** #799 https://github.com/wusung/oh-my-moda/pull/799
**分支：** SA-082-swe-20262401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20262401
**Head：** 8c3e836afe1a1abfdffaf9e030d87e3022c59be9
**標題：** Redo SA-082: --resume 接受 rm 顯示的短 ID
**開立：** task_pr.py 2026-12-25 00:56:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-082
**分支：** SA-082-swe-20262401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-082-swe-20262401
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-082-swe-20262406.md

## 本次修正（退回原因）
- 退回：PR #799 CI FAIL（run 51609632001）job=lint，module_lint `VIOLATION fn app.rs::async_main 453 > 基準 445`。
- 原因：前一輪在 `async_main` 內 inline 8 行短 ID 解析，超出基準。
- 修法：短 ID 解析抽成獨立函式 `resume_candidates()`（`app.rs`），`async_main` 回到 444 行；行為不變（名稱命中優先，無命中才查 `removed/` 短 ID 對照）。
- `scripts/module-baseline.json` 以 `--write-baseline` 下修（async_main 445→444；permission/tests.rs 906→898；run_streaming 190→187），只下修未調高。
- `docs/notes/swe/SA-082.md` 補 2026-12-24 swe-20262406 筆記。

## 驗證
- `python3 -I scripts/py/module_lint.py --base main`：MODULE-LINT OK 1021。
- `cargo check --workspace --tests`：exit 0。
- `cargo test --workspace --no-fail-fast`：所有 `test result` 行合計 passed=4484 failed=0；`commands::background::tests::conversation_resolves_by_short_id_after_rm` ok。
- 總結束碼 101：僅 8 個 crate 的 `--doc` 目標失敗，原因為 `fuzzy_matcher` rlib 由不同 rustc 編譯（`E0514`，環境 target 快取問題），非本次改動；未在 main 上另行比對。

## 範圍
驗收檔 `docs/acceptance/SA-082.md` 逐條判定（沿用前一輪 PR 說明）：
| 條目 | 判定 |
|---|---|
| #4b `--resume <rm 顯示的短ID>` | 本 PR 修正 |
| #1～#3b、#4a | SA-104（v0.9.0, PR #481）已修，不重做 |
| #5a～#5c `respawn --all` | D-127 範圍，不動 `respawn` |

## Commits（main..HEAD）
```
8c3e836af SA-082: --resume 短 ID 解析抽成 resume_candidates，符合 async_main 模組化基準
27e327617 SA-082: Redo --resume 接受 rm 顯示的短 ID
```

## 驗收條件
- AC-062-04：`rm <id>` 後 `--resume <同一短ID>` 可恢復對話（待 qa 於部署後實測）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #799 f77e55ac0f32b6ee508763f6b0af465b74c1a540（pr_merge.py）
