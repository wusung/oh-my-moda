**Task ID:** MAIN-CI-fail-76e62cc69c36
**PR:** #649 https://github.com/wusung/oh-my-moda/pull/649
**分支：** MAIN-CI-fail-76e62cc69c36-swe-20262257
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257
**Head：** 031d87e6e5faab5faaf42fffca3e27504677fbe0
**標題：** MAIN-CI-fail-76e62cc69c36: 修復 main 的 lint 與測試編譯失敗
**開立：** task_pr.py 2026-12-23 03:23:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 純搬移，把權限規則判定移到 loop_/rule_decision.rs

**Task ID:** MAIN-CI-fail-76e62cc69c36
**分支：** MAIN-CI-fail-76e62cc69c36-swe-20262257
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257

## 修正內容
main 同時有兩個 CI 失敗，分兩張 PR 會互相卡住，lead 於 2026-12-23 核准併在同一張 PR（「純搬移不夾帶其他改動」的例外），分開 commit。

1. **lint（純搬移，不改行為）**：#605 讓 `loop_.rs` 增加 4 行，#603 已下修基準，合併後超標（1170 > 1166）。把 `permission_gate` 內的規則判定搬到 `loop_/rule_decision.rs`，條件、參數順序與呼叫對象不變。基準只有下修：`loop_.rs` 1166 → 1158、`process_tool_call` 109 → 108。
2. **測試編譯（只改測試一處）**：#609（SA-180）把 `classifier_gate_inner` 的 `model_name` 改為 `&str`，#611（D-125）的測試仍傳 `Some("mock")`，合併後 E0308。`classifier/tests.rs:360` 改傳 `"mock"`。

## 本機驗證
- `module_lint.py --base <merge-base>`：MODULE-LINT OK
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --lib --bins`：1396 通過、0 失敗
- 整合測試（`--test '*'`，在加入第 2 項測試修正前的樹上執行；該修正只影響 agent 的單元測試）：`sa305_mcp_tools` 17 通過、`d137_mcp_project_approval` 5 通過。整輪有 2 個失敗：`d128_classifier_unclear_reply_is_refused_in_interactive_mode`、`sa201_bracketed_paste_10_lines_submitted_once_in_full`，都是等不到輸出；兩個測試檔各重跑 3 次全數通過，推測是機器負載高造成逾時。

## 已知偶發測試（未在此修）
`run_install_commands_aggregates_any_failure` 在較早一輪失敗 1 次，單獨重跑 5 次、整個執行檔重跑 3 次都通過。推測是同執行檔的 mcp 測試切換行程 cwd，目錄刪除後 `sh` 在 stderr 印 `getcwd() failed`；並行撞上未重現。

## 驗收條件
- lint 為 `MODULE-LINT OK`，基準只下修。
- check 通過；`oh-my-moda-agent`、`sa305_mcp_tools`、`d137_mcp_project_approval` 0 失敗。
- diff 只有 `loop_.rs`、`loop_/rule_decision.rs`、`module-baseline.json`、`classifier/tests.rs`（lead 核准）與筆記。
- 合入後 main 的 push run：lint 與 build-test 為 success。

## Commits
```
031d87e6e MAIN-CI-fail-76e62cc69c36: 修正 classifier 測試呼叫，配合 SA-180 的新簽名
e3a912f1c MAIN-CI-fail-76e62cc69c36: 併入 main 後下修 loop_.rs 與 process_tool_call 基準
6e0bfe8b8 Merge branch 'main' into MAIN-CI-fail-76e62cc69c36-swe-20262257
e3d33d879 Merge branch 'main' into MAIN-CI-fail-76e62cc69c36-swe-20262257
94c60e9e3 MAIN-CI-fail-76e62cc69c36: 純搬移，把權限規則判定移到 loop_/rule_decision.rs，下修 loop_.rs 基準
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #649 31c96b9da105e0c5c011b5d0a70cdce88d42a0ab（pr_merge.py）
