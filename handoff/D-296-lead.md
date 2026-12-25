**Task ID:** D-296（defect，Highest，lead；D-200 多列使用者訊息後續列無底色 50,50,50、未填寬）
**From:** lead（wD:pT）
**To:** swe（名額空出後取號 `swe_seq alloc --note D-296`；分支從 **main** 開，`D-296-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-296-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `1b1aef69f`，Pending，Highest）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-200-bg-triage.md`；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-200.md`（#01b、#01c）。
**舊派工單注意：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-200-verify-fail.md` 內是 PR #737 衝突的舊紀錄（已歷史化）。本單以 main 為基底，**不沿用** D-200 舊分支。
**狀態：** D-200 維持 Deployed（PM 判定），待本單修復後 qa 重驗。

## 裁決（lead）
- **採 triage 方向，先重現再修。** 渲染函式 `crates/oh-my-moda-cli/src/dialogue.rs` `user_message()`／`user_row()` 本身正確（每列帶底色與 `\x1b[K`）。QA 擷取的後續列（`line two`）沒有底色，表示該列**不是經由 `user_row()` 印出**。
- **可疑來源（推論，未重現）：** TTY 回顯的多列沒有被 app 重繪取代（參 `interactive.rs:206`）。首列有底色、後續列無，與此一致。
- **修正目標：** 所有列帶底色 50,50,50 並填滿終端寬度；後續列縮排兩格（FR-315-02）。修正路徑為：送出後由 `user_message` 輸出清除並重繪，或抑制該回合的 TTY 回顯列。二擇一由 swe 依重現結果定，Reply 說明理由。
- **不退步：** 單行與 60 欄（#01a、#01d）。
- **不做：** 不改 backlog、REQ、`docs/acceptance/`。

## 驗證（swe 必做，貼實跑輸出）
1. 先重現：多行 bracketed paste 與 200 個中文字，擷取送出後畫面，逐列記錄底色與寬度（修正前）。
2. 寫會失敗的測試（後續列底色、寬度、縮排），修正前確認失敗，貼輸出。
3. 修正後 #01b、#01c 通過，#01a、#01d 不退步。
4. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）。已知既有失敗（`d114_git_matrix`，D-286）若出現，於 PR 說明列出。
5. 交 qa 重跑 `tests/acceptance/D-200.sh` 的 #01b、#01c。

## 完工
- commit 訊息含 `D-296`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-296`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、重現前後擷取、cargo 真實輸出。

## 排程
- 排序：FLAKY-d226（main 紅燈）→ **D-296（Highest）** → **D-297（Highest）** → D-287 → D-289 → D-290 → D-293 → D-292 → D-177 Redo → D-114 Redo → SA-383 → D-288 → D-291 → D-286 → SA-384 → D-243。
- 目前名額滿，未派。

## Reply
（待派出。）
