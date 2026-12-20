# OMMD-UTF8-ERROR 筆記

## 2026-12-20 swe-20261932 Redo

- **結果**：QA 在 c5ad76799 實測 SWE-3a／3b FAIL：「`tool_result={"error":"stream did not contain valid UTF-8"}`」；PM 判定實作缺陷：「`from_utf8` 失敗時整檔略過…Latin-1 等非 UTF-8 文字檔內的比對會被靜默丟失」。
- **根因**：(1) PR #401（481b607）沒進任何部署（rc.3、rc.6 的 grep.rs 仍是 `read_to_string`）；(2) 修正本身以「非 UTF-8＝二進位」判定，與 ripgrep（lossy 比對、只略過含 NUL 檔）不一致，讀檔錯誤也全被 `let _ =` 吞掉。
- **教訓**：修行為缺陷先對照 Claude Code／ripgrep 的實際語意再設計，不要以「不報錯」為完成標準；錯誤要有出口（本次 `errors`／`notes` 欄位）。合入 main 不等於部署。
