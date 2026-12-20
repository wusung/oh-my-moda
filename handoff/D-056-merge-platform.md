**Task ID:** D-056
**PR:** #468 https://github.com/wusung/oh-my-moda/pull/468
**分支：** D-056-swe-20261928
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-056-swe-20261928
**Head：** 76ff50c1057272dd87024dc5c143ab3f440e5608
**標題：** D-056: 互動模式模型解析與 -p 一致
**開立：** task_pr.py 2026-12-20 09:22:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-056
**分支：** D-056-swe-20261928
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-056-swe-20261928
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-056-swe-20261928.md

## Commits（main..HEAD）
```
76ff50c10 D-056: 互動模式模型改走 settings.model_name()（OMMD_MODEL／model.name），不再寫死 moda
```

## 改動
- `oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`：沒帶 `--model` 時原本寫死 `"moda"`，moda 端點回 400。改為 `args.model.clone().unwrap_or_else(|| settings.model_name())`，與 `-p`（commands/default.rs）共用同一套解析（settings `model` → `OMMD_MODEL` → `moda`；ANTHROPIC_MODEL 只當舊名）。歡迎畫面 `Model:` 用同一個 `model_name`（第 139 行呼叫點不變）。檔案 799 → 793 行。
- `oh-my-moda/crates/oh-my-moda-cli/tests/d056_interactive_model.rs`（新）：HOME 用 tempdir，127.0.0.1 stub 記錄 `/v1/messages` body 的 `model`，以 `--interactive` 加 piped stdin 送一則訊息。
- `scripts/module-baseline.json`：`interactive_loop` 247 → 241 下修（module_lint SHRINK）。

## 驗收條件
- (a) `OMMD_MODEL=probe-env-model`、不帶 `--model` → stub 收到 `probe-env-model`，輸出含 `Model: probe-env-model`
- (b) settings.json `model=probe-settings-model`、未設 OMMD_MODEL → stub 收到 `probe-settings-model`
- (c) 帶 `--model x`（OMMD_MODEL 與 settings 都有設）→ 以 `x` 為準

## 測試
- `cargo test -p oh-my-moda-cli --test d056_interactive_model`：3 passed。換回舊碼時 (a)(b) 失敗（stub 收到 `["moda"]`），(c) 通過。
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：100 個 suite，1449 passed、2 failed（`d018_input_echo` 的 2 個 pty 案例在全量並行下逾時）；單獨重跑兩次都是 4 passed，舊碼單獨跑也是 4 passed，判定為與本修改無關的時序干擾。
- `module_lint.py --repo <worktree>`：MODULE-LINT OK 372
- 註：根磁碟已滿（df 0 可用），本地建置改用 `CARGO_TARGET_DIR=/tmp/...`，並設 `CARGO_PROFILE_{DEV,TEST}_DEBUG=0`；最終以 CI 判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #468 e9ec9c10e4ace41bb75e5810760e66ee54604433（pr_merge.py）
