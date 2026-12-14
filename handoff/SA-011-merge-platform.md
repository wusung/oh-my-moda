**Task ID:** SA-011
**PR:** #129 https://github.com/wusung/oh-my-moda/pull/129
**分支：** SA-011-swe-20261336
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-swe-20261336
**Head：** 67071282fc5a2c64ea18e5d3ab77d80a2fa96ac8
**標題：** Redo 支援 --settings JSON 字串與設定層級旗標
**開立：** task_pr.py 2026-12-14 19:19:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-011（Redo：驗收失敗退回）

**分支：** SA-011-swe-20261336

**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-swe-20261336

**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-011-swe-20261336.md

**git log --oneline main..HEAD:**
```
67071282 SA-011: Redo 支援 --settings JSON 字串與設定層級旗標
```

**改了哪些檔與原因：**
- `oh-my-moda/crates/oh-my-moda-cli/src/main.rs`：新增 `resolve_settings_file`，`--settings` 傳入 JSON 物件字串（如 `--settings '{"theme":"dark"}'`）時寫入臨時檔案並作為 custom（最高優先級）settings source 載入，修正先前 JSON 字串被當檔案路徑略過、設定從未載入（FR-011-01 未滿足，導致 `--settings/--setting-sources` 旗標整組不存在的驗收退回）。
- `docs/notes/swe/SA-011.md`：新增 `## 2026-12-14 swe-20261336 Redo` 節（結果／根因／教訓）。

**驗收條件（對應退回原因）：**
- `--settings ./custom-settings.json`：被接受（非 exit 2）。
- `--setting-sources user,project`：被接受（非 exit 2）。
- `--settings '{"theme":"dark"}'`：JSON 字串現在可解析並載入（先前為檔案路徑略過）。
- `--settings ./settings.json --setting-sources user`：合併被接受（非 exit 2）。
- `--strict-mcp-config --settings ./settings.json`：合併被接受（非 exit 2）。

本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（exit 0）。CI 仍為最終判定。

不合併、不直接執行 gh，交由推進器開 review tab 與 pr-merge.sh 合併。
