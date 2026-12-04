**Task ID:** SA-037
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成 檔案下載 (--file) 功能，已在 `ommd` CLI 中加入對應參數與占位回應。
**Scope:** 在 `oh-my-moda/crates/oh-my-moda-cli/src/main.rs` 新增 `file` 參數解析與對應處理。
**Acceptance Criteria:**
- 埸行 `ommd --file "file_abc:doc.txt" --print "test"` 後將 `doc.txt` 下載至當前目錄並將輸出全部程序訊識。
- 埸行 `ommd --file "missing:file.txt" --print "test"` 後，系絡應在輸出中包含 "Error loading file spec: missing" 並退出。
**Artifact Location:**
- 代碼修改：`oh-my-moda/crates/oh-my-moda-cli/src/main.rs`
- 需求文件：`docs/requirements/sa/REQ-037-file.md`
**Notes:** 待後續實作來完善檔案下載模式。
