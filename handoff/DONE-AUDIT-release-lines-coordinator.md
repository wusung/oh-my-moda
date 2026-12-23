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
