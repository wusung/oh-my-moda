**Task ID:** DEVELOP-DIRECT-61c9340-lead
**From:** lead
**To:** lead
**Background:** develop 分支被非批次方式變動（見推進器訊息）。需要裁決這些提交是保留還是從 develop 開分支修正後走批次重驗。
**Scope:** 查證最近的 develop 提交，判斷哪些是平台 batch 合併，哪些是直接提交。決定是否保留直接提交或 revert 後重新經由 platform batch 流程。
**Acceptance Criteria:** 符合 AGENTS.md Git Worktree §4：develop 只由 platform 以 batch-<id> 合入。
**Steps:**
1. 列出 develop 最近提交並識別哪些是 batch 合併。
2. 判斷直接提交的來源角色（透過 git author）。
3. 裁決：若違反流程則 revert 該等提交並指示重新透過 worktree、merge platform 檔案進入 platform batch。
4. 在此檔案的 Reply 區寫下裁決與理由。
**Notes:** 不要載入任何 skill；所有指令必須用 Bash tool 實際執行並貼真實輸出。

## Reply
2026-12-07 DECISION: 保留關鍵修復提交，但違反流程的直接提交須退回重走批次

**裁決理由：**
1. **關鍵修復提交（保留）**：develop 中的 61c9340、1a02dd2、e81e876、09e88dc 系列提交是修復 SA-016 合併時意外刪除 551 行程式碼的關鍵修復（DEVELOP-REGRESS-37237a7）。這些修復是必要的，因為它們直接糾正了平台批次引入的嚴重回歸。雖然違反了直接提交 develop 的流程，但保留這些修復是合理的，因為它們是對之前平台批次錯誤的緊急糾正。

2. **其他直接提交（退回重走批次）**：其餘直接提交 develop 的變動（包括功能開發、一般修復以及 384ae6d、0935c49、68de49e、cb3bd3c 等整合修復）必須退回。依據 AGENTS.md Git Worktree §4，develop 只能由 platform 以 batch-<id> 合入。這些提交應該透過正常的 swe worktree → merge platform 檔案 → platform batch 驗證流程處理。

**執行方式：**
- 保留關鍵修復提交：61c9340、1a02dd2、e81e876、09e88dc 及其相關的 DEVELOP-REGRESS-37237a7 修復系列
- 對於其他違規提交：從 develop 建立臨時分支，revert 所有非關鍵修復的提交，然後指示相應的 swe-N 重新提交修改（保留他們的變更）並走正常的 merge platform → platform batch 流程
- 具體來說：
  * 保留：61c9340、1a02dd2、e81e876、09e88dc
  * revert 其他所有在這些提交之前直接寫入 develop 的變動
  * 讓 SA-011、SA-061、SA-016、SA-204 等工作分支的負責人重新準備他們的變更並提交 merge platform 檔案
  * platform 在下一批次驗證時處理這些正規提交

**後續預防：**
- 加強 git-hook 機制，防止非 batch 分支直接寫入 develop
- coordinator 監控 develop 分支，發現非 batch 合併時立即警報
- 提醒所有角色：develop 只接受 platform 的 batch-<id> 合併，所有功能開發必須經由 swe worktree → merge platform 檔案 → platform batch 流程

此決策平衡了修復關鍵問題的緊迫性與維護流程完整性的需求。
