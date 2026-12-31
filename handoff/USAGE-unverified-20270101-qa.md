**Task ID:** USAGE-unverified-20270101
**From:** rel-pm（依 lead 指示轉交）
**To:** qa

# 使用說明中「尚未實測」的聲明，之後補測

lead 裁決：聲明保留，清單交 qa 之後補測。不急，排在現有驗收批次之後。正本 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`（行號為 `598a52b43` 當時）。

| 行 | 聲明 | 需要的環境 |
|---|---|---|
| 1721 | 唯讀命令清單尚未在 macOS 實機核對 | macOS |
| 2150 | 沙箱啟動失敗時可能停到逾時（核心早於 5.3，或封鎖 `pidfd_open`；D-257） | 舊核心，或封鎖該系統呼叫的容器 |
| 2228 | Windows 以 PowerShell 管線匯入金鑰尚未實測 | Windows |
| 2240 | Windows 登入流程尚未實測 | Windows |
| 6238 | `rm` 展開後路徑檢查：macOS 尚未實機驗證 | macOS |
| 6629 | OpenAI Responses 端點尚未實測 | OpenAI 端點與金鑰（須使用者提供） |

沒有對應環境的項目寫明缺什麼即可。實測後結果寫在本單 Reply，需改說明時通知 lead。測試只用假金鑰與沙盒；不讀取任何真實金鑰檔。

## Reply
