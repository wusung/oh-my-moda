**Task ID:** SA-011
**PR:** #129 https://github.com/wusung/oh-my-moda/pull/129
**分支：** SA-011-swe-20261336
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-swe-20261336
**Head：** 4dbb5a047d1effa2c22c32b5762047fc17c27de2
**標題：** Redo 支援 --settings JSON 字串與設定層級旗標（修正 lint 行數超標）
**開立：** task_pr.py 2026-12-14 20:12:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-011

**分支：** SA-011-swe-20261336

**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-swe-20261336

**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-011-swe-20261337.md

**本次修正與原因：**
CI lint（run 49274179702，job=lint）擋下合併：67071282 將 `resolve_settings_file` 放入 main.rs，使 main.rs 273 行、main 函數 148 行，超過 module_lint 基準（main.rs 257、main 145）。本次將 `--settings` 的 file-or-json 解析邏輯移至 `crates/oh-my-moda-cli/src/args.rs`（與 `apply_max_turns` 同一模組），main.rs 僅保留分派呼叫；行為不變（JSON 物件字串寫入臨時檔，以 `OMMD_SETTINGS_FILE` 作 custom、最高優先級 settings source 載入），main.rs 現 251 行、main 函數 141 行，符合基準。agent.rs 與 main 無差異，本次未碰該檔（舊批次分支的合併衝突已隨 `git merge main` 併入解決；不 rebase）。

**git log --oneline main..HEAD：**
```
4dbb5a04 Merge branch 'main' into SA-011-swe-20261336
98aafa81 SA-011: 將 --settings JSON 字串解析從 main.rs 移到 args.rs，修正 lint 行數超標
67071282 SA-011: Redo 支援 --settings JSON 字串與設定層級旗標
```

**驗收條件（對應退回原因）：**
- `--settings ./custom-settings.json`：被接受（非 exit 2）。
- `--setting-sources user,project`：被接受（非 exit 2）。
- `--settings '{"theme":"dark"}'`：JSON 字串可解析並載入（先前為檔案路徑略過）。
- `--settings ./settings.json --setting-sources user`：合併被接受（非 exit 2）。
- `--strict-mcp-config --settings ./settings.json`：合併被接受（非 exit 2）。

本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（exit 0）。`module_lint.py --base $(git merge-base origin/main HEAD)` 通過（MODULE-LINT OK）。CI 仍為最終判定。

不合併、不直接執行 gh，交由推進器開 review tab 與 pr-merge.sh 合併。

**已合入：** PR #129 c867c1eb09a139054b9546eb7523b8d1b977dc53（pr_merge.py）
