**Task ID:** CC-ALLTOOLS
**PR:** #166 https://github.com/wusung/oh-my-moda/pull/166
**分支：** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh
**Head：** fd501ce9c7d2c9be7d0f91869891e3d30c9e7056
**標題：** fix(cli): --tools 未知工具名 fail-closed (CC-ALLTOOLS AC-250-R04)
**開立：** task_pr.py 2026-12-15 12:21:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## CC-ALLTOOLS swe — --tools 未知工具名 fail-closed（AC-250-R04）

**Task ID:** CC-ALLTOOLS
**分支:** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh/oh-my-moda
**派工單:** handoff/CC-ALLTOOLS-swe-20261410.md
**Head commits (main..HEAD):**
```
fd501ce9 fix(cli): --tools 未知工具名 fail-closed exit 2 (CC-ALLTOOLS AC-250-R04)
2c838e2a qa: add CC-ALLTOOLS acceptance script (REQ-250)
```

### 改了哪些檔與原因

1. `crates/oh-my-moda-cli/src/args.rs`（+28）
   - 新增 `VALID_TOOL_NAMES`（register_effective_tools 實際註冊的工具名清單，不含特殊展開值 "default"）。
   - 新增 `validate_tools_arg(&Option<Vec<String>>) -> Result<(), String>`：未知工具名回傳 Err，訊息已列出有效名稱（Read/Write/Edit/…）。
2. `crates/oh-my-moda-cli/src/main.rs`（+7）
   - `Args::parse_from` 後立即驗證 `--tools`；未知名即印 stderr 並 `exit 2`，發生在 tokio 執行緒與首次模型呼叫之前（REQ-250 NFR-250-02）。
3. `crates/oh-my-moda-cli/src/tests.rs`（+20）
   - 新增 `validate_tools_arg_accepts_none_and_valid_names`、`validate_tools_arg_rejects_unknown_names`（測試不碰實作檔，置於 crate tests.rs）。
4. `handoff/CC-ALLTOOLS-swe-20261410.md`（新增）
   - 執行紀錄：問題、變更、測試結果、結論、後續。

### 驗收條件（CC-ALLTOOLS qa 驗收，REQ-250）

```
$ cargo check --workspace --tests   -> Finished，無新錯誤（僅預先存在警告）
$ cargo test --workspace --no-fail-fast -> 全數測試 0 failed（d018 pty 終端測試為本環境無 tty 之預先存在限制，與本改動無關）
$ cargo test validate_tools_arg -> 2 passed
$ bash tests/acceptance/CC-ALLTOOLS.sh /tmp/cc-alltools-sb target/debug/ommd
  PASS R04-1 --tools '' exit 2，訊息含 requires at least one tool name
  PASS R04-2 --tools "bogus" exit 2 且 stderr 列有效工具名（原 ❌ 現 ✅）
  PASS R01 / PASS R03
  QA-ACCEPTANCE OK (exit=0)
```

AC-250-R04 已由 FAIL 改為 PASS，CC-ALLTOOLS qa 驗收 QA-ACCEPTANCE OK。

未合併、不直接執行 gh；合併由 pr-merge.sh / 推進器依 merge-guard、CI、review 判定。
