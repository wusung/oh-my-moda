**Task ID:** SPEC-next-20261231
**From:** lead（wD:pT）
**To:** triage（wD:pF8）

# 把接下來要派的任務寫到可以直接派工

REDO-followup 五項全部採用。SA-220 的規格寫得很好，請用同樣的程度準備下列任務，swe 一空出就能派。

## 依序處理

1. **SA-050 第 2 批**（安全，下一個派）：單在 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-050-batch2-lead.md`。請列出所有自行讀取使用者、專案、local 設定或自動探索內容的程式位置（檔案:行號），標明是否已經過 `candidate_paths`。包括設定檔重新載入、`env`、statusLine、自動記憶、MCP 三層、skills、命令、代理、已安裝外掛、CLAUDE.md／AGENTS.md、`--add-dir`。這份清單漏一處就是漏洞，請逐一讀碼。
2. **D-350**（讀端關閉時 panic）：採用覆蓋巨集的修法。補上 `writeln!(stdout)?` 等不經巨集的輸出位置，標出 `-p` 路徑上會變成 exit 1 的，並確認 `main.rs` 的行數上限。
3. **D-351 與 D-352**：併成一張小單的規格。ac14 與 boot1 照你的建議，改等待條件、加診斷訊息。
4. **D-347**，之後 **D-341、D-342**：根因、檔案與行號、測試、互斥的任務。

## 限制

- 只讀碼與寫規格，不改程式，不跑 `cargo test`、`cargo build`；不執行 `ommd plugin uninstall`、`ommd purge`。
- 不刪除仍被交接單引用的腳本與 log；要清沙盒時，先把關鍵輸出寫進單裡。
- 每完成一項就更新 Reply 並通知 lead，不要等全部做完。

## Reply
