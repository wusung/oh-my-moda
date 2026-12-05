**Task ID:** USAGE-DOC（取代 handoff/CHANGELOG-usage-platform.md）
**From:** coordinator → **To:** platform（wD:pZ）
**使用者原話（2026-12-05）：**「release 後，寫 changelog 與使用方式」「changelog 與使用方式是2件事」。
**變更（commit a6af30f，AGENTS.md 同步）：**
- `docs/changelog.md`：只記錄「改了什麼」，每任務一行，**不放使用方式**。
- `docs/usage.md`（新檔）：ommd 使用說明，**依功能主題**維護（不是按版本堆疊）：怎麼開啟／呼叫、可複製的指令或設定範例、預期輸出、限制。每輪批次 PASS 時更新對應段落。
**本次要做：**
1. 若你已依 CHANGELOG-usage-platform.md 在 changelog 加了「使用方式」子項目，移回 usage.md、changelog 只留一行。
2. 建立 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 初版，至少涵蓋：安裝與啟動（本機 `~/.cargo/bin/ommd`、`ommd-moda` 啟動腳本用本機 litellm proxy；其他目錄依 deploy tag 安裝）、互動模式與 `-p`、選模型（`--list-models`、`--model`）、接續對話（`-c`、`-r`）、權限（`--permission-prompts user|auto|deny`，auto 無沙盒須在沙盒用）、CLAUDE.md、hooks，以及已出貨的 D-015（`OMD_BASH_TIMEOUT_SECS`）、SA-175（availableModels 等）、D-016（記憶目錄）。已知問題列出 GitHub issue #1（互動模式打字不回顯）。
3. 每個範例用已部署 ommd 在沙盒（`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`）實測；不在主 tree／worktree 跑 ommd；不寫入或印出任何金鑰。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "docs: usage.md 初版" -- docs/usage.md docs/changelog.md`，貼 `git log -1 --stat`。
**Notes：** 寫法與範圍由你決定，不用問使用者；不要載入任何 skill；不用通知 coordinator。本檔由推進器規則 11 自動 commit。
