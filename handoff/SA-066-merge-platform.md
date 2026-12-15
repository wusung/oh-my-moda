**Task ID:** SA-066
**PR:** #145 https://github.com/wusung/oh-my-moda/pull/145
**分支：** SA-066-swe-20261358
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-066-swe-20261358
**Head：** c64f54961c761536dbfaf1ef6cf8fce3fd1d4716
**標題：** SA-066 實作 ommd mcp 子命令群組
**開立：** task_pr.py 2026-12-15 06:11:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-066
分支: SA-066-swe-20261358
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-066-swe-20261358

## 摘要

SA-066 task PR #145 review agent FAIL（head f211f810），本次在原分支修正 review 缺陷並重推，同一張 PR 更新、重新 review。

## 本次修正與原因

依 `handoff/SA-066-verify-fail.md` 與 PM 2026-12-15 05:30 釐清：

1. `add`（非 `--web`）與 `add-json` 的 `--client-secret` 不再以 `_` 前綴忽略；以 `resolve_client_secret` 依序以 CLI、`MCP_CLIENT_SECRET` 環境變數、互動提示取得；終端機非互動且未提供時明確報錯（原 `add.rs:68-69` `let _ = client_secret.as_deref()`、add_json.rs `_client_secret`）。`client_secret` 絕不寫入設定檔或日誌（NFR-066-01）；實際 OAuth 由 `login` 使用（FR-066-02 由 `login` 負責後續流程）。
2. `resolve_client_secret` 改為 `pub(crate)` 於 `add.rs`，供 `add-json` 複用（`super::add::resolve_client_secret`）。
3. `docs/notes/swe/SA-066.md` 增加 `## 2026-12-15 swe-20261366` 筆記（結果／根因／教訓）。

## 驗證（本機，worktree oh-my-moda/）

- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：全數通過（0 failed）
- `scripts/py/module_lint.py`：MODULE-LINT OK

## `git log --oneline main..HEAD`

c64f5496 SA-066: 修正 mcp add/add-json --client-secret 被忽略的缺陷
f211f810 Merge branch 'main' into SA-066-swe-20261358
09a7f605 Merge branch 'main' into SA-066-swe-20261358
524af8d0 SA-066: 修正 mcp 子命令 review 缺陷（--web 註冊、client_secret 環境變數/互動提示、list/get 健康檢查逾時、login OAuth 貼回、serve MCP 接聽）
14758ad0 feat(ommd): 實作 mcp 子命令群組 (SA-066)

## 驗收條件

- 不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推送後由推進器規則 10b-pr 開 review tab 審查，merge-guard、CI、review 都通過後由 pr-merge.sh 合併。
- 只修本任務的問題；`add --web` 定位決策（ommd 不複用 claude.ai 帳號，直接呼叫 connector API）已由 PM 裁決，REQ-066 開放問題 #1 之檔面修訂交 SA/lead，本輪不修訂 REQ 檔。

不合併、不移除 worktree。

**已合入：** PR #145 68a262e94c8bab00a3256d7352f2eaf6c0b8a6ec（pr_merge.py）
