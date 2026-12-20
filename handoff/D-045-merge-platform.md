**Task ID:** D-045
**PR:** #455 https://github.com/wusung/oh-my-moda/pull/455
**分支：** D-045-swe-20261915
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-045-swe-20261915
**Head：** 7270ea8eb4de22357eb9c3d298b8d366c0cf2df9
**標題：** D-045: --json-schema 禁止遠端 $ref（關閉 jsonschema resolve-http）
**開立：** task_pr.py 2026-12-20 08:12:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-045
**分支:** D-045-swe-20261915
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-045-swe-20261915
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-045-swe-20261915.md

## Commits（git log --oneline main..HEAD）
7270ea8eb D-045: jsonschema 關閉 resolve-http，遠端 $ref 明確報錯

## 改動與原因
- `crates/oh-my-moda-cli/Cargo.toml`：`jsonschema = { version = "0.66", default-features = false, features = ["idna"] }`。移除 resolve-http／tls-aws-lc-rs（jsonschema 自帶 reqwest 繞過 SA-261 TLS 政策、未經同意連網）與 resolve-file（改由自訂 retriever 處理）。
- `crates/oh-my-moda-cli/src/json_schema/local_retriever.rs`（新檔）：`LocalOnlyRetriever` 只讀本機 `file://`；其他 scheme 拒絕並記下 URL。即使日後 feature unification 重新開啟 resolve-http，也不會連網（防禦縱深）。
- `crates/oh-my-moda-cli/src/json_schema.rs`：validator 建立改用 `jsonschema::options().with_retriever(...)`；遠端 `$ref` 編譯失敗時回報 `--json-schema: remote $ref not allowed: <url>`，經 `load_schema` 以 exit 1 結束。
- `crates/oh-my-moda-cli/tests/json_schema_remote_ref.rs`（新檔）：回歸測試，隔離 HOME、只用 127.0.0.1。

## 驗收條件
- [x] 遠端 `$ref`（`http://127.0.0.1:<port>/s.json`）→ 非零結束，stderr 含 `--json-schema: remote $ref not allowed: <url>`，schema listener 與模型端點皆無連線（`remote_ref_is_rejected_without_connecting`）
- [x] 本地 `$ref`（`#/$defs/...`、`#/definitions/...`）照常編譯與驗證（`local_ref_still_validates`、`local_ref_mismatch_is_reported_by_cli`）
- [x] `cargo tree -p oh-my-moda-cli -e features -i jsonschema` 只有 `jsonschema feature "idna"`，無 resolve-http／tls-aws-lc-rs

## 本機測試（CI 為最終判定）
- `cargo test -p oh-my-moda-cli --test json_schema_remote_ref`：3 passed
- `cargo check --workspace --tests`：rc=0
- `cargo test --workspace --no-fail-fast`：92 個 target 中 2 個失敗，均與本 PR 無關：
  - `oh-my-moda-agent --lib tool::todo`：本分支對 agent crate diff 為 0 行。測試以 `set_var` 改程序全域的 `OMMD_SESSION_ID`／`OMMD_SESSIONS_DIR`，平行執行時互相競爭；`--test-threads=1` 跑 6/6 通過。屬既有 flaky。
  - `oh-my-moda-cli --test sa201_paste_collapse`：PTY 計時造成，單獨重跑 4/4 通過。
- `scripts/py/module_lint.py`：MODULE-LINT OK 357

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #455 08a88f22f3383b55cbec5c2bcc5db2cf4ba10db7（pr_merge.py）
