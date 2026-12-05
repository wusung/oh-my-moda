# 功能說明

Claude Code 提供內建 **`EnterWorktree`**／**`ExitWorktree`** 工具：讓 session 在隔離的 git worktree 中工作，或在工作目錄之間切換，而不必結束 session。

【來源: https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取）；https://code.claude.com/docs/en/worktrees（2026-12-05 讀取）】

**EnterWorktree 行為**：

- 無參數：建立新 worktree——位於 `<repo>/.claude/worktrees/<name>/`、新分支 `worktree-<name>`；`<name>` 省略時自動生成（如 `bright-running-fox`）。
- 帶 `path`：切換到**既有** worktree，不建立。首次進入時 `path` 可指向本 repo 的 worktree；於包含巢狀 repo 的 repo 中，亦可指向巢狀 repo 的 worktree。
- **提示規則**：新 worktree 建立、以及進入 `.claude/worktrees/` 底下的路徑，不需使用者批准；進入 `.claude/worktrees/` 以外路徑 → 先請求使用者批准（該動作移動 session 的工作目錄、寫入權限與專案設定（CLAUDE.md、settings）位置）；v2.1.206 以前不提示。
- **在 worktree 內**：僅 `path` 形式可用，且目標須位於 session repo 的 `.claude/worktrees/` 之下；subagent（`isolation: worktree` pinned cwd）同規則。
- `worktree.baseRef` 設定：`"fresh"`（預設，自遠端預設分支分支；24h 未 fetch 會先 fetch 最多 5 秒；失敗用快取 ref）／`"head"`（自當前 HEAD 分支）。
- `.worktreeinclude`（`.gitignore` 語法）：建立 worktree 時，同時被 `.gitignore` 命中且匹配的檔案會被複製（如 `.env`）。
- `permissions.blockWritesOutsideWorkingDirectories=true`：兩個工具被移除或拒絕呼叫。

**ExitWorktree 行為**：

- 離開 worktree session、回到原目錄。不適用於已 pinned 自身工作目錄的 subagent（`isolation: worktree`）。
- 權限：一般情況免提示；當 CC 無法檢查 worktree 狀態、或發現有風險的工作（未推送的 commits、`git status` 列出的檔案）而需移除 worktree 時，v2.1.327+ 需 Permission。
- 結束時的清理（互動式 session 結束時，非來自 ExitWorktree 的 git worktree 由 session 結束流程處理）：乾淨且無新 commit → 未命名 worktree 自動移除、具名 worktree 先詢問；有變更／未追蹤檔／未推送 commits → 詢問 keep/remove；無法檢查 → 詢問；`-p` 非互動模式不清理、lock 保留。

**隔離強制**（session 處於 worktree 隔離時）：封鎖對 main checkout 的 Edit／Write／NotebookEdit；封鎖 cwd 指向 main checkout 的 Bash；封鎖 git 轉向 main checkout（`git -C`、`--git-dir`、`GIT_DIR`／`GIT_WORK_TREE`、`cd` 後執行）；無法靜態驗證的指令形狀一律拒絕。

**權限欄**：EnterWorktree＝「Some worktrees」；ExitWorktree＝「Yes on v2.1.327+」（限移除有風險的 worktree）。

ommd 現況：`Agent` 工具 schema 與 `subagent.rs` 有 `IsolationMode::Worktree`／`worktree_path: Option<PathBuf>`（註解 `// Would be set when worktree is created`）——**worktree 從未真正建立**；無 `EnterWorktree`／`ExitWorktree` 工具、無 `.claude/worktrees/` 慣例、無 `.worktreeinclude`、無 `blockWritesOutsideWorkingDirectories` 設定、無 worktree 隔離強制檢查。`.claude/worktrees/` 慣例下 ommd repo 即是以外部 `git worktree` 運作（見專案 AGENTS.md），但 ommd 產品本身不提供此能力。

# 使用者故事

作為 ommd 使用者，我希望在 session 中央請 ommd「開一個隔離 worktree 處理這個重構」，它替我建立、切換、工作完畢後回到原目錄並清理 worktree，而不必我手動 `git worktree add`、cd、切換 session；且如果我提交過未推送的 commit 或有未提交變更，ommd 不會擅自刪除那個 worktree。

