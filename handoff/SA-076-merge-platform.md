**Task ID:** SA-076
**PR:** #206 https://github.com/wusung/oh-my-moda/pull/206
**分支：** SA-076-swe-20261481
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261481
**Head：** c672a54ed8fc866f00a4981c94f27ae3875a8639
**標題：** SA-076 JSON schema
**開立：** task_pr.py 2026-12-16 17:17:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-076
**分支：** SA-076-swe-20261481
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261481（Cargo workspace：/home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261481/oh-my-moda）
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-076-swe-20261481.md

**本次修正：** PR #206 CI FAIL（run 49757220053，job=lint）。module_lint 新增 3 違規皆來自 SA-076 新增程式碼：
- `oh-my-moda/crates/oh-my-moda-cli/src/args.rs` 806 行 > 800（新違規）→ 壓縮 `--json-schema` doc 與純空白行，降至 800。
- `commands/default.rs::run` 318 行 > 基準 292（基準內項目變大）→ 將三個 JSON Schema 區塊抽為 `json_schema.rs` 的 `load_schema`/`validate_input`/`validate_output` 公共函式，`run` 降至 292（=基準）。
- `json_schema.rs` 檔內測試區塊 38 行 > 30（新違規）→ 移出到 `json_schema/tests.rs` 子模組（AGENTS.md 模組化規則：測試不放實作檔）。
修正後 `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全綠（d018 終端時序測試並行跑偶發失敗，單獨 4/4 通過，與本改動無關）。

**git log --oneline main..HEAD：**
c672a54e SA-076: 修正 CI lint 違規，--json-schema 改為模組化公共函式
7d939b73 SA-076: 合併 main 解決 PR #206 與 main 的衝突，--json-schema 實作重新通過 cargo check 與 cargo test
c627752f SA-076: 實作 --json-schema JSON Schema 驗證旗標（REQ-019）

**驗收條件（REQ-019）：** AC-019-01 `ommd --json-schema schema.json --print "test"`：schema.json 定義正確時正常輸出、退出碼 0；AC-019-02：欄位缺失或類型錯誤時回報 `Error: input does not match JSON schema`、退出碼非 0；未提供 `--json-schema` 時不做驗證（FR-019-03）。純程式碼任務，不寫測試報告／QA，不合併，不移除 worktree。

**新增 docs/notes/swe/SA-076.md 本輪筆記（結果／根因／教訓）。**
