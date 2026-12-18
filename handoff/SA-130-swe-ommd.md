# SA-130-swe-ommd 交接單（試跑）

## 任務
SA-130：plugin install --json 狀態欄位（REQ-121）

## REQ 路徑
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-121-plugin-install-json-status.md

## 驗收條件
- AC-121-01：安裝一個 install 命令會向 stderr 寫入內容的測試外掛，commandPrinted == true
- AC-121-02：安裝一個 install 命令向 stderr 無輸出的測試外掛，commandPrinted == false
- AC-121-03：install 命令 exit 1 → commandFailed == true；正常結束 → false
- AC-121-04：install 命令 sleep 超過逾時上限被終止 → commandFailed == true
- AC-121-05：無 install 命令的外掛安裝成功 → 兩欄位皆 false，且不報錯
- AC-121-06：以 jq 解析 --json 輸出取兩欄位，型別為 boolean

## 依賴
REQ-063-plugin-command（plugin install 本體與 --json 輸出慣例）

## 規則（試跑：做到哪算哪）
- 只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-130-swe-ommd/oh-my-moda）
- cargo check 通過
- commit 到自己的分支（SA-130-swe-ommd）
- 不寫合併單、不改 backlog／changelog、不通知 platform
- 與 Claude Code 行為不一致時以 Claude Code 為目標（產品原則）