# 功能需求 (FR)

- FR-189-01（EnterWorktree 工具）：新增內建工具 `EnterWorktree`。輸入 schema：`path?: string`（省略＝建立新 worktree）。建立時：於 `.claude/worktrees/<name>/` 建立 worktree，分支 `worktree-<name>`；`<name>` 可由呼叫者指定（schema 增加可選 `name` 欄位，或由無參數生成），見 OQ-2。
- FR-189-02（path 切換）：`path` 存在時不建立，驗證後切換：首次進入可為本 repo 的 worktree（或巢狀 repo 的 worktree，若適用）；切換後 session 的 cwd、寫入授權範圍、專案設定讀取根（CLAUDE.md、settings）一併移動；原 worktree 留在磁碟上不動。
- FR-189-03（提示規則）：建立新 worktree、或 `path` 位於 `.claude/worktrees/` 之下 → 免提示；`path` 在此外 → 先提示使用者批准（顯示目標路徑與將移動的授權範圍）；拒絕則不動作。
- FR-189-04（worktree 內限制）：session 已在 worktree 內時，`EnterWorktree` 僅接受 `path` 形式，且目標必須位於本 repo `.claude/worktrees/` 之下；違反 → error result，session 保持不變。
- FR-189-05（分支來源）：`worktree.baseRef` 設定（`fresh`（預設）／`head`）；`fresh`：自遠端預設分支；超過 24h 未 fetch 先嘗試 fetch（逾時 5 秒、失敗用快取 ref）；無遠端或無法取得時 fallback 本地 HEAD。`head`：自當前 HEAD。
- FR-189-06（.worktreeinclude）：建立 worktree 時，複製 repo 根目錄 `.worktreeinclude`（`.gitignore` 語法）列出的、且同時被 gitignore 的檔案；tracked 檔案不複製；未列出／不存在時略過。
- FR-189-07（ExitWorktree 工具）：新增內建工具 `ExitWorktree`。輸入 schema：空 object（或 OQ-3 之結構）。行為：回到 session 進入 worktree 前的目錄；若該 worktree 由本 session 建立且滿足清理條件（見 FR-189-08），依互動／非互動模式處理；subagent（pinned cwd）呼叫 → error result。
- FR-189-08（清理與保護）：退出／結束時檢查 worktree 狀態：(a) 無變更、無未追蹤檔、無新 commit → 可自動移除（未命名）或先詢問（具名）；(b) 有變更／未推送 commit → 詢問使用者 keep／remove（預設 keep）；(c) 無法檢查（submodule 不可讀等）→ 詢問；(d) 非互動（`-p`）模式 → 不清理、保留 lock；(e) 移除需 permission（v2.1.327+ 語意）：有風險時提示。任何情況下不刪除使用者未確認的內容。
- FR-189-09（隔離強制）：session 進入 worktree 後啟用強制隔離：Edit／Write／NotebookEdit 目標路徑指向主 checkout → 拒絕；Bash cwd 解析至主 checkout 或無法驗證 → 拒絕；git 轉向主 checkout（`git -C`／`--git-dir`／`GIT_DIR`／`GIT_WORK_TREE`／`cd` 後接 git）→ 拒絕；靜態不可驗證的指令形狀 → 拒絕並回可行動的錯誤訊息。
- FR-189-10（`blockWritesOutsideWorkingDirectories`）：新增 settings key（bool，預設 false）；為 true 時兩工具從工具集移除（或呼叫時硬拒絕，見 OQ-5）。
- FR-189-11（subagent 整合）：`Agent(isolation:"worktree")` 真正落地：為 subagent 建立 worktree（`.claude/worktrees/<agent-name>-<id>`）、完成後依 FR-189-08 清理；subagent 內的 `EnterWorktree`/`ExitWorktree` 行為同 FR-189-04。
- FR-189-12（Transcript）：進入／離開 worktree 時，session transcript 跟隨 session cwd 儲存位置（與 `/cd` 相同語意）；resume 時能回到 worktree 並驗證仍為獨立 checkout。
- FR-189-13（權限）：EnterWorktree 免提示（除 FR-189-03）；ExitWorktree 移除有風險的 worktree 時需 permission；兩者皆可被 `deny` 規則整體封鎖；皆不得繞過 `permissions.blockWritesOutsideWorkingDirectories`。
- FR-189-14（git 必要）：非 git repo（或 `git worktree` 不可用）→ 明確 error result（含 stderr 摘要），session 目錄不變。

