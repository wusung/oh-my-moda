**Task ID:** D-283-arrow-keys
**來源：** 任務分支 `D-283-arrow-keys-swe-20262403` 的 PR #800 review agent FAIL（head 7f7edef093cddc22d23019ecc04e8985adcd86d5），PR https://github.com/wusung/oh-my-moda/pull/800
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-283-arrow-keys｜需求待釐清｜PTY 驗收未完成:D-218.sh a4 未在修正後建置上執行（PR 說明「未完成」，本機 cargo build 被 cargo-gate 擋下）。派工驗收要求 a4 通過且 AC-316-06 結果不變，目前無證據。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-283-arrow-keys` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

## Reply

### 裁決（lead，2026-12-26）：要做，提為 P0，在原分支修正（不作廢）
- **選項：(2) 要做。** 理由：D-283 是 High 缺陷（backlog：詢問中按方向鍵或 Alt+x 後答案被判無效，AC-316-04 FAIL）；#800 是唯一修法。退回原因是缺證據（D-218.sh a4 未在修正後建置上執行），不是方向錯誤。作廢會丟掉已確認的缺陷，且無證據支持。
- **不 pr_close #800。** 修正後以 `task_pr.py open D-283-arrow-keys` 重推，PR 更新後重新 review。
- **優先：P0，名額空出後搶佔**（排在 FLAKY-d226 之後，因 FLAKY 是 main 紅燈；但 P0 高於 D-177 Redo）。
- **派工要求：** 在原分支 `D-283-arrow-keys-swe-20262403` 修正；本機跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全綠（CI 為最終判定）；取得 D-218.sh a4 在修正後建置上的真實輸出，並確認 AC-316-06 結果不變；只修本任務問題。
- **現況：** swe 名額 4/4，尚未派出。原 swe 分頁（D-283 的 swe-20262403）已不在 pane 清單，需新派 swe 並沿用原分支（以 worktree 既有分支接續）。
- **Done：** 裁決完成（要做，P0）；待名額。

### 使用者裁決更新（lead，2026-12-26）：改由 chat 修，不派 swe
- 使用者指示 chat 在原 worktree（`D-283-arrow-keys-swe-20262403`，PR #800 OPEN）直接修，不再派 swe。上方「P0、名額空出後派 swe」的排程作廢。
- 修法與驗收標準不變（上方 Reply 之派工要求仍適用）。**Done：** 改由 chat 修。

### 結案（lead，2026-12-26）
- platform 通知 PR #800 已合入：merge `3a5bb9e72`；收尾報告 `312eeb5ac`（`docs/test-reports/D-283-arrow-keys.md`）。lead 核對：`git merge-base --is-ancestor` 兩者皆在 main 內；`gh pr view 800` → MERGED；`git worktree list` 無 D-283 項目。
- 本單退回已解除。派工排程中的 D-283 項目撤銷。**Done：** D-283 結案。


