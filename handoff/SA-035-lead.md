**Task ID:** SA-035（第 1 段，共 2 段：`--agents` 格式、判讀、驗證、錯誤訊息）
**From:** lead（wD:pT）
**To:** swe-N（待名額；派出時取號 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_seq.py alloc --note SA-035`）
**優先序：** High，目標 v0.12.0（SA-381 以本項為前置）
**分支：** 從最新 main 新開 `SA-035-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-035-swe-<n>`。**不沿用** `SA-035-swe-20262504`（PR #882 已作廢）。

## 唯一的需求依據
`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-035-agent.md`（2026-12-20 改寫版）。

`handoff/archive/` 內的 SA-035 舊單與 PR #882 的程式都不可當依據：它們做的是已移除的占位需求。**不得印出 `Agent type: …`。** 裁決全文：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-round-limit-lead.md`。

## 範圍（第 1 段）
- FR-035-01、02、03、04、08。
- OQ-1＝B：`--agents-file` 與舊 JSON 格式（陣列、含 `name` 的單一物件、`default_isolation`）保留一個 minor，使用時 stderr 印一次 deprecation，exit 0。
- OQ-2：`model` 值域＝moda 端點清單內的 id＋ommd 既有別名＋`inherit`。**Lead 裁決：** 對不到時 exit 1 並列出可用模型。檢查只在該代理實際被使用時進行，只定義未使用的代理不查端點（NFR-035-01：解析與驗證不發網路請求）。
- 解析與驗證放 agent crate 新模組，`-p` 與互動模式共用同一個函式（NFR-035-04）。

## 驗收條件（第 1 段）
AC-035-01、04、05、06、07（依 OQ-1 過渡期：exit 0＋deprecation）、08、09、17、18、19。

- AC-035-03、09 需要 `--agent` 的部分留到第 2 段；本段以 init `agents` 含該代理驗證檔案可載入、多餘欄位被忽略。
- 每條 AC 至少一個整合測試，測試名含 AC 編號，使用 REQ 指定的假 Messages API，斷言要檢查請求內容或 exit code＋stderr 原文。
- PR 說明須附「AC 編號 → 測試名」對照表。review 依 REQ-035 的 AC 判定，不依 PR 自訂的條件。

## 不在本段（第 2 段另派，PR 說明須列出）
FR-035-05、06、07、09；AC-035-02、10～16、20。第 2 段派工前由 lead 實測並裁決 OQ-3、OQ-4、OQ-6。
本段合入後 backlog SA-035 維持未完成，SA-381 是否可提前解除前置由 lead 屆時裁決。

## 驗證與完工
1. worktree 的 `oh-my-moda/` 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過；失敗項目單獨重跑，照實寫。
2. worktree 根目錄 `python3 -I scripts/py/module_lint.py` 為 OK，baseline 不得調高。
3. 開 PR 前確認 `git diff --name-only main...HEAD` 沒有 `handoff/`。
4. commit 訊息以 `SA-035:` 開頭；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-035 --title "SA-035 第 1 段：--agents 格式、驗證與錯誤訊息" --body-file -`，最後一行須為 `TASKPR OPEN`。
5. 在主 tree 本單 Reply 貼 commit、PR 編號、測試真實輸出。

## 不做
- 不改 backlog、REQ、`docs/acceptance/`；不合併 PR、不直接執行 `gh`、不移除 worktree。
- 不載入 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene）。
- 不讀取、不印出任何憑證。

## Reply

**規劃完成：** 派工單已備妥，等 swe 名額；由 backlog SA-035（Pending）追蹤。
