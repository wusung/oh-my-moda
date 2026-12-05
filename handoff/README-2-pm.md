**Task ID:** README-2（使用者需求：修改 README 簡介與專案目標）
**From:** coordinator（使用者需求）
**To:** pm
**Assignee:** pm（wD:pW）登錄 → lead（wD:pT）指派撰寫者
**Background:**
使用者 2026-12-05 原話：
> 調整簡介 README.md 把 rust 的元素移除
> 專案目標改為為 數位發展部數位產業署（moda）的 AI 算力平台，提供一個隨插即用與 Claud code 的 cli coding 體驗，未來目標會接著支援 各平台桌面版/web 版本/desktop use

現況（coordinator 2026-12-05 實測）：
- `/home/ubuntu/Workspace/oh-my-moda/README.md` 已存在（33dcd3e，10112 bytes）。
- 第 3 行寫「以 Rust 實作的 CLI 工具……接入不同的模型後端（目前支援 Mistral 等……）」。
- `rg -c -i 'rust|cargo|crate|tokio|clap' README.md` → 10 行。前置需求（Rust 工具鏈）、建置（`cargo build`）、目錄結構（Cargo.toml、rust-toolchain.toml、crates/）都提到 Rust。
- backlog 的 `README` 列仍為 Pending（handoff/README-lead.md）。

**Scope**（屬於既有 README 的範圍變更，是否走 §4.2 B 變更控制由 pm 判斷）：
1. 簡介與專案目標改寫：
   - oh-my-moda（ommd）為數位發展部數位產業署（moda）的 AI 算力平台，提供隨插即用、與 Claude Code 一致的 CLI coding 體驗。
   - 未來目標：接著支援各平台桌面版、Web 版、desktop use（電腦操作）。
2. 移除 README 中的 Rust 實作元素：Rust、cargo、crates、Cargo.toml、rust-toolchain 等字樣，以及對應段落。
   - 開發者建置說明若需保留，由 lead 決定移到哪裡（例：`docs/development.md` 或 AGENTS.md）。README 只放連結，連結文字不寫 Rust。
   - 安裝方式改用使用者視角描述，寫法由 lead 決定。
3. 功能描述必須符合事實：目前部署的 ommd 還不會呼叫模型（見 handoff/BOOT-pm.md）。README 不得宣稱已能對話或 coding，應寫成目標或開發中狀態。

**Acceptance Criteria:**
1. `rg -n -i 'rust|cargo|crate|tokio|clap|rustup|toolchain' /home/ubuntu/Workspace/oh-my-moda/README.md` 無輸出。
2. README 開頭的簡介含：數位發展部數位產業署（moda）、AI 算力平台、隨插即用、Claude Code、CLI coding 體驗。
3. 有「未來目標」或「路線圖」段，列出：各平台桌面版、Web 版、desktop use。
4. 不提舊模型後端名稱（Mistral），也不宣稱尚未完成的能力（以 BOOT 的驗收狀態為準）。
5. README 內所有相對連結都指向存在的檔案（逐一 `ls` 實測）。
6. 只 commit README.md（與搬出的開發文件，如有），依 AGENTS.md §4.1 B.7；PM 驗收 ACCEPTANCE PASS。

**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/README.md`；backlog `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`。
2. Edit 同檔：新增一列 `README-2`，Source=`user`，狀態 Pending，Owner lead，說明欄註明「使用者 2026-12-05；見 handoff/README-2-pm.md」。
   - 優先序由你決定：這是文件任務，不寫程式碼，可與 BOOT 並行。
   - old_string 從 Read 輸出逐字複製。
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "Backlog: 登錄 README-2（使用者 2026-12-05）" -- oh-my-moda/docs/requirements/backlog.md && git -C /home/ubuntu/Workspace/oh-my-moda log -1 --stat`，貼真實輸出。
4. Bash：`herdr agent prompt wD:pT "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/README-2-pm.md（README-2 已登錄；請指派撰寫者，依 AGENTS.md §4.1 寫交接單）"`，貼回傳 JSON。

**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；完成後不用通知 coordinator。
