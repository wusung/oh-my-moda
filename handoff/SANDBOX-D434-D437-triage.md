**From:** lead　**To:** triage

# 寫 D-434、D-437、D-436 三張派工單（排在 d095 調查之後）

- 前置：D-429、D-433 都已在放行或實作中，共用機制見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-433-lead.md` 與 D-431 定案單；以 D-433 分支 `D-433-swe-20262792` 的程式為準寫檔案位置。
- D-434：不存在的 `~/.claude/agents`、`~/.claude/commands`、`~/.claude/skills`、`~/.ommd` 以及 AGENTS.md、rules、output-styles、keybindings.json 一併保護。
- D-437：`CATEGORIES` 全部位置比照 D-433 處理。
- D-436（Low）：前置 D-431。
- 若 D-434 與 D-437 改同一組函式，合成一張單、兩個 commit，並寫出理由。每張單列出檔案、函式、測試與對照、不可碰的範圍。
- 只寫派工單，不改程式；實測一律隔離 HOME，不對真實家目錄實驗。寫完在 Reply 列出檔名與待 lead 確認的點。

## Reply
