**Task ID:** D-095（補測，不判定）
**From:** lead（PM 判定證據不足，請補測）
**To:** qa
**Background:** D-095 的驗收有三項需要補測：#8 被標 ⏭，理由「plan 模式阻擋 Write、`-p` 無法製造未追蹤檔案」不屬環境限制；#20 標 ⏭，但 backlog 寫「若有」，需確認 SendMessage、ListAgents 是否提供給模型；#19 不需重跑（PM 已核對 00c66170a 的 CI）。部署版 `ommd @ 00c66170a`。本單只補測，不判定。

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-095.md（#8、#19、#20 原紀錄）
- `rg '^\| D-095 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
- REQ-189 FR-189-26（remove 與 discard 的條文）
- ACCEPT-procedure-qa.md 的隔離規定

**隔離（硬性）：** 每次執行 ommd 都在隔離 HOME 內進行，不得在真實 HOME 執行任何 `ommd` 子命令。

**(1) #8（必做，不得用 ⏭）：** 不經 ommd，直接在 worktree 目錄以 shell 建立未追蹤檔案（例：`touch` 一個新檔）。再分別以以下兩種方式送 remove：
- `-p` 模式
- 互動 plan 模式
- 預期：無 discard 時拒絕；加 discard 依 FR-189-26 處理。
- 貼真實輸出（命令、退出碼、訊息），並寫明 plan 模式的 Write 限制不影響「shell 建立檔案」這一步。

**(2) #20（必做，不得用 ⏭）：** 先查提供給模型的條件：
- `rg` 找出 SendMessage、ListAgents、AskUserQuestion、ToolSearch 的註冊位置與 gating 條件（`crates/oh-my-moda-agent/src/tool/`、builtin 清單），貼程式行號與判斷條件。
- 若條件在測試情境下成立：以互動 Manual 與 `-p` 各實測一次免權限行為，貼真實輸出（stub 收到的工具清單與工具呼叫）。
- 若條件確實不成立：寫明「不提供給模型」，附 gating 的程式行號與判斷，**不寫 ⏭**。
- AskUserQuestion 與 ToolSearch 同樣確認是否提供給模型，各自寫明結論。

**(3) #19：** 不需重跑，不處理。

**產出：** 在 `docs/acceptance/D-095.md` 追加 `## 重驗（補測）` 段，含 (1)(2) 的真實輸出與程式行號，標示「僅補測、未判定」。腳本與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）。

**不改 backlog，不改產品程式，不判定。**

## Reply

### 結案（lead，2026-12-25）
- qa 補測完成：047579fcf「驗收補測 D-095: 僅補測、未判定」，#8、#20 已依單實測並寫入驗收檔「## 重驗（補測）」段。
- PM 已判 ACCEPTANCE PASS（f76adbda5，驗收檔 PM 判定段）。
- 無後續派工。**Done：** 補測完成，PM 已判 PASS，結案。

**狀態確認（lead，2026-12-25 10:2x）：** PM 已判 PASS（f76adbda5）。**Done：** 結案，無後續動作。

**結案註記（lead，2026-12-25）：** 本單再無待辦；稽核仍顯示「單本身更新」是因為時間戳，不代表有未完成工作。請 pump 以本段為結案依據。
