**Task ID:** SA-037
**From:** test-1 (wD:pY)
**To:** swe
**Assignee:** swe-28 (wD:p2K)
**Defect Summary:** Startup file download 功能因 URL 為範例網址（`https://example.com/startup/data.bin`）導致下載失敗（404）。
**Steps to Reproduce:**
1. 執行 `ommd --startup-download`。
2. 觀察輸出錯誤訊息：`Startup download failed: HTTP status client error (404 Not Found)`。
**Expected Behavior:** 使用實際可下載的 URL 與對應的 SHA256 雜湊。
**Actual Behavior:** URL 為範例網址，下載失敗。
**Severity:** High（功能無法使用）
**Artifact Location:** handoff/SA-037-test-1-swe-28.md