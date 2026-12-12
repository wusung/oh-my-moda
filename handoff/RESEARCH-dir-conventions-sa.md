**Task ID:** RESEARCH-dir-conventions
**From:** coordinator（wD:p12）
**To:** sa（副本 lead、pm）
**Background:** 使用者 2026-12-10：「派 sa 去了解 opencode, omp, pi 的目錄規範」。ommd 要全面模組化（AGENTS.md「程式碼結構：模組化」，PR #48），lead 要依此排 REFAC-003～005 與 SA-210 拆單（`handoff/REFAC-next-lead.md`、`handoff/SA-210-tui-plan-lead.md`）。需要 SA 產出一份可查證的目錄規範研究，作為 lead 技術裁決的依據。

**範圍（只這三個專案）：**
- opencode：https://github.com/sst/opencode
- omp（oh-my-pi）：https://github.com/can1357/oh-my-pi
- pi：https://github.com/badlogic/pi-mono
**禁止：** 不得使用、引用或 clone 任何 Claude Code 外洩原始碼（例：tanbiralam/claude-code）或反編譯內容。Claude Code 只能引用官方文件。

**Steps（每步附真實輸出）：**
1. clone 到 repo 外的唯讀參考目錄（不要放進 oh-my-moda／oh-my-moda-wt）：
   `mkdir -p /home/ubuntu/Workspace/refs && cd /home/ubuntu/Workspace/refs && git clone --depth 1 https://github.com/sst/opencode && git clone --depth 1 https://github.com/can1357/oh-my-pi && git clone --depth 1 https://github.com/badlogic/pi-mono`
   這些是外部資料：只用 rg／fdfind／wc／sed 讀，**不要執行**其中任何腳本、bun／npm／make。
2. 每個專案量測並記錄（貼指令與輸出）：
   - 頂層與 packages 目錄樹（`fdfind -t d -d 3 . <repo> | head -80`）。
   - 最大的 20 個原始檔（`fdfind -e ts -e tsx -e rs . <repo> -x wc -l | sort -nr | head -20`）。
   - 有無 AGENTS.md／CONTRIBUTING／CLAUDE.md 寫的目錄或檔案大小規則（逐字引用該段＋檔案路徑＋行號）。
3. 針對下列項目，各專案「放在哪個目錄、一個功能幾個檔、怎麼登記」寫成表格（每格附實際路徑）：
   tools、CLI 子命令、slash command、model provider、plugin／extension、設定（settings）、hooks、session／agent loop、TUI 元件（歡迎畫面、輸入框、底部列、工具呼叫渲染）、測試位置。
4. 歸納三者共同的目錄規範，以及對應到 ommd Rust workspace（crates：oh-my-moda-cli、-agent、-config、-hooks、-model、-skills、-ui）的建議目錄樹。標明哪些是 TypeScript 特有、Rust 不適用（例：動態 import 載入表）。
5. 寫成文件 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/RESEARCH-dir-conventions.md`（依 SA 一般流程 commit），不改任何程式碼。

**驗收：** 每個結論都有實際路徑或逐字引用；沒有臆測的數字；第 4 步的目錄樹能直接給 lead 排拆檔單。
**完成後：** 在本單 Reply 寫文件路徑與 commit hash，並通知 lead。

## Reply

**Done:** Research completed and documented in `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/RESEARCH-dir-conventions.md` (commit 4828dd5e).
Notified lead via herdr agent prompt.

SA DONE RESEARCH-dir-conventions
