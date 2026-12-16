**Task ID:** SA-076
**PR:** #206 https://github.com/wusung/oh-my-moda/pull/206
**分支：** SA-076-swe-20261481
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261481
**Head：** 7d939b73dc7698dd7f395eb89f5ffb6df0290d3c
**標題：** SA-076 JSON schema
**開立：** task_pr.py 2026-12-16 16:49:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-076
**分支：** SA-076-swe-20261481
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261481/oh-my-moda
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-076-swe-20261487.md（PR #206 檢查沒過：與 main 衝突，GitHub 無法合併；本輪修正重推，同一張 PR 更新並重新 review）

**本次修正：** 在 worktree 執行 `git merge main`（不 rebase）解決衝突。僅 `oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs` 衝突（main 將 `args.print` 改為 `args.print && !args.run`，新增 `--run` 旗標），已採 main 條件並保留 SA-076 的 `--json-schema` 載入與輸入／輸出驗證區塊（REQ-019 / FR-019-01／02／03）。`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全通過（0 失敗）。新增 docs/notes/swe/SA-076.md 本輪筆記（結果／根因／教訓）。

**git log --oneline main..HEAD：**
7d939b73 SA-076: 合併 main 解決 PR #206 與 main 的衝突，--json-schema 實作重新通過 cargo check 與 cargo test
c627752f SA-076: 實作 --json-schema JSON Schema 驗證旗標（REQ-019）

**驗收條件（REQ-019）：** AC-019-01 `ommd --json-schema schema.json --print "test"`：schema.json 定義正確時正常輸出、退出碼 0；AC-019-02：欄位缺失或類型錯誤時回報 `Error: input does not match JSON schema`、退出碼非 0；未提供 `--json-schema` 時不做驗證（FR-019-03）。純碼碼任務，不寫測試報告／QA，不合併，不移除 worktree。
