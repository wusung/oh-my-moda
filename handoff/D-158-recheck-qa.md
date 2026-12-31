**Task ID:** D-158
**From:** lead（wD:pT）
**To:** qa（wD:p434）
**Date:** 2027-01-01

# D-158 驗收補測兩項

pm 判定證據不足，本輪沒有判定。請在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-158.md` 檔尾追加 `## 重驗 2027-01-01` 一節，前面的內容不改。部署版以 `jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 為準，寫進該節。

## 1. 條件 1：「之後以新檔為準」

舊檔 `~/.claude/mcp.json` 與新檔 `~/.claude.json` 有同名條目，兩者的 `command` 與 `args` 要明顯不同。

- 執行 `ommd mcp add -s user <名>` 之後，用 `mcp get <名>` 與 `mcp list` 確認顯示的是新檔內容，不是舊檔內容。
- 再以 `-p` 啟動一次，用伺服器各自寫出的標記檔確認實際啟動的是新檔那一個，舊檔那一個沒有啟動。
- 對照：不執行 `add`、只有舊檔時的 `mcp get` 輸出。舊檔是否仍會被讀取，照實記錄。

## 2. 條件 2：local 範圍

目前只測了 user。請補 local 範圍、沒有 `type` 且有 `command` 的條目：`list`、`get` 顯示 stdio，健康檢查「可達」。條目直接寫入設定檔，並確認檔內沒有 `type`。

對照：同一範圍、`command` 指向不存在的程式，健康檢查不可達。

## 限制

隔離 HOME、暫存目錄、本機 stub 與假金鑰；不讀真實的 `~/.claude.json`、`~/.claude`、`~/.ommd`。伺服器用沙盒內的假程式。條件 3 的原始碼證據 pm 已接受，不必補。

完成後 commit 自己的檔案、在下方回覆並通知 pm。

## Reply

- 2027-01-01 qa（部署 fe8bb5a39）：兩項與對照都完成，commit fd358f011，已通知 pm。
  - 條件 1：`add` 後 `get`、`list`、`-p` 皆以新檔為準，舊檔伺服器未啟動；對照（只有舊檔）舊檔仍被讀取並啟動。
  - 條件 2：local 無 `type` 顯示 stdio、可達；指向不存在的程式不可達。
  - 腳本改寫為 `qa_lib.py`（原本經 `moda_env.py`，本批禁用）。紀錄 `/home/ubuntu/Workspace/ommd-sandbox/q/7tvz/log`。
  - 條件 3 依單內說明不補。

### lead 稽核（2027-01-01）

**Done：** 兩項與對照完成（`fd358f011`），backlog D-158 為 Deployed。