# 非功能需求

- NFR-189-01：建立 worktree < 10s（不含 fetch；fetch 上限 5s）。
- NFR-189-02：任何失敗路徑不得破壞既有 worktree／主 checkout；建立失敗時清理半成品目錄與分支。
- NFR-189-03：不新增重依賴；以 `git` CLI 子程序實作（與 ommd 現行 git 互動風格一致），不綁定 libgit2。
- NFR-189-04：隔離強制檢查必須 fail-closed（無法驗證 → 拒絕），不得因解析失敗而放行。
- NFR-189-05：所有提示文案可本地化（ommd i18n 機制）。

# 非目標（本 REQ 不做）

- 非 git VCS（SVN/P4/Mercurial）的 WorktreeCreate/WorktreeRemove hook 對接（另立 REQ；ommd 目前無 plugin hook 體系）。
- PR/MR 為 base 的 worktree（`--worktree "#123"` 為 CLI 旗標範疇，見 REQ-055；是否於 EnterWorktree 支援 `pr` 參數見 OQ-4）。
- `--tmux` 整合、桌面 App worktree、session resume 的完整 worktree 感知矩陣（另立 REQ；本 REQ 僅要求 transcript 跟隨 cwd，FR-189-12）。
- 自動 `git worktree prune`／lock 管理 UI。
- 修改 `oh-my-moda` 專案自身的開發流程（AGENTS.md worktree 規範維持既狀）。

# 驗收條件（可測試）

- AC-189-01：git repo 中呼叫 `EnterWorktree`（無參數）→ `.claude/worktrees/<name>/` 存在、分支 `worktree-<name>` 已建立、session cwd 切換至該目錄、`.worktreeinclude` 中的 gitignored 檔案已複製。
- AC-189-02：`EnterWorktree(path=<既有 worktree 絕對路徑>)`：位於 `.claude/worktrees/` 內 → 不提示直接切換；位於外部 → 出現批准提示；拒絕 → 目錄不變。
- AC-189-03：已在 worktree 內再呼叫 `EnterWorktree`（無 path）→ error；`path` 指向 `.claude/worktrees/` 外 → error。
- AC-189-04：`worktree.baseRef: "head"` → 新 worktree HEAD == 呼叫前 HEAD；`"fresh"` 且無遠端 → fallback 本地預設分支。
- AC-189-05：`.worktreeinclude` 含 `.env` 且 `.env` 被 gitignore → 新 worktree 含 `.env`；tracked 檔案不被複製覆蓋。
- AC-189-06：`ExitWorktree`（乾淨 worktree、未命名）→ worktree 目錄與 `worktree-<name>` 分支被移除、session 回到原目錄。
- AC-189-07：worktree 有未 commit 變更 → `ExitWorktree` 詢問；選 keep → 目錄保留；選 remove → 刪除目錄與分支。未推送 commit 同理。
- AC-189-08：subagent（`isolation:"worktree"`）執行 pytest → 其 cwd 為獨立 worktree；結束後依 AC-189-06/07 處理；subagent 內呼叫 `EnterWorktree`/`ExitWorktree` → error result。
- AC-189-09：隔離強制：worktree session 中 `Edit` 主 checkout 檔案 → 拒絕並說明；`Bash cd <main> && git status` → 拒絕；`git -C <main> log` → 拒絕。
- AC-189-10：`blockWritesOutsideWorkingDirectories: true` → 兩工具不出現在工具清單（或呼叫即拒絕，依 OQ-5 裁決）。
- AC-189-11：非 git 目錄呼叫 `EnterWorktree` → 明確 error，session 不變。
- AC-189-12：`.claude/worktrees/` 被 symlink 指向他處 → 建立/進入被拒絕（防 symlink 逃逸主 repo）。

# 開放問題

