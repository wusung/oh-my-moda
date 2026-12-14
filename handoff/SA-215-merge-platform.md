**Task ID:** SA-215
**PR:** #116 https://github.com/wusung/oh-my-moda/pull/116
**分支：** SA-215-swe-20261313
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-215-swe-20261313
**Head：** 5afe8fc9c8e910b9458d4ab541cc5ba302590d4e
**標題：** SA-215 Agents file (--agents-file) (REQ-213)
**開立：** task_pr.py 2026-12-14 05:20:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-215
**Branch:** SA-215-swe-20261313
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-215-swe-20261313/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-215-swe-20261313.md
**Commits (main..HEAD):**
5afe8fc9 SA-215: 實作 Agents file (--agents-file) (REQ-213)

**改了哪些檔與原因:**
- `crates/oh-my-moda-cli/src/commands/default.rs`: 在 `--print` 非互動路徑中加入 `--agents`/`--agents-file` 載入。`--agents-file` 旗標與 `load_agent_types_from_json(is_file=true)` 已存在於 `args.rs` 與 `subagent.rs`，且互動模式（`interactive.rs`）與子命令（`agent_prompt.rs`、`subagent/mod.rs`、`session/mod.rs`）皆已載入，唯獨 `--print` 路徑（`default.rs`）尚未載入。補上此一入口點，使 `ommd --agents-file --agents <path> --print "..."` 能讀取檔案作為自定義代理定義（FR-213-01），失敗時以 stderr 警告並繼續啟動（FR-213-04）。未指定 `--agents-file` 時 `--agents` 仍直接解讀為 JSON 字串（FR-213-02）。

**驗收條件:**
- AC-213-01: `ommd --agents-file --agents /path/to/file.json --print "test"` 成功載入代理並執行 print。
- AC-213-02: 不存在的檔案路徑顯示 "Failed to read agents file: ..." 錯誤。
- AC-213-03: 無效 JSON 顯示 JSON 解析錯誤。
- AC-213-04: 未指定 `--agents-file` 時 `--agents '[{"name":"direct"}]'` 仍直接載入 JSON 字串。

**模組化規則:** 僅修改既有檔，未新增檔案；`default.rs` 327 行（≤800）；單一函式未超標；測試不放實作檔（既有測試於 `crates/oh-my-moda-agent/tests/subagent_tools_test.rs`）。
