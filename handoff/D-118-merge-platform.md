**Task ID:** D-118
**PR:** #945 https://github.com/wusung/oh-my-moda/pull/945
**分支：** D-118-swe-20262558
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-118-swe-20262558
**Head：** c7fc67e7e33725fd345a954daecf18edf1ba38cf
**標題：** [D-118] --bg/-p 衝突：使用說明與行為變更（--bg 不再與 -p 併用）
**開立：** task_pr.py 2026-12-29 06:01:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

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

改了哪些檔與原因（本次分支 vs main，docs/ 純文件）：
- docs/usage.md：`--bg` 與 `-p` 不可併用（D-118，與 Claude Code 相同）：結束碼 1、不啟動背景工作；提示詞改為位置參數 `ommd --bg "整理 CHANGELOG"`；新增 v0.12.0 行為變更說明一行（旗標與命令已加反引號）；`--bg`（沒有 `-p`）與 `--remote-control` 語句調整。第 1883 行（v0.9.0～v0.10.0 舊版做法）保留 `-p`，不改。
- docs/notes/swe/D-118.md：`-p` 仍須以位置參數傳遞 → 提示詞以位置參數傳遞；QUICK PASS 依據改為「11 組；run 編號、測試 commit 與 passed 數詳見本單 Reply，sa093_ 於 a7cc5d187 之後 commit 驗證」。
- docs/notes/swe/SA-348.md、docs/qa/SA-348.md、docs/test-reports/SA-348.md：併入 main 時同步的文件移除（與 main 對齊）。

本機驗收（GitHub workflow 因 gh 權杖失效無法觸發，以下為本機 cargo test 真實輸出，commit c7fc67e7e，sa093_ 在 a7cc5d187 之後）：
- background：78 passed；d114_：63 passed；d145_：68 passed；d187_：26 passed；d245_：17 passed；d248_：20 passed；d250_：14 passed；d268_：16 passed；d113_：33 passed；sa104_：4 passed；sa093_：24 passed（共 11 組，0 failed）
- quick_test.py check oh-my-moda-cli：QUICK PASS local c7fc67e7e
- module_lint.py：MODULE-LINT OK 1162

驗收條件：FR-036-01～09、FR-062-06；AC-036-01～10、AC-062-01；AC-104-01～06 不退步。`--bg` 與 `-p`／`--print` 併用以結束碼 1 報錯、不建立工作階段／worktree／紀錄；`--bg "<prompt>"` 能完整建立、執行並 attach。`--bg` 加子命令維持接受（不改）。

**純文件：** 是