- OQ-1【Lead】：`worktree-<name>` 分支命名與 `<name>` 字元集（允許 `[a-z0-9-]`？CJK？）；自動生成名稱演算法（adjective-adjective-noun？）。
- OQ-2【PM/Lead】：schema——`EnterWorktree` 是否接受 `name`（建立時命名，對齊 `--worktree <name>`）與 `path`（切換）並存，或僅 `path`？建議：`name?`＋`path?` 互斥，無參數＝自動生成。
- OQ-3【PM】：`ExitWorktree` 是否需要參數（如 `action: "keep"|"remove"|"ask"`、`path`）？CC 未公開 schema；建議 v1 免參數＋互動詢問（`-p` 模式一律 keep）。
- OQ-4【PM】：是否支援 `pr` 參數（`--worktree "#123"` 的工具版）？建議 v1 不含。
- OQ-5【Lead】：`blockWritesOutsideWorkingDirectories` 開啟時工具「移除」還是「呼叫即拒」？CC 文件兩者皆述（版本差異）；建議呼叫即拒＋工具仍在清單（可觀測、可測試）。
- OQ-6【Lead】：隔離強制的實作點——ommd permission 層（deny path 比對）vs 工具執行層；建議兩層：permission 層擋明確路徑，執行層擋 Bash 形狀（fail-closed）。
- OQ-7【PM】：transcript 跟隨 cwd（FR-189-12）牽涉 session 儲存格式，是否獨立成 REQ？建議併入本 REQ，若影響面大再拆。
- OQ-8【PM/Lead】：`worktree.baseRef` 命名是否跟 CC 一致（`worktree.baseRef`）？ommd settings 無 `worktree` 命名空間先例；建議一致。
- OQ-9【Lead】：subagent worktree 清理的預設分支保留策略（clean + unnamed → 刪；clean + named → 問；髒 → 問/keep）——是否需與 PM 確認預設刪除策略的安全邊界？建議：任何情況下不刪有未推送 commit 的分支（FR-189-08(b)）。

# 相依

- REQ-055（`--worktree` CLI 旗標，互補不重複）、REQ-001（工具框架）、REQ-116（permission 規則）、REQ-153（權限模式）、REQ-172（圍欄）、REQ-154（TUI 詢問流程）、REQ-083（subagent isolation schema，已存在）、REQ-186（LSP——worktree 內 LSP server 之 workspace root 為 worktree，需一致）。
- 程式碼：`crates/oh-my-moda-agent/src/tool/enter_worktree.rs`／`exit_worktree.rs`（新）、`crates/oh-my-moda-agent/src/session.rs`（worktree_path 真正落地、transcript 跟隨）、`crates/oh-my-moda-agent/src/tool/subagent.rs`＋`session.rs`（isolation 落地）、`crates/oh-my-moda-config`（`worktree.baseRef`、`blockWritesOutsideWorkingDirectories`）、`crates/oh-my-moda-cli`（進退 worktree 的 cwd 切換、提示 UI）。

# 建議里程碑

待 PM 裁決（建議 M3 或 M4——取決於 subagent isolation 一併落地與否；可拆兩階段：階段 1＝工具＋.baseRef/.worktreeinclude＋隔離強制；階段 2＝subagent worktree 清理與 transcript 跟隨）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-05：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（EnterWorktree/ExitWorktree 工具列與 EnterWorktree tool behavior 節：path 切換規則、`.claude/worktrees/` 提示規則、worktree 內限制、blockWritesOutsideWorkingDirectories、ExitWorktree v2.1.327+ 移除需權限、subagent 不可用）與 /docs/en/worktrees（worktree 建立（`.claude/worktrees/<name>`、`worktree-<name>` 分支、baseRef fresh/head、fetch 5s 上限、`.worktreeinclude`、共享項目、隔離強制清單、清理語意、非互動模式不清理、lock 管理）），2026-12-05 讀取。ommd 現況：`Agent` 工具 schema 與 `subagent.rs` 僅有 `IsolationMode::Worktree` 列舉與 `worktree_path` 欄位（註解 `Would be set when worktree is created`），從未建立 worktree；無 EnterWorktree/ExitWorktree 工具；無 `.claude/worktrees/` 慣例、無 baseRef/.worktreeinclude/blockWritesOutsideWorkingDirectories；README 總表僅有 `--worktree` CLI 旗標（REQ-055）。
