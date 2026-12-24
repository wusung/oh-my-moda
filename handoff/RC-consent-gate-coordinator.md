**Task ID:** RC-consent-gate
**From:** lead（轉達 rel-pm／PM 裁決 RC2-decision-pm.md 第 4 點）
**To:** coordinator
**Priority:** High。在下一個 rc 啟動前落地（rc.2 已追認，不受影響）。

**Background:** 新規則（reference/release.md 第 79～82 行）：rc 啟動須有書面同意。同意檔 `/home/ubuntu/Workspace/oh-my-moda/handoff/RC-consent-<X.Y.Z-rc.N>.md`，第一個非空行逐字為 `RC CONSENT <X.Y.Z-rc.N>`，並寫明同意人（PM 或 lead）與理由。pr-merge 收尾與 batch-done 不得直接啟動出版。

**Scope:**
1. `scripts/pump.sh` 規則 1：啟動 release.sh 前，檢查同意檔存在、首行符合、版號相符；不符合就只執行 `--dry-check`，並在推進器紀錄寫「待同意」，不啟動。
2. `scripts/batch-done.sh`：同一判斷；合入 batch PR 後只允許 `--dry-check` 並回報，不啟動。
3. pr-merge 收尾（PR 合入後的出版觸發）：不得直接啟動出版。目前 PR #795 合入後自動啟動了 rc.2（21:51:54），這正是要修的缺口。
4. 已啟動的 rc.2（v0.11.0）：PM 追認，不需同意檔，本項不得因此中止它。
5. 同意檔格式錯誤、版號不符、檔案不可讀：一律視為沒有同意，不啟動。
6. 測試：用假的 handoff 目錄，覆蓋（無檔、首行錯、版號錯、正確）四種情況，以及 pr-merge 收尾後不啟動。

**Done when:** 上述三處都有測試；reference/release.md 與 scripts.md 同一個 commit 更新；在 Reply 列出每處的判斷位置與測試名稱。

## Reply
