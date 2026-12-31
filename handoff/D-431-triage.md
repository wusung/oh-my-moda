**Task ID:** D-431
**From:** lead　**To:** triage

# 核對 D-431 的前提並寫派工單

1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/tool/sandbox/policy.rs` 的 `EXISTING` 與 `protected()`。讀碼看來，可寫根目錄內**已存在**的 `.bashrc`、`.bash_profile`、`.profile`、`.zshrc`、`.zprofile` 已經唯讀；backlog 寫的「可改」可能只在檔案不存在、或清單沒列的檔（`.zshenv`、`.zlogin`、`.bash_login`、`~/.config/fish/config.fish` 等）成立。sa 的實測對象是 CC，不是 ommd。
2. 在 bwrap 與隔離 HOME 內，以部署版 ommd 實測：已存在、不存在、改名覆蓋，各一次，附對照（家目錄一般檔可寫）。不讀寫真實家目錄。腳本與輸出存 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/architecture/D-431/`。
3. 依結果寫派工單（同目錄，檔名 `D-431-lead.md`），並把實際範圍告知 pm。要回答：
   - 不存在的檔用哪種佔位，命令結束後如何清除；佔位期間使用者另開 shell 會不會讀到內容而出錯（現有 JSON 佔位不適合 shell 啟動檔）。
   - `allowWrite` 明確列出該檔時放行的判斷位置；目錄涵蓋不算明確列出。
   - 專案工作目錄內的同名檔是否照舊，不因此多出佔位檔。
4. 前置：D-429 合入（同一個函式）。

## Reply

### triage（2027-01-01）：完成

派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-431-lead.md`。前提部分不成立：既有的 5 個啟動檔已唯讀；缺口是它們不存在時可建立，另 4 個檔完全未保護。已通知 lead、pm。
