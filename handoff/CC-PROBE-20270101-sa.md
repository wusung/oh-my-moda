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
