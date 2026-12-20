**Task ID:** D-043
**PR:** #451 https://github.com/wusung/oh-my-moda/pull/451
**分支：** D-043-swe-20261913
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-043-swe-20261913
**Head：** 1f04144ef69912314ee7571a1a6b13e288c7198d
**標題：** D-043: insights 第二次報告不再遺失舊會話（每會話快取）
**開立：** task_pr.py 2026-12-20 07:00:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-043：insights 第二次報告不再遺失舊會話

- Task ID：D-043（defect，Medium，v0.9.0 線）
- 分支：`D-043-swe-20261913`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-043-swe-20261913`
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-043-swe-20261913.md`

### git log --oneline main..HEAD
```
1f04144ef D-043: insights 快取每會話分析結果，報告恆涵蓋全部會話
```

### 改動檔與原因
- `crates/oh-my-moda-cli/src/commands/insights/cache.rs`（新）：`analyzed-sessions.json` 由 ID 清單改為每會話分析快取（version 2；鍵＝會話 ID，值＝messages 檔大小／mtime＋`SessionAnalysis`，過短會話存 null）。`collect()`：total＝全部非佔位會話，分析最近 200 個非過短會話，命中快取且檔案未變動則不重算；舊 ID 清單／壞檔視為無快取並以新格式覆寫。
- `crates/oh-my-moda-cli/src/commands/insights.rs`：`run()` 改呼叫 `cache::collect`／`cache::save`，移除會把已分析會話排除在報告與 total 外的 `load_analyzed`／`save_analyzed`（410 → 361 行）。AC-082-01～05 行為（HTML 報告、timestamped 副本、清理）未變。
- `crates/oh-my-moda-cli/src/commands/insights/tests.rs`：新增 (b) 快取命中不重算、檔案變動只重算該會話；(c) 舊格式可讀並覆寫。移除舊 roundtrip 測試。
- `crates/oh-my-moda-cli/tests/d043_insights_cache.rs`（新）：(a) 230 個會話實跑 `ommd insights` 兩次。

### 測試證據
- 修改前 (a)：`FAILED` — 第 2 次實得「分析 30 sessions (30 total)」。
- 修改後 (a)(b)(c) 皆 ok；insights 單元 17 passed；`sa101_insights_copies` ok。
- `cargo check --workspace --tests` Finished；`module_lint.py` → `MODULE-LINT OK 355`。
- `cargo test --workspace --no-fail-fast`：除 4 項既有並行不穩定測試外全 ok（`tool::todo::tests` 2 項、`commands::plugin::install::tests` 2 項；未被本 PR 觸及，todo `--test-threads=1` 6/6 ok，plugin::install 單獨重跑 9/9 ok）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #451 f46e11df942e37d43f02d29ea335dd3bfd8dca7a（pr_merge.py）
