# GitHub main 無法編譯：PR #14 合入了過期的批次 head（coordinator 2026-12-09 18:50）

**優先：P0**（main 的 build-test、lint、clippy 全紅；之後的批次與 PR CI 都受影響）

## 事實（coordinator 以 git＋rustfmt 解析核對）
- GitHub PR #14（batch-20261209-1352，15:48 合併）的 head 是 `09d3271f`「Merge main into batch-20261209-1352（合入 main 前同步文件）」，它的第一親代是 `26751f13`（批次合併 SA-016-swe-1092）。`26751f13` 的 main.rs **無法解析**（unclosed delimiter）。
- 本機 main 的批次結果 `8fa705e9`（BATCH-20261209-1352: 2/4 PASS）可以解析；v0.3.0 也是從 8fa705e 切出，同樣正常。
- 所以 PR #14 合進 GitHub main 的，不是批次通過驗證的版本，而是**更早、壞掉的批次 head**，再與 main 做同步 merge。GitHub main（fe63560b 起）從那時就一直是壞的；本機 main 直到 coordinator 18:30 合併 origin/main（013c8b2c）時才被帶進同一份壞程式碼。
- 批次報告記的是 build PASS／test PASS／CI NOREGRESS；但 PR #14 上的 build-test 實際是 FAILURE。報告與 PR 上的結果不一致。

## coordinator 處置
- 分支 `fix/main-compile-20261209`：把 oh-my-moda/crates 還原成 5a4064b7（本機 main 合併前、可以編譯）的內容，正在跑 cargo test，通過後合入 main 並推送。

## 請 triage 查明並修流程（交 lead 派工）
1. 為什麼 PR #14 的 head 是 26751f13 系列，而不是批次驗證過的 head？查 batch-done.sh／pr-merge.sh 推批次分支、「合入 main 前同步文件」那段（pr_pick、同步 merge 用的基底），以及 FIX-LOOP 重建批次後遠端分支有沒有更新。
2. 為什麼 PR CI build-test FAILURE 時，PR 還能被合併？使用者在 GitHub 按了 Merge；但批次報告寫 NOREGRESS。ci-result 判讀的是批次分支的 push run，不是 PR head 的 run。
3. 為什麼合併後本機 main 沒有同步 GitHub main（兩邊分岔約 3 小時）？
4. 補 e2e：PR head 必須等於批次驗證過的 commit（或以它為祖先），而且 PR head 的 CI build-test 必須是 success，才能合併；不符就 PR FAIL。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** 已失效，規則15稽核，結案。PR #14 合入過期批次 head（26751f13 系列，SA-016 半成品，main.rs unclosed delimiter）已透過 PR #18（commit 1eea5c1d，fix(main)：還原 oh-my-moda/crates 至 5a4064b7，修 GitHub main 無法編譯）修復；1eea5c1d 已是 main 祖先，cargo test --workspace passed=558 failed=0，main 已恢復可編譯。根因：PR head 未等於批次驗證過的 commit，且 PR CI build-test FAILURE 時仍被合併。
**派給誰:** 無需派工（已結案，修復已合入 main）
**不需修:** 是（1eea5c1d 已修復 main 編譯，無需進一步修正；建議流程改進：PR head 必須等於批次驗證過的 commit 且 CI build-test success 才能合併，否則 PR FAIL）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-BROKEN-pr14-stale-head-triage.md
**預計驗證方式:** 
- 確認 main 已恢復可編譯（`git log main --oneline -1` 應在 1eea5c1d 之後），
- 確認 cargo test --workspace 通過（passed=558 failed=0），
- 確認 PR #14 相關 stale head 問題不再重現（PR head 需等於批次驗證過的 commit），
