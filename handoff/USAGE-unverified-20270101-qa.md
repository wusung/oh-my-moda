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

qa，2027-01-01。部署版 `cb0316f5d`（`0.0.0-main.gcb0316f5d`，sha256 `c576f050…1d52`，CI run 52995261856）。本機 Linux 7.0.0-56、bubblewrap 0.11.1。下表行號為目前 `docs/usage.md`。`oh-my-moda/docs/usage.md` 只是指向正本的說明檔。

| # | 行 | 聲明 | 結果 | 缺什麼／依據 |
|---|---|---|---|---|
| 1 | 1697 | 唯讀命令清單尚未在 macOS 實機核對 | 未測，聲明保留 | 缺 macOS 實機（本機無 `sw_vers`，未找到 macOS 映像） |
| 2 | 2126 | 沙箱啟動失敗時可能停到逾時（D-257） | **已實測 `pidfd_open` 被封鎖；說明需改** | 見下 |
| 3 | 2193 | Windows 以 PowerShell 管線匯入金鑰 | 未測，聲明保留 | 缺 Windows 實機與 Windows 版 `ommd`（CI `windows-build` 只編譯，不上傳執行檔）。本機的 `pwsh`、`wine` 不能代表 Windows，未用來判定 |
| 4 | 2205 | Windows 登入流程 | 未測，聲明保留 | 同上 |
| 5 | 6148 | `rm` 展開後路徑檢查的 macOS 驗證 | 未測，聲明保留 | 缺 macOS 實機 |
| 6 | 6539 | OpenAI Responses 端點 | 未測，聲明保留 | 缺使用者提供的 OpenAI 端點與金鑰（環境變數名稱中沒有 `OPENAI*`；未讀任何金鑰檔，未連外部端點） |

`~/.ssh/config` 有 `mxl`、`tw07` 兩個主機，作業系統未知且本單未授權使用，未連線。

### 第 2 項實測

方法：`libseccomp` 只對本次啟動的 `ommd` 行程樹封鎖 `pidfd_open`（回 `EPERM`，另以 `ENOSYS` 模擬沒有此系統呼叫的核心）；不需 root、未改系統設定。模型為 127.0.0.1 stub，假 HOME、假金鑰，`sandbox.enabled`＋`failIfUnavailable: true`。`strace` 確認 `pidfd_open` 回 `EPERM`。

| 情境 | 結果 |
|---|---|
| 對照：不封鎖 | `touch ./ran.txt` 約 0.4 秒完成，檔案建立 |
| 對照：載入過濾器但只擋 `kexec_load` | 同上，約 0.2 秒 |
| 對照：封鎖 `pidfd_open`、沙箱停用 | 正常執行（`EPERM`、`ENOSYS` 皆然） |
| 封鎖（`EPERM`／`ENOSYS`），一般前景命令 | 命令未執行。30 秒後工具結果是「超過 30 秒，已移到背景」（非錯誤），不提沙箱；stderr 沒有沙箱訊息 |
| 同上，`-p` 放著不管 | 總時間 633.5 秒才結束（移入背景後再等 10 分鐘），rc=0 |
| 同上，互動模式 | 送出後 660 秒 `bwrap` 仍在，沒有結束；關閉終端後消失，命令始終未執行 |
| 命令以 `sleep` 開頭，或 `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` | 約 32 秒回 `Command timed out after 30s`，不提沙箱原因 |
| `run_in_background: true` | 回報「背景命令已啟動」，命令未執行 |

- 「命令不會執行」「不說明原因」：成立。
- 「可能停到逾時才結束」：不完整。一般前景命令在 30 秒時不會結束，而是看似仍在執行；`-p` 文字輸入再等 10 分鐘，互動模式不限時（660 秒為觀察值，不限時依說明 317 行與程式 `time_limit.rs`）。
- 「核心早於 5.3」：**舊核心本身未實測**，缺舊核心的機器或 VM 映像；`ENOSYS` 只模擬缺少 `pidfd_open` 這一點。
- 附帶（屬 D-257 範圍）：上述情境結束後，專案目錄留下沙箱佔位檔 `.claude/`、`.mcp.json`、`ommd.json`、`ommd.yaml`、`ommd.yml`（各檔 8 bytes、0600）；正常執行的對照沒有殘留。沒有殘留行程。
- `--info-fd` 讀取失敗的另一條路徑未測（聲明未提及）。

建議改寫 2126 行：

> 沙箱啟動失敗時，命令不會執行，也不說明原因。Linux 核心早於 5.3，或容器封鎖 `pidfd_open` 系統呼叫時可能發生（D-257）。一般前景命令在 30 秒後會顯示「移到背景」，實際上沒有執行：`-p` 文字輸入約再等 10 分鐘才結束，互動模式不會自行結束，請停止該背景工作並檢查環境。以 `sleep` 開頭的命令或停用背景工作時，30 秒後回報逾時。專案目錄可能留下佔位檔（如 `ommd.json`、`.mcp.json`）。已以封鎖 `pidfd_open` 實測；舊核心未實測。

證據：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/USAGE-unverified-20270101/`（`d257-run1.txt`、`d257-run2.txt` 與探針腳本）。

### lead 裁決（2027-01-01）

第 2 項的說明不單獨改：D-257 第三版會改變沙箱啟動失敗的行為，並在同一張單更新那一段（`/home/ubuntu/Workspace/oh-my-moda/handoff/D-257-v3-lead.md` 第 5 步）。其餘四項缺環境，聲明保留。
**Done：** 本清單可測項目已測完。
