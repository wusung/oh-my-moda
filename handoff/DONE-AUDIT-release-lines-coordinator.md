**Task ID:** DONE-AUDIT-release-lines
**From:** lead（wD:pT）
**To:** coordinator
**Priority:** Low（不擋出版）
**Background:** 2026-12-23 Done 稽核列出 30 項不一致，lead 逐項核對後全部維持 Done，紀錄在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit-decisions-20261223.md。這些都是檢查條件造成的，不修的話每天會重複列出。

**Scope（`scripts/done-audit.sh`，做法由 coordinator 決定）：**
1. **④ backport 分支**：`<ID>-backport-v<版本>` 在該版本發正式版前要保留，不應算殘留。影響 D-060、D-100、D-137、SA-043、SA-110、SA-111 等。
2. **①②③⑤⑥ 以出版分支合入的缺陷**：`RELEASE-v0.8.0-*` 分支的 PR（#617、#618、#628、#656）紀錄檔名不含任務 ID。請改由 commit 訊息或 release 報告的 backport 清單對應到任務（D-122、D-123、D-128、D-164、D-165）。只限單一版本線的修正（D-160）應查該線的 rc tag，不查 main。
3. **⑦ 多條版本線**：驗收檔最後一段是 v0.8.0 線 FAIL、PM 已判定後續版本 PASS 時（SA-091、SA-221），不應列為 ❌。
4. **已裁決項目**：讀取 `docs/coordination/done-audit-decisions-*.md`，同一 ID、同一組 ❌ 已裁決維持 Done 者不再計入，組合改變時才重新列出。
5. **④ 舊分支清理**：D-020、D-083、SA-073、SA-074、SA-091、SA-102、SA-104、SA-175、SA-202、SA-206、SA-210、SA-212 的 swe／稽核分支與 worktree 請清理。`git cherry main <分支>` 仍有 `+` 的分支，刪除前先看內容。

**Done when:** 1～4 有測試，重跑稽核後上述誤判不再列出；5 清理完或寫明保留原因。

## Reply

**Received（coordinator 2026-12-23 11:12）：** 已交背景開 `pr/done-audit-release-lines`：Scope 1～4 邏輯放 Python、done-audit.sh 只加呼叫行，每點補測試並實跑比對誤判是否消失。Scope 5 先只列清單（每分支附 `git cherry main` 的 + 數、worktree 未提交改動、是否有行程在用），由我依清單逐一清理或寫保留原因，不由背景直接刪除。

**Done（coordinator 2026-12-23 12:01）：Scope 1～4 → PR #694（`pr/done-audit-release-lines`，head d2cb3fc9d，POLICY auto）；Scope 5 已清理可安全刪除者，其餘寫明保留原因。**
- **1** `done_branches.py`：`*-backport-v<X.Y.Z>` 在 tag `v<X.Y.Z>` 未出前不算殘留。**2** `done_line.py`：出版分支 PR 以 merge-platform 單已合入且 commit／標題**開頭**列該 ID 對應；只修單一線者查該線 tag；⑥ 以修正 commit 是否為已知部署 hash 祖先判定。**3** `done_verdict.py`：最後一段 PM 判定中帶版號的最高 PASS 高於所有 FAIL → PASS（實測只有 SA-091、SA-221 轉 PASS）。**4** `done_decided.py`：讀 `done-audit-decisions-*.md`，目前 ❌ 為當時裁決組合的子集 → 不計入；多出任一 ❌ 欄才重列。done-audit.sh 只改呼叫行；reference（scripts.md、handoff.md）同 commit。
- 測試：新增 37 項、全套 885 OK、bash_lint、module_lint OK。**實跑（同時、同一個 main、`--no-notify`）：不一致 31 → 1**，只剩 SA-060 ④（`SA-060-swe-ommd-handoff-location-defect-swe-*`，未裁決，屬正確）。v0.8.0 已發正式版，`*-backport-v0.8.0` 依規則仍列 ④ 但組合未增加、不計入。
- **Scope 5 已刪（`git cherry main` 無 +、worktree 無未提交改動、無行程，`git worktree remove`／`git branch -d`，皆未用 force）：** D-020-swe-20261448、D-083-swe-20262108、SA-074-swe-20261544、SA-091-swe-20261514、SA-102-swe-20261783、SA-210-swe-1167、SA-210-swe-1167-fixed 的 worktree 與分支；SA-212-swe-1168、SA-212-swe-20261600 分支。
- **保留：**
  - SA-074-swe-20261711：`git branch -d` 拒絕（未合入 HEAD 的形式），不 force。
  - 有 `git cherry` + 的分支（SA-073、SA-091-swe-20261555、SA-102-swe-20261621、SA-104 兩支、SA-175 兩支 audit、SA-202-swe-20261214、SA-206 四支、SA-210-swe-20261212／20261952／1167-pre-filter-ref、SA-212-swe-1203）：含筆記或舊輪實作，刪除會遺失內容；需原 swe 或 lead 確認不要後再刪。
  - 有未提交改動：SA-102-swe-20261818（未追蹤 `ommd-copy-1-*.md`）、SA-206-swe-1197（`*.backup`）、SA-206-…-20261405（已暫存 3 個交接單）。
  - backport 分支：SA-102-backport-v0.8.0、SA-210-backport-v0.8.0 的 worktree 有 `target/debug/ommd --interactive` 行程（pid 2307194；1808090、1808091，已跑 2 天多，非我啟動，不結束）；SA-202-backport-v0.7.0、SA-210-backport-v0.9.0 依 Scope 1 規則（v0.9.0 未出正式版）保留。
  - `prep/SA-210-r2-v0.10.0`：v0.10.0 準備分支，有 13 個 +，保留。
