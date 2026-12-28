**Task ID:** D-118
**PR:** #945 https://github.com/wusung/oh-my-moda/pull/945
**分支：** D-118-swe-20262558
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-118-swe-20262558
**Head：** c7fc67e7e33725fd345a954daecf18edf1ba38cf
**標題：** [D-118] --bg/-p 衝突：使用說明與行為變更（--bg 不再與 -p 併用）
**開立：** task_pr.py 2026-12-29 06:06:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-118 `--bg`／`--background` 與 `-p`／`--print` 衝突（與 Claude Code 對齊）

Task ID：D-118（分支 D-118-swe-20262558）
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-118-swe-20262558
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-118-swe-20262558.md
Base：main；本分支 main..HEAD 如下：

`git log --oneline main..HEAD`（前 20 筆）：
c7fc67e7e D-118: 還原 docs/usage.md 第 1883 行（v0.9.0～v0.10.0 舊版做法保留 -p）
579dc116b D-118: 文件範例 --background 不再帶 -p
15007cd4f Merge branch 'main' into D-118-swe-20262558
1d29dd727 D-118: 旗標與命令加反引號
d51d1c2a4 D-118: 使用說明改為 --bg 不加 -p
663f2038e D-118: docs for --bg/-p conflict and release notes
a7cc5d187 D-118: sa093_ PATH uses env.at("bin") not bg.repos.path("bin")
122710739 D-118: fix sa093_ test after --bg/-p conflict change
9e19b09f6 D-118: fix d248_ trust failures (lead 2026-12-29)
46180b168 Merge branch 'main' into D-118-swe-20262558
271bde7dc D-118: fix background_mode.rs per lead review of d0152182e
d0152182e fix: background_mode.rs test failures per lead review of d0f16834f
d0f16834f D-118: add conflict×trust, -p prompt, attach idle tests
7279ede92 D-118: fix respawn test record_before ordering, dedupe recorded_args parse, remove unused import
7e0ad853b D-118: B/C/D fixes - slow stub test, worktree conflict test, resolve_print removal, acceptance script ID extraction
2e21f4456 D-118: A - fix 15 test locations combining --background with -p, use --trust-workspace instead
4ef300505 D-118: add slow stub test + worktree conflict test to background_mode.rs
73f27dbbf D-118: acceptance script ID format fixes (SA-062, D-127, SA-220, SA-051, SA-082)
4de7d5adf D-118: idle_or_exit in default.rs, daemon.rs trim idle, D-248.sh worktree name + ID format
072c7a926 D-118: fix respawn error text, recorded_args check, idle condition, default.rs fn size, remove unused conflict fn

改了哪些檔與原因（本分支 vs main，82 檔）：
程式（`crates/oh-my-moda-cli/src/`）：
- commands/background/daemon.rs、commands/background/mod.rs、commands/background/respawn.rs、commands/background/trust.rs：`--bg` 與 `-p`／`--print` 併用的檢查提前（在建立 worktree／信任判定前，結束碼 1）、`respawn` 相關行為、不信任無終端機報錯。
- commands/default.rs、main.rs：背景啟動輸出改為 CC 格式並印在 stdout；背景行程不佔用呼叫端 stdout（模型延遲 6 秒時 `$(ommd --bg …)` 6.5 秒返回）。
- session_plugins.rs + tests：相關調整。
測試（`crates/oh-my-moda-cli/tests/it/`）：background_mode.rs、d113_endpoint_trust/run_trust.rs、d114_background.rs、d114_respawn.rs、d145_env_background.rs、d187_background.rs、d245_background.rs、d245_invalid_proxy.rs、d248_background_worktree.rs、d248_support/mod.rs、d250_worktree_file_paths.rs、d268_inline_settings.rs、d268_settings_path.rs、sa093_sandbox_fs.rs、sa104_background_flow.rs；main.rs（測試模組登記調整）。
驗收腳本（`tests/acceptance/`）：D-071、D-114、D-127、D-248、D-268、D-280、SA-051、SA-062、SA-082、SA-104、SA-118、SA-220。
文件（`docs/`）：usage.md（`--bg` 不能與 `-p`／`--print` 併用、提示詞改為位置參數、v0.12.0 行為變更說明）、notes/swe/D-118.md。

驗收條件：FR-036-01～09、FR-062-06；AC-036-01～10、AC-062-01；AC-104-01～06 不退步。`--bg` 與 `-p`／`--print` 併用以結束碼 1 報錯、不建立工作階段／worktree／紀錄；`--bg "<prompt>"` 能完整建立、執行並 attach。`--bg` 加子命令維持接受（不改）。

本機驗收（commit 1d29dd727，併 main 15007cd4f 前；c7fc67e7e 僅跑 check + module_lint，未跑這 11 組）：
- background：78 passed；d114_：63 passed；d145_：68 passed；d187_：26 passed；d245_：17 passed；d248_：20 passed；d250_：14 passed；d268_：16 passed；d113_：33 passed；sa104_：4 passed；sa093_：24 passed（共 11 組，0 failed）
- quick_test.py check oh-my-moda-cli：QUICK PASS local c7fc67e7e
- module_lint.py：MODULE-LINT OK 1162

GitHub 測試：沒有在 GitHub 跑 11 組，由 PR #945 的完整 CI 判定（gh 權杖在此環境無法觸發 workflow，非跳過依據）。

**Done：** PR #945 說明已更正；程式不用改；等 PR CI 與 review tab 判定。

**已合入：** PR #945 ca9d7c7bf04e6a32972c048a9ea437218c15526f（pr_merge.py）
