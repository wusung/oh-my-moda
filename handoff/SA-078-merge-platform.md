**Task ID:** SA-078
**PR:** #253 https://github.com/wusung/oh-my-moda/pull/253
**分支：** SA-078-swe-20261562
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261562
**Head：** f27180a0a8dfdba1a431330f4d51c566955fe823
**標題：** Redo --startup-download 驗收 FAIL 複查：原始碼已符合 REQ-021，請重新部署後重驗
**開立：** task_pr.py 2026-12-17 08:58:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-078（--startup-download 驗收失敗退回，修正並重推）
分支：SA-078-swe-20261562
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261562（cwd 為 worktree 內 oh-my-moda/）
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-swe-20261567.md

與 main 的提交（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261562 log --oneline main..HEAD`）：
f27180a0 SA-078: 補寫 swe-20261567 筆記（CI 先前於壞掉的 main 上跑，已合併 main 770c9ed4 重觸發 CI；無 crates/ 異動）
3e6c9622 SA-078: 併入最新 main（770c9ed4），使 CI 在當前主線上重跑
166d17e7 SA-078: 併入已修復的 main（dc5f20bd），使 CI 在含主線修復的分支頭上重跑
74ae29b8 SA-078: Redo --startup-download 驗收 FAIL 複查（原始碼已符合 REQ-021，無原始碼異動）

本次修正與原因：
- PR #253 CI FAIL（run 49928103678，job=lint）：SA-078-verify-fail.md 原文「CI FAIL 49928103678 job=lint」，並註「此 head 的 CI 失敗先前與 main 459d1e010778 相同（main 壞了）；main 已修好，但 PR 的 CI 是在壞掉的 main 上跑的：請在分支 git merge origin/main（不 rebase）後重推觸發新 CI」。本分支先後合併 dc5f20bd 與目前 main f5fc7710（merge-base 770c9ed4），使 CI 在當前主線上重跑，不 rebase。
- 無 crates/ 程式碼異動：--startup-download 實作（startup.rs:152 輸出 `Startup files downloaded`，重試最多 3 次，SHA256 不符則 bail 且不寫檔；args.rs:166 旗標，default.rs:62-63 分派，優先於 `--print`）與 main 位元組相同，已符合 REQ-021 AC-021-01。原先驗收 FAIL（AC-021-01 ❌）歸因於 QA 用的部署執行檔 @ 78bf1e5c 與 main 原始碼訊息漂移（deployed 印 `Startup file downloaded to: <path>`，main 印 `Startup files downloaded`），非程式碼缺陷；AC-021-04 ✅ SHA256 相符；AC-021-02/03 ⏭ 沙盒無外網故障注入權限，黑箱不可觸發，原始碼證據成立。
- 補寫 oh-my-moda/docs/notes/swe/SA-078.md swe-20261567 筆記（結果／根因／教訓，見 docs/notes/swe/SA-078.md）。

本機驗證：cargo check --workspace --tests Finished，無錯誤；cargo test --workspace --no-fail-fast 唯一失敗為 `commands::import::tests::build_plan_codex_extracts_model_from_toml`（tempdir 路徑斷言），主線既存、與 SA-078 無關（PR #253 已記），CI 仍為最終判定。

驗收條件（REQ-021 / docs/acceptance/SA-078.md）：
- AC-021-01：原始碼層面已符合（startup.rs:152 輸出 `Startup files downloaded`，腳本以 `grep -q 'Startup files downloaded'` 判定）；待平台以 main 最新版本重新建置、部署後由 QA 重跑 tests/acceptance/SA-078.sh 判定。
- AC-021-04：SHA256 與預期常數相符（原始碼證據）。
- AC-021-02/03：沙盒無外網故障注入權限，黑箱不可觸發；原始碼證據成立（重試最多 3 次；失敗輸出 `Error: failed to download startup files` 並 exit 1）。

**純文件：** 是

**已合入：** PR #253 ca1babf4513c147291091f3b221e211e42855dcf（pr_merge.py）
