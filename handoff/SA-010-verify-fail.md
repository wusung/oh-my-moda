**失敗項目**：分支不存在

**真實輸出**：
找不到分支 SA-

**建議修正點**：請確認分支是否正確創建，或者任務是否已經被處理。

**分類：** 實作缺陷

## 重驗：批次 20261208-0835 合併（batch-merge.sh，2026-12-08 09:01:17）

**分類：** 實作缺陷
- 分支：SA-010-swe-1081
- 失敗：merge-guard：crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs 

> - crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs 
> - crates/ 淨刪除 8738 行（新增 6254）：oh-my-moda/crates/oh-my-moda-cli/tests/resume.rs(-744) oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs(-702) oh-my-moda/crates/oh-my-moda-cli/tests/permissions_noninteractive.rs(-534) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」
> GUARD FAIL SA-010-swe-1081 crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs 

## 重驗：批次 20261208-1409 合併（batch-merge.sh，2026-12-08 14:12:03）

**分類：** 實作缺陷
- 分支：SA-010-swe-1081
- 失敗：merge-guard：crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs 

> - crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs 
> - crates/ 淨刪除 8738 行（新增 6254）：oh-my-moda/crates/oh-my-moda-cli/tests/resume.rs(-744) oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs(-702) oh-my-moda/crates/oh-my-moda-cli/tests/permissions_noninteractive.rs(-534) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」
> GUARD FAIL SA-010-swe-1081 crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs 

## 重驗：批次 20261208-1409 合併（batch-merge.sh，2026-12-08 14:16:39）

**分類：** 實作缺陷
- 分支：SA-010-swe-1081
- 失敗：merge-guard：crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs 

> - crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs 
> - crates/ 淨刪除 8738 行（新增 6254）：oh-my-moda/crates/oh-my-moda-cli/tests/resume.rs(-744) oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs(-702) oh-my-moda/crates/oh-my-moda-cli/tests/permissions_noninteractive.rs(-534) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」
> GUARD FAIL SA-010-swe-1081 crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs 

## 重驗：批次 20261208-1409 合併（batch-merge.sh，2026-12-08 14:17:23）
**失敗項目：** merge-guard FAIL：crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs
**真實輸出：**
FAIL SA-010 merge-guard：crates/ 外的 .rs 有改動（不會被編譯）：oh-my-moda/oh-my-moda/main.rs oh-my-moda/oh-my-moda/oh-my-moda-skills/src/lib.rs
**建議修正點：** 請確認這些 .rs 檔案是否為誤放置的副本，應移至 crates/ 目錄下或刪除，以免干擾編譯。
**分類：** 實作缺陷

## 重驗：批次 20261208-1447 合併（batch-merge.sh，2026-12-08 14:51:41）

**分類：** 實作缺陷
- 分支：SA-010-swe-1081
- 失敗：merge-guard：crates/ 淨刪除 8738 行（新增 6254）：oh-my-moda/crates/oh-my-moda-cli/tests/resume.rs(-744) oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs(-702) oh-my-moda/crates/oh-my-moda-cli/tests/permissions_noninteractive.rs(-534) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」

> - crates/ 淨刪除 8738 行（新增 6254）：oh-my-moda/crates/oh-my-moda-cli/tests/resume.rs(-744) oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs(-702) oh-my-moda/crates/oh-my-moda-cli/tests/permissions_noninteractive.rs(-534) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」
> GUARD FAIL SA-010-swe-1081 crates/ 淨刪除 8738 行（新增 6254）：oh-my-moda/crates/oh-my-moda-cli/tests/resume.rs(-744) oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs(-702) oh-my-moda/crates/oh-my-moda-cli/tests/permissions_noninteractive.rs(-534) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」

## 重驗：批次 20261208-1515 合併（batch-merge.sh，2026-12-08 15:18:50）

**分類：** 實作缺陷
- 分支：SA-010-swe-1081
- 失敗：merge-guard：crates/ 淨刪除 6791 行（新增 6287）：oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs(-528) oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-490) oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs(-431) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」

> - crates/ 淨刪除 6791 行（新增 6287）：oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs(-528) oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-490) oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs(-431) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」
> GUARD FAIL SA-010-swe-1081 crates/ 淨刪除 6791 行（新增 6287）：oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs(-528) oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-490) oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs(-431) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」

## 重驗：批次 20261208-1515 合併（batch-merge.sh，2026-12-08 15:32:54）

**分類：** 實作缺陷
- 分支：SA-010-swe-1081
- 失敗：merge-guard：crates/ 淨刪除 6791 行（新增 6287）：oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs(-528) oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-490) oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs(-431) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」

> - crates/ 淨刪除 6791 行（新增 6287）：oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs(-528) oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-490) oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs(-431) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」
> GUARD FAIL SA-010-swe-1081 crates/ 淨刪除 6791 行（新增 6287）：oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs(-528) oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-490) oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs(-431) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」

## 重驗：批次 20261208-1515 合併（batch-merge.sh，2026-12-08 15:33:32）
**分類：** 實作缺陷
- 分支：SA-010-swe-1081
- 失敗：merge-guard：crates/ 淨刪除 6791 行（新增 6287）：oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs(-528) oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-490) oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs(-431) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>"

> - crates/ 淨刪除 6791 行（新增 6287）：oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs(-528) oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-490) oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs(-431) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>」
> GUARD FAIL SA-010-swe-1081 crates/ 淨刪除 6791 行（新增 6287）：oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs(-528) oh-my-moda/crates/oh-my-moda-cli/tests/claudemd_injection.rs(-490) oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs(-431) ——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在合併單寫「**大量刪除：** <理由>”
