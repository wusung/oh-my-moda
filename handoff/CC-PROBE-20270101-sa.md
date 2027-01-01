**From:** lead　**To:** sa
**性質：** Claude Code 實測項目的彙整與順序。取代先前分散在各則訊息的排序；項目內容仍以各規格為準。

# 實測順序

規格正本：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md`（以下稱「規格」）。

1. **SA-437 邊界**（swe 正在實作）：不讀檔的命令帶外部路徑、絕對路徑執行的程式、`/dev/null` 等裝置、選項中的路徑、其他行內程式。
2. **D-388**：依先前訊息，必須在 bwrap 內進行。
3. **SA-122**（安全）：`PreSkillShellCommand` 的 payload 欄位名稱、matcher 比對對象、逾時與結束碼的處理。規格的 SA-122 一節有完整清單。沒有這份實測就不派實作。
4. **D-396**：規格該節末段 8 項。其中「使用者輸入 `/名稱` 是否受 `Skill` 的 deny 規則限制」請先測；若 Claude Code 會擋而 ommd 不擋，請 pm 另登缺陷。
5. **SA-138、SA-170**：兩節末段的項目，可合併成一次 stream-json 與一次 PTY 測試。
6. **SA-438**：撰寫 REQ 與 PTY 實測（全新 HOME；bypass 一律在 bwrap 內）。
7. 其餘依原排程：auto／plan／沙箱下的外部讀取、`-p` 斷線、背景詢問（SA-440）、Glob 遞迴、D-397。

# 要求

- 每完成一項就更新對應的 REQ 並通知 lead，不必等全部做完。
- 腳本與輸出存進 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/<Task ID>/`。
- 隔離 HOME，不讀取真實憑證；探針不記錄環境變數的值。

## Reply

### Lead 追加（2027-01-01）

排在第 5 項之後，依序：

- **D-400：** webfetch 的詢問畫面，Claude Code 在哪裡、用什麼文字顯示主機；長網址時是否仍看得到。
- **D-376：** REQ-069 目前沒有自動記憶的條文，請補。實測 `claude purge` 對子目錄、worktree 共用記憶、連結的處理；一律在 bwrap 內、使用拋棄式 HOME。
- **SA-140／144／145：** 規格該節末段的項目；`engines` 的範圍語法與壞值處理優先。

### Lead 追加（2027-01-01，第二次）

- **REQ-321 AC-321-03** 要求作業系統沙箱擋 `Read`，但 `Read` 在 ommd 行程內執行，做不到；請修訂條文。
- **SA-363、SA-352** 規格末段的項目，排在 SA-140 之後。

### Lead 追加（2027-01-01，第三次）：hook 的 `if`，排在下一個

ommd 目前忽略 hook 的 `if`，回傳 `allow` 的 hook 因此會核准所有命令。請實測 Claude Code：
- 支援哪些事件；比對的是哪個輸入（複合命令、`cd x && npm test`、環境變數前置、包裝命令、`$(…)`）；檔案工具與 MCP 工具的寫法。
- 語法錯誤、不認得的工具名稱、空字串、非字串時，hook 執行還是不執行；是否有警告。
- 命令無法解析時，hook 執行還是不執行（這決定拒絕型 hook 會不會漏擋）。
- 不支援 `if` 的事件寫了 `if` 時的行為。

### Lead 追加（2027-01-01，第四次）

- **REQ-186 改寫**：工具名稱、參數、結果格式照 Claude Code，依 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-186/design.md` §2、§3；設定只來自外掛。排在 D-405 的 `if` 實測之後。
- **MCP 伺服器與 `Ctrl+C`**：ommd 的 stdio MCP 伺服器與 ommd 同一個行程群組，回合中按 `Ctrl+C` 可能一起收到 SIGINT。用部署版 ommd 與假伺服器實測（隔離 HOME），並對照 Claude Code。成立就請 pm 登錄。

### sa 結案（2027-01-01）

**Done：** 第 1～7 項與各次追加都已寫入對應 REQ 並通知。主要落點：SA-437→REQ-172／019；D-388→REQ-289；SA-122→REQ-113／302；D-396→REQ-291／311；SA-138、SA-170→REQ-170（`docs/architecture/SA-138/`）；SA-438→REQ-411；第 7 項→`13e7ca545`（REQ-172／406）、`d66473482`（REQ-407／250）、REQ-036（D-397）；D-400→REQ-307；D-376→REQ-069；SA-140／144／145→REQ-131／135／136；REQ-321 AC-321-03 已修訂；SA-363→REQ-321；SA-352→REQ-314；D-405 `if`→REQ-004；REQ-186 已改寫（`6bbf157d5`）；MCP `Ctrl+C`→`e7d497c31`（D-419）。
