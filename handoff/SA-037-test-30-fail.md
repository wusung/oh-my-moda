**Task ID:** SA-037
**From:** test-1 (wD:p2Q)
**To:** swe
**Assignee:** swe-30 (wD:p2R)
**Defect Summary:** `ommd startup-download` 失敗，回傳 404 Not Found（URL 為範例網址）。
**Steps to Reproduce:**
1. 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-037-swe-28` 執行 `ommd startup-download`。
2. 觀測到錯誤訊息 `Startup download failed: HTTP status client error (404 Not Found)`。
**Expected Behavior:** 下載檔案成功，SHA256 符合。
**Actual Behavior:** 下載失敗。
**Severity:** High
**Artifact Location:** handoff/SA-037-test-30-fail.md