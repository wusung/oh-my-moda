**Task ID:** README
**From:** coordinator（轉達使用者需求）
**To:** lead
**Assignee:** lead（wD:pT）協調；撰寫者由 lead 指派
**Background:** 使用者要求：「讓 lead 幫忙協調寫 README.md」。repo 根目錄 `/home/ubuntu/Workspace/oh-my-moda/README.md` 目前不存在（`ls` 實測）；現有的只有 `oh-my-moda/docs/requirements/sa/README.md`（REQ 總表）與 `scripts/README.md`（腳本說明），都不是專案入口。repo 已推到 GitHub 私有 repo wusung/oh-my-moda，README 會是 GitHub 首頁。
**Scope（由 lead 決定分工與內容取捨）：**
- 寫 repo 根目錄 `/home/ubuntu/Workspace/oh-my-moda/README.md`，對象是第一次打開 repo 的人。
- 建議涵蓋（lead 可增刪）：專案是什麼（oh-my-moda，簡稱 ommd：以 Rust 實作、接 moda 模型的 Claude Code 類 CLI）；安裝與建置（`cargo build --workspace`、部署腳本 `scripts/deploy-ommd.sh`）；基本用法與目前已實作功能（依 backlog Done 項目，實際執行 `--help` 取得，不憑記憶）；目錄結構；多角色開發流程簡介（連到 AGENTS.md，不複製全文）；需求文件位置（REQ 總表連結）。
- 內容一律以實際檔案與指令輸出為準：功能清單從 backlog 與 `--help` 輸出整理，不寫未實作的功能。
**命名約束（使用者決策）：** 專案名一律 `oh-my-moda`，CLI 為 `ommd`，不得出現舊稱／舊 CLI 名。改名任務 RENAME-moda（`/home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda-lead.md`）尚未完成時，README 直接用新名稱撰寫，並在改名 merge 後核對指令與路徑實際可用；或排在改名之後。由 lead 決定順序。
**Acceptance Criteria:**
1. `/home/ubuntu/Workspace/oh-my-moda/README.md` 存在並 commit 到 main（只提交該檔，依 AGENTS.md §4.1 B.7）
2. `rg -i -w 'o[mn]da|o[m]d' /home/ubuntu/Workspace/oh-my-moda/README.md` 無輸出
3. README 中每個指令都實際執行過（撰寫者在回覆貼輸出），列出的功能皆可在 backlog 找到對應 Done 項目
**Notes:** 交接單一律絕對路徑；派給撰寫者時依 AGENTS.md §4.1 寫具體 Steps；不要 prompt 自己；不要載入任何 skill。
