**Task ID:** SA-065
**PR:** #458 https://github.com/wusung/oh-my-moda/pull/458
**分支：** SA-065-swe-20261918
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-065-swe-20261918
**Head：** 7814508139c661c0a47d18b0a277828475e80015
**標題：** Redo doctor 嵌入 build commit、Search/Auto-updates 實測、輸出格式對齊 REQ-065
**開立：** task_pr.py 2026-12-20 08:21:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-065（Redo）
**分支：** SA-065-swe-20261918
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-065-swe-20261918
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-065-swe-20261918.md

```
781450813 SA-065: Redo doctor 嵌入 build commit、Search/Auto-updates 實測、輸出格式對齊 REQ-065
```

## 逐條對應退回原因（PM 判定 2026-12-20 07:57:33；lead 補充 c5adc2115）
1. **#1 Commit 取自 cwd HEAD** → 新增 `crates/oh-my-moda-cli/build.rs`，build 時以 `cargo:rustc-env=OMMD_BUILD_COMMIT` 嵌入 commit（`OMMD_BUILD_COMMIT` env → `git rev-parse HEAD` → `GITHUB_SHA`），並監看 HEAD／ref／packed-refs 變動重建；`commit_hash()` 改成「`OMMD_COMMIT` 執行期覆寫 → 嵌入值 → unknown」，顯示 12 碼，不再呼叫 git。
2. **Search 固定 yes** → `doctor/checks.rs::search_status`：在 `$TMPDIR` 建探測檔，呼叫內建 `GrepTool`（agent 實際使用的搜尋引擎）實測，得 `OK (bundled)` 或 `failed (<原因>)`，失敗時計入結尾問題數。說明：ommd 的 Grep 工具用內建 regex 引擎，不呼叫系統 rg，所以檢查內建引擎，不檢查 rg。
3. **Auto-updates 只看一個環境變數** → 依序讀 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`、`DISABLE_AUTOUPDATER`、settings 檔（managed 優先）的 `env.DISABLE_AUTOUPDATER` 與 `autoUpdates: false`，並標出停用來源；另輸出 `Auto-update channel`（settings `autoUpdatesChannel`，預設 latest）。
4. **輸出格式（REQ-065 第 25～115 行，PM 採用 dae43dbf3）** → 標題 `ommd doctor` 不加 `===`、`Key: value` 不縮排、段落 `API connectivity`／`Remote Control`／`This machine`、條列用行首 `- `、狀態詞（OK／disabled／not fetched／not configured／failed (…)／Not tested: …）不用 yes/no、補充原因用 ` — `、結尾 `No installation issues found.`（有問題時為 `N installation issue(s) found.`）＋提示句。
5. **補測試** → `tests/doctor.rs`：非 git cwd 與另建 fixture repo 的 cwd 下 `Commit:` 都等於嵌入的 build commit；`DISABLE_AUTOUPDATER=1` 時顯示 disabled、`TMPDIR` 指向不存在目錄時 `Search: failed (…)`；格式規則逐條檢查。`src/commands/doctor/tests.rs`：pick_commit、auto_updates 優先序、search 成功／失敗、總結句。

## 與 REQ 範例不同之處（值不比對，格式相符）
- 結尾提示句：ommd 沒有 `/doctor` 斜線命令，改成 `To re-check after changing settings or environment, run ommd doctor again.`，避免指向不存在的命令。
- `Config install method`／`Last update attempt`／`Managed settings (remote)`：ommd 沒有對應機制，如實輸出 `not configured — …`／`not recorded — …`／`not fetched — …`。

## 驗證
- `cargo check --workspace --tests`：Finished（通過）
- `cargo test --workspace --no-fail-fast`：exit 0，92 組 `test result: ok`、0 failed
- `cargo test -p oh-my-moda-cli --test doctor`：`test result: ok. 5 passed; 0 failed`
- `module_lint.py`：`MODULE-LINT OK 359`
- 實跑（cwd=/tmp，非 git）：`Commit: 79094967414a`（＝build 時 HEAD 790949674）

## 驗收條件
AC-065-01～04（REQ-065；AC-065-04 改為逐條對照格式規則表，下一輪計分）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #458 29fc93e49e9fcf1f1f8c2adf32a8f7b53c0c80c1（pr_merge.py）
