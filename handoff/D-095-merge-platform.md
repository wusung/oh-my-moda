**Task ID:** D-095
**PR:** #560 https://github.com/wusung/oh-my-moda/pull/560
**分支：** D-095-swe-20262123
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-095-swe-20262123
**Head：** 69d5576c563ac108b3ba95ce0d9d709f7d7d3c42
**標題：** Manual 模式免權限工具不再逐次詢問（修正 lint 與 handoff 異動）
**開立：** task_pr.py 2026-12-21 09:14:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

D-095 修正重推：PR #560 先前因「task PR 異動 handoff/」被 merge-guard 擋下，且 CI lint（run 50700229460，job=lint）失敗。本次僅修本任務的實作缺陷，不碰其他任務。

## 分支／worktree

- 分支：D-095-swe-20262123
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-095-swe-20262123

## 本次修正與原因

1. 移除 task 分支對 handoff/ 的異動（merge-guard 要求：交接單只在主 tree /home/ubuntu/Workspace/oh-my-moda/handoff/ 維護，不得納入 task 分支 commit）。
2. CI lint 修正：`loop_.rs` 與 `permission/tests.rs` 皆為 `scripts/module-baseline.json` 登記的超標檔；D-095 的 `requires_permission` 閘門與三項新測試擴大了它們。壓縮 D-095 新增內容（`loop_.rs` 1192→1184、`permission/tests.rs` 955→906，回到基準值，基準檔未調高），並把 D-095 的三項行為測試遷入 `crates/oh-my-moda-config/tests/d095_tool_exempt.rs`（整合測試檔，不計入 `src/` 行數上限），驗證覆蓋不變。
3. 增加交接筆記 `docs/notes/swe/D-095.md` 節 `## 2026-12-21 swe-20262129`（結果／根因／教訓）。

未修項目：無（失敗分類為實作缺陷，無「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」條件）。

## 驗證

- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：乾淨殼層環境（`env -u ANTHROPIC_*`）全通過；先前 6 個失敗為殼層遺留 `ANTHROPIC_AUTH_TOKEN` 等 legacy 環境變數所致，與本改動無關（同 PR 驗證說明）。
- `scripts/py/module_lint.py`：`MODULE-LINT OK 499`

## `git log --oneline main..HEAD`

69d5576c5 D-095: 修正 PR 檢查失敗（移除 handoff/ 異動、D-095 程式碼與測試回到 module-baseline 上限、D-095 行為測試遷入 crate tests/）
1cd6b2783 D-095: 從 task 分支移除 handoff/ 變更（merge-guard 要求）
7da0dbd06 D-095: Manual 模式免權限工具不再逐次詢問

## 驗收條件（D-095 backlog）

- Manual 模式：todowrite 等免權限工具決策為 Allow（不逐次詢問）；bash 等需權限工具仍 Prompt。
- deny 規則命中免權限工具仍為 Deny。
- commit 含 Task ID；開 task PR（本單）。

**已合入：** PR #560 9da7bd20959d7c054d56e6ee0dea31ac77af1802（pr_merge.py）
