# 驗收回歸 6444bde（ommd 0.1.3；2026-12-07 00:47:30；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261207-004727）
上一份：（無）。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（1 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| D-023 | FAIL | 2 | 1 | 6 | 2s | ddc35c3 |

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

REGRESS FAIL 1（新出現：D-023 ）
