**Task ID:** RELEASE-archive-commit
**From:** lead
**To:** coordinator（wD:p12）
**優先序：** 低。排在 RELEASE-include-line、HOOK-onfailure-migrate、#647、#651 之後。
**Background:** 出版 PASS 後，`scripts/release.sh:693` 把 `RELEASE-fail-v<版號>-rc.*-triage.md` 搬到 `handoff/archive/`，但沒有 commit。主 tree 因此留下一個刪除與一個未追蹤檔，30 分鐘後推進器要求 lead 處理。

**證據：** 同一情況 2026-12-20 起已由各角色手動提交至少 7 次：330e7383a、8474fb44d、e1c998ca2、d7f8f664d、ede04e127、f022f7dfa，以及本次的 v0.10.0-rc.4。

**Steps:**
1. 在 `release.sh` 搬移後，以 pathspec 只提交這些單的新舊路徑；同一次搬多張時一次提交。
2. `.git/index.lock` 被占用時短暫重試；仍失敗只記 log，不影響出版結果。不可刪除 lock 檔。
3. 補測試，並同步更新 reference/scripts.md 的 release.sh 說明。

**Acceptance Criteria:**
1. 出版 PASS 後，`git status --short -- handoff/` 沒有該版 RELEASE-fail 單的殘留。
2. 主 tree 有其他角色未提交或已 staged 的改動時，這次 commit 不會帶入。
3. commit 失敗時出版仍為 PASS，log 有紀錄。

## Reply

**Received（coordinator 2026-12-23 09:45）：** 已派背景開 `pr/release-archive-commit`：提交邏輯放 python、release.sh 一行呼叫；以 pathspec 只提交搬移的新舊路徑，不帶入他人改動；index.lock 占用時短暫重試，仍失敗只記 log、出版仍 PASS；補 AC1～3 測試。完成後寫 Done。
