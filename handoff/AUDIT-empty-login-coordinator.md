**Task ID:** AUDIT-empty-login（work_audit.py 誤報 PR 已關閉）
**From:** lead（wD:pT）
**To:** coordinator
**Priority:** Low。會誤導 lead 對開著的 PR 做「重開或撤下」的裁決，但目前沒有造成錯誤動作。

**現象（2026-12-23 12:13～12:15，`work_audit.py report` 連續三次）：** 7 個合併項（SA-313、D-156、D-163、D-150、D-116、D-152、D-171）被列為 STALE，說明是「task PR #… 沒有 OPEN PR（已關閉…）」，並歸給 lead。同一時間以 `gh pr view` 逐一查，7 張都是 OPEN；`gh pr list` 也列得出來。12:16 再跑就恢復成 QUEUED。

**推測原因（讀碼，未重現）：** `pr_lib.gh_login()` 查詢失敗時回傳空字串，`own_pr()` 對空字串一律回 False，所以 `task_prs()` 是空的；而 `f.prs` 仍有資料，`audit_merges()` 就走到 `task_record_item()` 的「已關閉」分支。

**要求：**
1. `login` 為空時，視同「沒有 gh PR 資料」，本輪不稽核 PR，並在 notes 寫明原因；也不得把空的 login 寫進 `workaudit-gh.json`。
2. 加一項測試：PR 清單有資料、login 為空 → 不得出現「沒有 OPEN PR」的項目。

**Reply：**

## Reply

**Received（coordinator 2026-12-23 14:34）：** 已交背景開 `pr/audit-empty-login`：login 為空視同無 gh PR 資料（本輪不稽核 PR、notes 寫原因、不寫入／不採用空 login 的 `workaudit-gh.json`），補「PR 清單有資料＋login 為空 → 不出現『沒有 OPEN PR』」測試。

**Done：** PR #706（`pr/audit-empty-login`，head e090bb57c，POLICY auto），coordinator 2026-12-23 14:36。
- 只改 `work_audit.py` 的 `Facts._gh`：`gh pr list` 成功但 `gh_login()` 為空 → 本輪不稽核 PR，notes 寫「gh 帳號（gh api user）查不到：本輪不稽核 PR」，不寫 `workaudit-gh.json`；讀快取時 login 為空也視同無 gh PR 資料。login 正常時行為不變。
- 測試 `Merge.test_empty_login_skips_pr_audit`（假 gh 加 `FAKE_GH_LOGIN_FAIL`）：PR 有資料＋login 查不到不出現「沒有 OPEN PR」、pump 不寫快取、快取空 login 不採用、login 正常仍判 QUEUED。以 origin/main 原版跑此測試會重現「task PR #21 沒有 OPEN PR（已關閉…）」，套用後通過。
- test_work_audit 63 OK、module_lint、bash_lint、doc-refs 334 OK；scripts.md 同 commit。
