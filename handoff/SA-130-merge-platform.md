**Task ID:** SA-130
**PR:** #541 https://github.com/wusung/oh-my-moda/pull/541
**分支：** SA-130-swe-20262082
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-130-swe-20262082
**Head：** 2a3a79198d2a30a632e234f8030e549799c9d12b
**標題：** Redo plugin install --json stdout 純 JSON（修正純名稱分支與 --force 人類可讀訊息污染）
**開立：** task_pr.py 2026-12-21 03:33:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-130
**分支：** SA-130-swe-20262082
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-130-swe-20262082
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-130-swe-20262082.md

## 本次修正與原因
CI lint（module_lint）FAIL：`crates/oh-my-moda-cli/src/commands/plugin/install.rs` 的 `run` 函式 102 行超過單一函式 100 行上限（FN_MAX＝100），且不在 scripts/module-baseline.json 內，屬新違規，阻擋 PR #541 合入（SA-130-verify-fail.md：CI FAIL 50665973765 job=lint）。
修正：將 `run` 的註冊條目建構拆為 `build_plugin_entry`、JSON 報告輸出拆為 `emit_install_report`；`run` 降至 100 行以下，行為不變（`--json` 時 stdout 僅含單一 JSON 物件，含 `commandPrinted`／`commandFailed` 兩布林欄位）。新增筆記節 `## 2026-12-21 swe-20262086`。

`git log --oneline main..HEAD`：
2a3a79198 SA-130: plugin install --json：拆 install.rs run 為輔助函式，消除 module_lint 單一函式 100 行新違規
4a1895418 SA-130: Redo plugin install --json stdout 純 JSON（修正純名稱分支與 --force 人類可讀訊息污染）

## 驗收條件
AC-121-06：`name@marketplace --json` 與 `--force --json` 的 stdout 僅含單一 JSON 物件，兩欄型別為 boolean，jq 解析不失敗（sa130_plugin_install_json.rs，2 passed；`cargo test -p oh-my-moda-cli --test sa130_plugin_install_json`）。
本機驗收：`cargo check --workspace --tests` 通過；`scripts/py/module_lint.py` → `MODULE-LINT OK 479`；`cargo test --workspace --no-fail-fast` 僅 auth、auth_status 與 loop 既存環境失敗（7 個，與前輪一致，未動這兩個模組；CI 為最終判定）。
AC-121-01～05：先前已通過，本 Redo 範圍不重做（backlog triage 2026-12-20）。

**已合入：** PR #541 152a5f2407f4b37d0ef75e73e93196330ebf4589（pr_merge.py）
