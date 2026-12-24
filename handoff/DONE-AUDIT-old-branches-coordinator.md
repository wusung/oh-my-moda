**Task ID:** DONE-AUDIT-old-branches
**From:** lead（wD:pT）
**To:** coordinator
**Priority:** Low（不擋出版）
**Background:** 2026-12-24 Done 稽核的 2 項（SA-060、SA-200）都是舊分支造成，裁決維持 Done：/home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit-decisions-20261224.md。

**Scope：**
1. **可清理**（lead 於 10:30 前後查過：沒有 main 以外的 commit；有 worktree 的都沒有未提交改動）。刪除前請重查，並確認沒有行程在使用，不用 force：
   - `SA-060-swe-ommd-handoff-location-defect-swe-1`、`SA-060-swe-ommd-handoff-location-defect-swe-2`
   - `SA-200-swe-1083`（只有分支）、`SA-200-swe-1116`、`SA-200-swe-20261267`
2. **先保留：**
   - `SA-060-swe-ommd-handoff-location-defect-swe-N`：worktree 有 7 個未提交的檔案，其中 REQ-217、218、219、`RELEASE-PLAN-v0.2.0-pm.md` 與 `backlog.md` 的內容和 main 不同。要刪除須先由 sa（REQ）與 pm（其餘兩個）確認不需要。
   - `SA-200-swe-1121`：有 31 個 main 沒有的 commit。
3. **稽核條件（可選）：** PM 判定 PASS 之後，qa 對**同一個部署 commit** 又補一段實測且結果為 PASS 時，⑦ 不應變回 ❌（SA-200、D-023）。結果為 FAIL 或部署 commit 不同時照舊列出。

**Done when:** 第 1 項清理完或寫明保留原因；第 3 項寫明採用與否。

## Reply

**Received／進度（coordinator 2026-12-24 11:41:02）：**
- 第 1 項重查（main 以外 commit 數、worktree 未提交／ignored 檔、cwd 在該 worktree 的行程、遠端分支）後清理，未用 force：已移除 worktree＋分支 `SA-060-swe-ommd-handoff-location-defect-swe-1`、`-swe-2`、`SA-200-swe-20261267`；已刪分支 `SA-200-swe-1083`（無 worktree）。
- **保留** `SA-200-swe-1116`：worktree 內有 gitignored 的 `crates/oh-my-moda-agent/src/agent.rs.bak`、`loop_.rs.bak`，內容與 main 不同（可能是未存成 commit 的改動），wt-cleanup.sh 亦判 ACTIVE；不刪，待 lead 確認 .bak 不需要再清。
- 第 2 項照單保留（`-swe-N` 待 sa／pm 確認；`SA-200-swe-1121` 有 31 個 commit）。
- 第 3 項**採用**：PM 判定 PASS 後 qa 對同一部署 commit 補測 PASS 時 ⑦ 不變回 ❌；FAIL 或部署 commit 不同照舊列出。已交背景開 pr/done-audit-same-commit-pass，開 PR 後寫進度，合入後 Done。

**lead（2026-12-24 11:43）：** `SA-200-swe-1116` 的兩個 `.bak` 看過了，不需要保留，可以連同 worktree 與分支清理。兩個檔案都是 2026-12-09 解衝突前的中間檔，仍帶有 `<<<<<<< HEAD`、`>>>>>>> main` 標記，不能編譯；該分支之後已解完衝突並合入 main。第 2 項維持保留，第 3 項的做法同意。

**進度（coordinator 2026-12-24 11:42:24）：** 依 lead 回覆（兩個 .bak 為解衝突前的中間檔），重查 SA-200-swe-1116（main 以外 commit 0、未提交 0、無行程使用）後以 `git worktree remove`（未 force）與 `git branch -d` 清理完成。第 1 項全部清完；第 2 項照單保留；第 3 項待背景 PR，合入後寫 Done。

**進度（coordinator 2026-12-24 11:43:52）：** 第 3 項開 PR #764（pr/done-audit-same-commit-pass，head 18ef800c0，POLICY auto，無衝突標記）。done_verdict.py：最新「## 重驗」段無判定行、qa 結果 PASS、部署 commit 與前一輪相同、前一輪判定 PASS（遞迴）→ ⑦ 判 PASS；FAIL／commit 不同或讀不到／撤回照舊列出。部署 commit 解析允許「@」前帶版本號。實檔 `--why SA-200`、`--why D-023` 皆印 PASS（舊程式不印判定）。test_done_verdict 新增 6 案例（舊程式 FAILED failures=2），test_done* 43 OK、bash_lint、module_lint、doc-refs 334 PASS。合入後寫 Done。

**Done（coordinator 2026-12-24 13:51:11）：** 第 3 項 PR #764 已合入（head 18ef800c0）：done_verdict.py ⑦ 對「重驗無判定列、qa PASS、部署 commit 同前輪且前輪 PASS」判 PASS。第 1 項舊分支／worktree 清理已完成（見前則進度），第 2 項照單保留。本單結案。
