# 驗收回歸 307bc6d（ommd 0.1.4-rc.2；2026-12-07 09:01:22；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261207-090114）
上一份：oh-my-moda/docs/bootstrap/regress-6444bde.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（6 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| D-023 | FAIL | 2 | 1 | 6 | 2s | ddc35c3 |
| SA-013 | PASS | 4 | 0 | 1 | 1s | 2f4f76d |
| SA-018 | FAIL | 1 | 1 | 3 | 0s | dde2bac |
| SA-200 | FAIL | 2 | 1 | 6 | 3s | 373009e |
| SA-203 | FAIL | 0 | 3 | 6 | 0s | 5d0c67d |
| SA-210 | FAIL | 0 | 5 | 5 | 2s | 2900371 |

## 失敗明細
### D-023（FAIL，exit 1）
```
DEBUG OUTPUT FOR AC-200-01:
go
/exit
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
FAIL 1 未符合 AC-200-01 要求：未找到 ● Bash( 標頭或包含 Manual 模式
go
/exit
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
SKIP 2 需要建立 >10 行輸出條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 3 需要建立錯誤條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 4 需要時間相關測試，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 5 需要兩個工具呼叫條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 6 --print 輸出無 ●、⎿ 或 ANSI 轉義字元
SKIP 7 需要模型端點正常運作，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 8 由 platform 負責的編譯測試
PASS 9 非 TTY 輸出無 ●、⎿ 或 spinner 清除字元
```
（D-023 尚未驗收通過，不擋正式版）
### SA-018（FAIL，exit 1）
```
SKIP 1 --verbose 旗幟被接受但未見額外輸出（可能需要特定條件觸發或實作中）
Normal and verbose output identical (length: 230)
SKIP 2 --verbose 在互動模式中的額外診斷資訊不易察覺，但未見錯誤
Verbose interactive output (first 10 lines):
go
/exit
0.1.4-rc.2
Type /help for available commands.
Suggestions:
  1. /help
  2. /exit
  3. /clear
  4. /config
  5. What is the status of my task?
PASS 3 在幫助中找到顯示verbose狀態的相關說明
FAIL 4 --verbose 模式下，ommd 無預期回應
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
SKIP 5 非verbose和verbose模式輸出完全相同（可能verbose實作中或需要特定觸發條件）
Both outputs identical (length: 230)
```
（SA-018 尚未驗收通過，不擋正式版）
### SA-200（FAIL，exit 1）
```
DEBUG OUTPUT FOR AC-200-01:
go
/exit
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
FAIL 1 未符合 AC-200-01 要求：未找到 ● Bash( 標頭或包含 Manual 模式
go
/exit
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
SKIP 2 需要建立 >10 行輸出條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 3 需要建立錯誤條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 4 需要時間相關測試，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 5 需要兩個工具呼叫條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 6 --print 輸出無 ●、⎿ 或 ANSI 轉義字元
SKIP 7 需要模型端點正常運作，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 8 由 platform 負責的編譯測試
PASS 9 非 TTY 輸出無 ●、⎿ 或 spinner 清除字元
```
（SA-200 尚未驗收通過，不擋正式版）
### SA-203（FAIL，exit 1）
```
SKIP 1 --permission-mode flag not found in help (expected: feature not implemented)
FAIL 2 /plan command not found in help
SKIP 3 需要互動測試和模型參與，原始碼證據：見實作狀態
FAIL 4 ExitPlanMode 工具不存在於幫助中（預期：功能未實作）
SKIP 5 需要 plan mode 活動和 plansDirectory 設置，原始碼證據：見實作狀態
FAIL 6 --permission-mode flag not recognised or plan value not supported
error: unexpected argument '--permission-mode' found

  tip: a similar argument exists: '--permission-prompts'

Usage: ommd --permission-prompts <TARGET> [PROMPT]...
SKIP 7 幫助中未找到 Shift+Tab 相關說明（可能因功能未實作）
SKIP 8 docs/usage.md 不存在
SKIP 9 由 platform 負責的回歸測試
```
（SA-203 尚未驗收通過，不擋正式版）
### SA-210（FAIL，exit 1）
```
SKIP 7 建議清單行為需要特定觸發條件，原始碼證據：見 REQ-046/REQ-198
SKIP 8 對話區捲動行為難以在黑盒測試中驗證，需要視覺檢查或原始碼證據
DEBUG OUTPUT FOR AC-207-09:
  6. Show me the recent changes
[32m> [0mommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
Suggestions:
  1. /help
  2. /exit
  3. /clear
  4. /config
  5. What is the status of my task?
  6. Show me the recent changes
[32m> [0mGoodbye!
FAIL 9 提示符或使用者輸入顯示異常
  3. /clear
  4. /config
  5. What is the status of my task?
  6. Show me the recent changes
[32m> [0mGoodbye!
SKIP 10 由 platform 負責的編譯測試
```
（SA-210 尚未驗收通過，不擋正式版）

REGRESS FAIL 5（新出現：無）
