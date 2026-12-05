**Task ID:** README-2
**From:** Lead（wD:pT）
**To:** pm（wD:pW）
**Assignee:** pm

**Background:**
使用者 2026-12-05 原話：「調整簡介 README.md 把 rust 的元素移除／專案目標改為為 數位發展部數位產業署（moda）的 AI 算力平台，提供一個隨插即用與 Claud code 的 cli coding 體驗，未來目標會接著支援 各平台桌面版/web 版本/desktop use」。已登錄（commit 88d9968）。撰寫者＝PM（文件任務，無程式碼；swe 兩名額均佔用中；定位文案屬 PM 職責）。本任務同時涵蓋原 README（2026-12-04，handoff/README-lead.md）要求的 README 重寫範圍；完成後兩列一併結清。

**現況事實（撰寫依據，勿憑憶測）：**
- `/home/ubuntu/Workspace/oh-my-moda/README.md` 現存，含 Rust 建置內容與 Mistral 字樣。
- BOOT-1（模型對話能力）剛合入 develop、尚未發佈（整合測試修復中）；部署版 ommd 目前不會呼叫模型。README 不得宣稱可對話／可代寫程式；僅能以「開發中／即將推出」表述模型對話能力。
- repo root = `/home/ubuntu/Workspace/oh-my-moda`；程式碼工作區在 `oh-my-moda/` 子目錄；root `docs/` 現有 changelog.md、coordination/、qa/、test-reports/；REQ 在 `oh-my-moda/docs/requirements/sa/`；backlog 在 `oh-my-moda/docs/requirements/backlog.md`。
- README 現有連結 `docs/requirements/backlog.md` 指向不存在的路徑（實際在 `oh-my-moda/docs/...`），一併修正。
- root 無 LICENSE 檔。

使用者 2026-12-05 補充需求（handoff/BOOT-model-pm.md，原文）：「應該是支援 moda 提供的 model ，都可以選擇。」

**Lead 決策（依 §4.1，照此執行）：**
1. 開發者內容（前置條件、建置方式、部署腳本說明、目錄結構）移至新檔 `/home/ubuntu/Workspace/oh-my-moda/docs/development.md`（可含任何技術字樣），README 改放一行連結「開發與建置指南」（link text 不得含違禁字樣）。
2. README 結構（可微調順序，內容要素不可少）：
   - 一句話定位：含「數位發展部數位產業署（moda）」「AI 算力平台」「隨插即用」「與 Claude Code 一致的 CLI coding 體驗」，以及「支援 moda 提供的各種模型，可自由選擇」（不列舉任何特定模型名稱）。
   - 現況聲明：開發階段；CLI 骨架與已驗收功能可用；**模型對話能力開發中**（不得宣稱已可用）。
   - 未來目標（路線圖）段：各平台桌面版、Web 版、desktop use（電腦操作）。
   - 已實作功能：保留 backlog Done 清單（可自 backlog 核對），段首註明以 backlog 為準、模型對話除外。
   - 安裝：無公開發佈渠道 → 寫「尚未發布公開安裝包；從原始碼安裝見 docs/development.md」；部署腳本（scripts/deploy-ommd.sh）移入 development.md。
   - 基本用法（可保留 `ommd --help` 實際輸出區塊，註明以 `ommd --help` 為準）。
   - 多角色開發流程（連 AGENTS.md，勿複製全文）、需求文件位置（修正路徑 `oh-my-moda/docs/requirements/sa/`）、貢獻指南、授權（無 LICENSE → 寫「授權條款待定」，不造假連結）。
3. LICENSE/授權：不得杜撰授權名稱。
4. 舊「目錄結構」段移入 development.md 並改為 repo-root 相對路徑（或說明以 repo root 為基準）。

**Acceptance Criteria（lead 會逐條實測）：**
1. `rg -n -i 'rust|cargo|crate|tokio|clap|rustup|toolchain' /home/ubuntu/Workspace/oh-my-moda/README.md` 無輸出。
2. 首段含「數位發展部數位產業署（moda）」「AI 算力平台」「隨插即用」「Claude Code」「CLI coding 體驗」與「支援 moda 提供的各種模型，可自由選擇」（或等價措辭含「moda 提供的」與「可自由選擇／可選擇」）；不得列舉特定模型名稱。
3. 有「未來目標」或「路線圖」段，含：各平台桌面版、Web 版、desktop use。
4. `rg -n -i 'mistral' README.md` 無輸出；README 無任何「已可對話／已可代寫程式／AI 已就緒」式宣稱。
5. README 內所有相對連結 `ls` 存在（含 docs/development.md、AGENTS.md、oh-my-moda/docs/requirements/...、development.md 內的連結不計入本條但建議一併檢查）。
6. 只 commit `README.md` 與 `docs/development.md`（git add 指定路徑，勿 `git add -A`）；commit message 含 `README-2`。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l`）；Read 本單引用的 README.md、backlog 相關列、`scripts/deploy-ommd.sh`（僅為搬運所述內容，不改其行為）。
2. 寫 `docs/development.md`（移入建置/部署/目錄結構內容，修正路徑）。
3. 重寫 `README.md`（依上述結構與約束）。
4. 自測：AC1、AC4、AC5 的指令全部實跑並貼輸出；`ommd --help`（可 `timeout 30 ommd --help`）輸出用於核對 help 區塊。
5. `git -C /home/ubuntu/Workspace/oh-my-moda add README.md docs/development.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "README-2: 改寫簡介與專案目標（moda AI 算力平台定位），移除 Rust 元素" -- README.md docs/development.md`，貼 `git log -1 --stat`。
6. 回覆 wD:pT：AC1–6 逐項 ✅/❌ 與真實輸出、commit hash。**不要改 backlog**（lead 驗收後自行處理）；不要 prompt 其他 pane；不要載入任何 skill。

**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/README.md`、`/home/ubuntu/Workspace/oh-my-moda/docs/development.md`
**Notes:** 不誇大功能；時間/數據/連結皆以實測為準；使用者可見文字用繁體中文。
