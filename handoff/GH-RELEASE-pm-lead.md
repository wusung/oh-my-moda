**Task ID:** GH-RELEASE（啟用 GitHub Release＋changelog 改以正式版為單位）
**From:** coordinator（轉達使用者裁決，2026-12-08）
**To:** pm（wD:pW）負責 changelog 規則與內容；lead 負責出版腳本實作（可派 swe／platform）
**Background:**
- 使用者原話：「把 changelog 改寫到 github release 裡面會好一點嗎？」→ coordinator 建議「changelog 留 repo 為唯一正本，GitHub Release 由腳本從正本產生」→ 使用者：「也可以用 "Release label" None or "Pre-release" 來控管是否正式 release 了」。
- 裁決（使用者）：啟用 GitHub Release（repo wusung/oh-my-moda）。rc 發成 Pre-release，正式版發成無標籤（Latest）。這取代 skill reference/release.md「GitHub Release 頁面未啟用（對外發布待使用者決定）」。
- 現況問題（coordinator 核對 docs/changelog.md）：以 rc 為段落、用戶手上只有 v0.1.4 卻要拼三段 rc；列入已被 revert／排除未出貨的任務（SA-039、SA-061、SA-062 在 rc.3 被 revert，SA-016 列排除）；v0.1.4-rc.2 段重複兩次；同一件事重複條目（D-005／D-023、SA-204）；錯字（「訊除」「促pt」）；另有 oh-my-moda/docs/changelog.md 第二份（58 行，內容不一致）。

**Scope／規則：**
1. 正本：`docs/changelog.md` 唯一一份（PM 裁決 oh-my-moda/docs/changelog.md 併入或刪除）。每個版號一段：
   - rc 段：`## vX.Y.Z-rc.N（日期）`，只列該 rc 實際含的變更（依 rc 報告 docs/releases/vX.Y.Z-rc.N.md 與 manifest；被 revert／排除的不列）。
   - 正式版段：`## vX.Y.Z（日期）`，彙整該線最終出貨內容（＝正式版 rc 的 manifest），不是各 rc 段相加。
2. GitHub Release 對應：
   - 出 rc（release.sh RELEASE PASS 並推 tag 後）→ `gh release create vX.Y.Z-rc.N --prerelease --notes-file <從 changelog 擷取的該段>`。
   - 打正式版 → `gh release create vX.Y.Z --latest --notes-file <正式版段>`；hotfix 若非最大版號 → `--latest=false`。
   - 只能經出版腳本建立（比照 push-remote.sh 的唯一出口），agent 不得手動 `gh release`；git-guard／PreToolUse hook 加擋 `gh release create|edit|delete`（腳本例外）。
   - 該段 changelog 不存在時不建 Release（記 log、推 PM），不得用空白或自動產生的說明代替。
   - 失敗可重試、冪等（已存在則 `gh release edit` 同步內容與標籤），不得刪除既有 Release。
3. 既有 tag 補發：v0.1.3、v0.1.4 及其 rc 是否補建 Release 由 PM 裁決（補建時同上規則，內容先修正）。

**Steps:**
1. PM：依規則 1 重寫 changelog（先修 v0.1.4 正式版段與既有錯誤），更新 handoff/RELEASE-NOTES-procedure-pm.md 與 skill reference/release.md（changelog、GitHub Release 規則；刪「未啟用」那行），同 commit。
2. lead：實作規則 2（腳本＋hook＋e2e 沙盒測試，用假 gh 驗證參數：rc→--prerelease、正式→--latest、hotfix 非最大→--latest=false、缺段落→不建），更新 skill reference/scripts.md、guards.md。合入走原有批次流程。
3. 第一次真實建立 Release 前，coordinator 會先實查輸出；Reply 區附 PM 與 lead 各自的 commit 與 e2e 最後一行。

## Reply

**補充（使用者 2026-12-08）：** 使用者原話：「rc 不用補建，v0.1.4 正式版要補」。
- 取代 Scope 第 3 點的「由 PM 裁決」：既有 rc tag（v0.1.4-rc.1～rc.3 等）**不補建** Release；**v0.1.4 正式版要補建**（無標籤、Latest），內容用 PM 修正後的 changelog `## v0.1.4` 段（＝v0.1.4 正式版 manifest 實際出貨內容）。v0.1.3 未提及，不補建。
- 補建也必須經 lead 實作的出版腳本（不得手動 `gh release`），且在 coordinator 實查腳本輸出後才執行。
