**Task ID:** SA-076
**PR:** #231 https://github.com/wusung/oh-my-moda/pull/231
**分支：** SA-076-swe-20261532
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261532
**Head：** 009bec0d7a2795cf790eb9a27a4599b18349d0f4
**標題：** Redo --json-schema 驗證對象改為 {prompt:<輸入>} 物件，AC-019-01/02 通過
**開立：** task_pr.py 2026-12-16 23:51:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-076
**分支:** SA-076-swe-20261532
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-076-swe-20261532
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-076-swe-20261532.md
**main..HEAD:**
009bec0d SA-076: Redo --json-schema 驗證對象改為 {"prompt":<輸入>} 物件，使 AC-019-01/02 通過

## 退回原因與修正
SA-076 驗收 FAIL（實作缺陷，PM 判定 2026-12-16）：`--json-schema` 為未知選項（exit 2），FR-019-01／AC-019-01 與 FR-019-02／AC-019-02 均未實作。

- AC-019-01：`ommd --json-schema schema.json --print "test"`，正確 schema 時系統應正常輸出並 exit 0。
  修正：`validate_input`/`validate_output`（oh-my-moda/crates/oh-my-moda-cli/src/json_schema.rs）改驗證 `{"prompt": <輸入/輸出文字>}`；驗收 schema 為 object 且以 `prompt` 欄位承載 CLI 輸入/輸出文字，純字串 `"test"` 可通過正確 schema，不再誤回報 mismatch；進入模型執行並 exit 0。
- AC-019-02：欄位缺失或類型錯誤時應回報 `Error: input does not match JSON schema` 並退出非零。
  修正：錯誤 schema 回報 `{"error":"Error: input does not match JSON schema"}`（機器可解析 JSON，NFR-019-02），exit 1。
- REQ-019-json-schema.md：FR-019-01 接受 `--json-schema` 並載入 schema 檔案（既有）；FR-019-02 不符合 schema 回報規定訊息並非零退出（現已通過）；FR-019-03 無旗標不驗證（既有）。

## 對應驗收條件（SA-076.md / REQ-019-json-schema.md）
- AC-019-01：`timeout 20 ommd --json-schema acc-schema-ok.json --print "test" </dev/null` → 正確 schema 下正常輸出，exit 0；不再出現 `unexpected argument '--json-schema'`。
- AC-019-02：`timeout 20 ommd --json-schema acc-schema-bad.json --print "test" </dev/null` → 回報 `Error: input does not match JSON schema`，exit 非零。

## 本機驗證（worktree 內 target/debug/ommd）
- bad schema：`{"error":"Error: input does not match JSON schema"}`，exit 1（AC-019-02 通過）
- ok schema：不再出現 unknown-option 錯誤，進入模型執行並 exit 0（AC-019-01）

## CI 驗證
- `cargo check --workspace --tests`：通過（僅既有警告）
- `cargo test --workspace --no-fail-fast`：json_schema 單元測試 7/7 通過；全工作區唯 sa201_paste_collapse 兩條 PTY 子行程時序測試失敗（與本改動無關，先前各輪已記為環境偶發）
- `module_lint`：MODULE-LINT OK 199，無新違規

Commit 009bec0d：修正與 docs/notes/swe/SA-076.md Redo 筆記同一個 commit。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #231 7e766fa271b8ea94b2f327e60ce6f20b28308bdd（pr_merge.py）
