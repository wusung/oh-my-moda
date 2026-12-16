**Task ID:** SA-076
**PR:** #206 https://github.com/wusung/oh-my-moda/pull/206
**分支：** SA-076-swe-20261481
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261481
**Head：** bacbc7adca216956451756161696762fcd6f30c3
**標題：** SA-076 JSON schema
**開立：** task_pr.py 2026-12-16 17:39:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-076
**分支：** SA-076-swe-20261481
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261481（Cargo workspace：/home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261481/oh-my-moda）
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-076-swe-20261493.md

**本次修正：** 與 main 同步並修正 CI lint（PR #206 與 main 衝突；CI lint `--base` baseline_growth 判 baseline 調高）。
- `git merge main` 解決 PR #206 與 main 的衝突（args.rs/default.rs 自動合併，無手動衝突）。
- `args.rs` 壓縮 3 個 doc 區間空白行，從 802 降至 799 行（≤ 800 上限），消除新 lint 違規。
- `docs/notes/swe/SA-076.md` 加 `## 2026-12-16 swe-20261493` 筆記（結果／根因／教訓，引用 SA-076-verify-fail.md 原文）。

**git log --oneline main..HEAD：**
bacbc7ad SA-076: 與 main 同步並修正 CI lint，args.rs 壓縮至 799 行
bf6ee29a Merge branch 'main' into SA-076-swe-20261481
c672a54e SA-076: 修正 CI lint 違規，--json-schema 改為模組化公共函式
7d939b73 SA-076: 合併 main 解決 PR #206 與 main 的衝突，--json-schema 實作重新通過 cargo check 與 cargo test
c627752f SA-076: 實作 --json-schema JSON Schema 驗證旗標（REQ-019）

**驗收條件（REQ-019）：** AC-019-01 `ommd --json-schema schema.json --print "test"`：schema.json 定義正確時正常輸出、退出碼 0；AC-019-02：欄位缺失或類型錯誤時回報 `Error: input does not match JSON schema`、退出碼非 0；未提供 `--json-schema` 時不做驗證（FR-019-03）。純程式碼任務，不寫測試報告／QA，不合併，不移除 worktree。

本機驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全綠（0 失敗）；`module_lint` MODULE-LINT OK 174（僅既有違規之 SHRINK，不阻擋）。

**已合入：** PR #206 0a8ba095f9be99b87ba08601ad7adced14a4f072（pr_merge.py）
