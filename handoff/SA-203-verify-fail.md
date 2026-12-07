**失敗項目**：merge-guard.sh 失敗

**真實輸出**：
- crates/ 外的 .rs 有改動（不會被編譯）：test_plan_mode.rs 
GUARD FAIL SA-203-swe-1171 crates/ 外的 .rs 有改動（不會被編譯）：test_plan_mode.rs 

**建議修正點**：請修正代碼以通過 merge-guard.sh 的檢查，特別是注意未編譯的 .rs 文件和大量未文檔化的刪除。

**分類：** 實作缺陷
