**Task ID:** SA-103
**PR:** #433 https://github.com/wusung/oh-my-moda/pull/433
**分支：** SA-103-swe-20261896
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-103-swe-20261896
**Head：** a615a11583ab930aacc94a111e5bca63f00d8221
**標題：** Redo --cloud 解析 claude.ai URL 並只附加既有會話，無效輸入明確報錯
**開立：** task_pr.py 2026-12-20 04:53:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-103（Redo）
**Branch:** SA-103-swe-20261896
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-103-swe-20261896
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-103-swe-20261896.md
**REQ:** oh-my-moda/docs/requirements/sa/REQ-103-cloud.md；驗收檔 oh-my-moda/docs/acceptance/SA-103.md（PM 判定 2026-12-20 04:45）

## Commits（main..HEAD）
```
a615a1158 SA-103: Redo --cloud URL 解析 claude.ai/code/<id> 只附加既有會話，無效／不存在 ID 與 URL 明確報錯
```

## 逐條對應退回原因（PM Redo 範圍 1～5）
1. URL 只接受 `https://claude.ai/code/<id>`，解析出 `<id>` 後只載入既有會話：`cloud_session::parse_cloud_url`＋`resolve_cloud_session`（`load_existing`），移除佔位 `Uuid::new_v4()`。容許結尾 `/`、`?query`、`#fragment`。
2. 會話不存在 → `Error: 找不到雲端會話: <id>`，exit 1，不建檔；非 claude.ai 網域（含 `http://`、`claude.ai.evil.com`）／空 ID／ID 非 UUID／多餘路徑 → 明確錯誤，exit 2。UUID 分支同樣改 `load_existing`，不再 `load_or_create`。
3. 說明文字分支（AC-103-01）與既有 ID 附加（AC-103-02）行為不變，輸出仍為 `Session: <id> (created|loaded for cloud)`。
4. 測試：`src/cloud_session/tests.rs`（7 個單元測試）、`tests/sa103_cloud.rs`（3 個整合測試，mock 模型：建立→ID 附加→URL 附加同一會話且不新建；不存在 ID／URL exit 1；example.com／空 ID／abc123 exit 2，皆無 panic、不建檔）。
5. 模組化：`--cloud` 邏輯抽到 `oh-my-moda-cli/src/cloud_session.rs`（lib crate，`lib.rs` 依字母序加一行）；`app.rs` 只留衝突檢查與 `resolve_cloud_or_exit` 呼叫。`async_main` 542 → 485 行，`scripts/module-baseline.json` 同步下修。

## 未做（範圍外）
- `--ssh`／遠端開發（REQ-205-remote-development）：PM 裁決不採用。
- 接真正雲端端點（#1／#2 疑點）：PM 裁決不計入本輪，另開 REQ。
- REQ 原文範例 `https://claude.ai/code/abc123`：`abc123` 非本機會話 ID（UUID），依範圍 2「格式不符」回明確錯誤（exit 2）。

## 驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：exit 0，加總 1317 passed、0 failed（最後一行 `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`）
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK`

## 驗收條件
AC-103-01～04（REQ-103-cloud.md），對應上方第 1～4 點。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #433 5905694f133c2710f64f2bae932f6356a5aaeb0a（pr_merge.py）
