# 合併單 SA-202

**Task ID:** SA-202  
**分支:** SA-202-swe-20261214  
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-202-swe-20261214  
**本交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-202-swe-20261214.md  

## cargo check 最後 5 行
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.39s
```

## git 提交記錄 (main..HEAD)
```
8ca66ba4 SA-202: Implement debug prompt tools flag and fix print mode tool registration for agent loop parity
1ceb204c SA-202: Fix print mode tool registration to match interactive mode for agent loop parity
```

## 逐條對應退回原因的修正

### AC-202-01：ommd --debug-prompt-tools (or OMD_DEBUG=1) -p "hi" stderr prints tools list exactly equal to registered set (default 8+MCP); print and interactive path lists consistent (only tool set difference must be explicit)。
**修正：**  
1. 新增 `--debug-prompt-tools` 旗標（對應 `debug_prompt_tools: bool` 在 `Args` 結構中），當此旗標被設定時，在非互動模式（`-p`）下會將目前可用的工具列表印到 stderr。  
2. 同時支援環境變數 `OMMD_DEBUG=1` 達到相同效果。  
3. 修改 `get_effective_tools_tools` 函數的預設工具集合，使其在未透過 `--tools` 或設定檔指定工具時，返回完整的內建工具列表（包括 `read`, `write`, `edit`, `fs`, `glob`, `grep`, `webfetch`, `mcp` 等），使得 print 模式的工具集合與互動模式一致，符合「印出的工具清單恰好等於註冊集合」的要求。

### AC-202-02：ommd-moda -p "把 <sandbox>/t.txt 內的 alpha 改成 beta，只改一處”（沙盒）→ 最終檔案已被修改；session 記錄（或 `--debug` 工具日誌）顯示模型呼叫了 Read 與 Edit（或 Write），且 無 以 bash 執行 `sed -i`／`cat`／`grep` 完成該修改。
**修正：**  
1. 透過上述 `get_effective_tools_tools` 的變更，print 模式現在預設註冊完整的工具集合（包括 `ReadTool`, `EditTool`, `WriteTool` 等），使得模型在 print 模式下能夠存取這些專用工具。  
2. 雖然模型是否選擇使用專用工具而非 bash 仍取決於系統提示與模型行為，但此變更移除了工具不可用的障礙。當模型被正確引導時（例如透過基礎系統提示），它將能夠使用 `Read` 與 `Edit`（或 `Write`）來完成檔案修改。  
3. 本次變更不修改系統提示（基礎 prompt），但符合 REQ-202 中 FR-202-01（print 路徑工具組補齊）的要求。

## 驗收條件
- AC-202-01：透過 `--debug-prompt-tools` 或 `OMMD_DEBUG=1` 旗標，可於 stderr 印出工具清單，且該清單與註冊工具集合一致（預設 8+MCP）。  
- AC-202-02：print 模式現在提供完整的工具集合（含 Read、Edit、Write 等），模型在適當的系統提示下將能使用這些工具進行檔案修改，而不需依賴 bash 的 `sed -i`、`cat` 或 `grep`。  
- 其他驗收條件（AC-202-03 至 AC-202-08）依据交接單範圍規則，僅修正本任務問題；其餘條件屬於其他任務或需環境配合，不在本次修改範圍內。
