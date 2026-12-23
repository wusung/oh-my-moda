# 功能說明

Claude Code 提供內建的 git worktree 工具，使使用者能在當前 session 中建立、切換和清理 git worktree，而不離開終端。`EnterWorktree` 工具可依參數建立新 worktree（預設路徑 `.claude/worktrees/<name>/` 建立分支 `worktree-<name>`）或切換至既有 worktree（透過 `path` 參數），但指向 `.claude/worktrees/` 外的路徑需要額外批准；worktree 內部的檔案存取僅允許 `.claude/worktrees/` 目標（防止誤寫主工作樹）。`ExitWorktree` 工具則回到原始工作目錄，清理乾淨的 worktree；若有未提交的變更或未推送的 commit，會詢問使用者；從 v2.1.327 起，若 worktree 被認為有風險（例如有未提交變更），則需要權限才能移除。此外，還有 `worktree.baseRef`（fresh/head）設定、`.worktreeinclude` 檔案、worktree 隔離強制（阻擋 Edit/Write/Bash 向主工作樹的轉寫）、以及 `permissions.blockWritesOutsideWorkingDirectories` 可整體停用寫入工作樹外的檔案。

# Claude Code 行為要點（來源：https://code.claude.com/docs/en/tools-reference、https://code.claude.com/docs/en/worktrees（2026-12-05 讀取））

- `EnterWorktree`：
  - 無參數：在 `.claude/worktrees/` 目錄下建立子目錄 `worktree-<name>`，並在此路徑上建立 git worktree，分支名稱為 `worktree-<name>`（基礎分支為當前 HEAD）。
  - `path=<existing_worktree_path>`：切換至既有的 worktree 路徑（該路徑必須是有效的 git worktree）。
  - 若 `path` 指向 `.claude/worktrees/` 外部的目錄，則需要額外的權限批准（類似於 `--add-dir` 或權限規則）。
  - worktree 內部的檔案存取（Read/Write/Edit/Bash 等）僅允許目標為 `.claude/worktrees/` 路徑下的檔案，嘗試存取外部路徑會被權限系統擋下。
- `ExitWorktree`：
  - 無參數：回到調用 `EnterWorktree` 之前的原始工作目錄。
  - 清理乾淨的 worktree：移除對應的 git worktree 目錄（但保留分支參考？實際上會移除 worktree 目錄本身）。
  - 若 worktree 內有未提交的變更（僅暫存區或工作區）或未推送的 commit，則在清理前詢問使用者是否繼續。
  - 從 v2.1.327 起，若 worktree 被標記為“有風險”（例如有未提交變更），則移除 worktree 需要額外權限（即不能靜默刪除）。
- `worktree.baseRef`：可設定為 `fresh`（總是從基礎分支的最新狀態建立）或 `head`（基於當前 HEAD）。
- `.worktreeinclude`：放在專案根目錄，採 `.gitignore` 語法。建立 worktree 時，把「符合樣式且被 git 忽略」的檔案（例如 `.env`）從主工作樹複製到新 worktree；已被 git 追蹤的檔案不複製。它不影響任何存取權限。【來源：https://code.claude.com/docs/en/worktrees 「Copy gitignored files into worktrees」（2026-12-23 讀取）】
- worktree 隔離強制：預設會阻擋任何 Edit/Write/Bash 命令將目標設為主工作樹的路徑（即工作樹外的檔案），除非有顯式批准。
- `permissions.blockWritesOutsideWorkingDirectories`：設定為 true 時，整體封鎖所有寫入工作樹外的檔案嘗試（包括編輯、建立檔案等）。
- ommd 目前未實作 EnterWorktree／ExitWorktree 工具，亦無 `.claude/worktrees/` 慣例、無 `worktree.baseRef`、無 `.worktreeinclude`、無 `blockWritesOutsideWorkingDirectories` 權限選項。

# ommd 現況（2026-12-05 實測）

- `crates/oh-my-moda-agent/src/tool/` 無 EnterWorktree／ExitWorktree 相關實作。
- `permission_rules.rs` 的 `KNOWN_TOOLS` 未含相關 token（但 `Agent` 工具 schema 有 `isolation: worktree` 與 `subagent.rs` `IsolationMode::Worktree`，但 `worktree_path` 從未被設定、從未建立 worktree）。
- 無 TUI 為 worktree 工具的呈現與結果渲染。
- 無 worktree 建立、切換或清理功能。
- 無 `.claude/worktrees/` 目錄的自動建立或使用慣例。
- 無 `worktree.baseRef`、`.worktreeinclude`、`blockWritesOutsideWorkingDirectories` 相關設定或行為。

# 本 REQ 規格化 ommd 對齊

內建 EnterWorktree 與 ExitWorktree 工具、支援上述所有參數與行為、自動管理 `.claude/worktrees/` 目錄、實作 worktree 隔離強制、提供相應的權限選項與 TUI 呈現。

# 使用者故事

作為後端工程師，我希望在需要同時處理多個功能分支或嘗試實驗性變更時，能透過 ommd 建立臨時工作樹（worktree），在其中切換分支、編輯程式碼、測試建置，完成後乾淨地切回主工作樹並移除臨時工作樹，全部不離開終端，避免使用 `git worktree add`、`git worktree remove` 等指令的繁雜操作。

# 功能需求 (FR)

- FR-189-01（工具定義）：新增內建 `EnterWorktreeTool` 與 `ExitWorktreeTool`（`crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs`、`exit_worktree_tool.rs`）。輸入 schema：
  - `EnterWorktreeTool`：`name?`（字串，工作樹名稱，對應分支名 `worktree-<name>`）、`path?`（字串，既有 worktree 路徑）。若兩者皆未提供則視為錯誤；若同時提供則以 `path` 為優先（切換既有 worktree）。
  - `ExitWorktreeTool`：無輸入參數。
- FR-189-02（建立新 worktree）：當僅提供 `name` 時，在 `.claude/worktrees/` 目錄下建立子目錄 `worktree-<name>`（若目錄不存在則自動建立），並在此路徑上執行 `git worktree add -b worktree-<name> <base>`，其中 `<base>` 依據 `worktree.baseRef` 設定：`fresh` 則使用當前主分支（如 `main`）的最新提交；`head` 則使用當前 HEAD。若 `.claude/worktrees/` 不存在則先建立。
- FR-189-03（切換既有 worktree）：當提供 `path` 時，驗證該路徑是否為有效的 git worktree（包含 `.git` 目錄與工作樹連結）；若有效則將當前工作目錄切換至該路徑；若路徑位於 `.claude/worktrees/` 外部，則需要額外的權限批准（視為 `--add-dir` 類似的路徑存取權限）。
- FR-189-04（worktree 內部存取限制）：在 worktree 內部執行的任何 Read/Write/Edit/Bash 等工具呼叫，僅允許目標路徑為當前 worktree 路徑下的檔案（即路徑必須以 worktree 路徑為前綴）。嘗試存取 worktree 外部的檔案（包括主工作樹）將被權限系統擋下，除非有顯式批准（如 `--add-dir` 或權限規則明確允許）。
- FR-189-05（ExitWorktree 行為）：執行後將工作目錄恢復為調用 `EnterWorktree` 前的原始目錄；然後移除對應的 worktree 目錄（即刪除 `.claude/worktrees/<name>` 整個目錄）。在移除前，檢查 worktree 內是否有未提交的變更（僅暫存區或工作區）或未推送的 commit：若有則詢問使用者是否仍要移除（提示將遺失未提交的工作）；使用者確認後才執行刪除。若使用者取消則保持 worktree 不變。
- FR-189-06（風險 worktree 權限）：從 v2.1.327 行為起，若 worktree 內有未提交的變更或未推送的 commit，則標記為“有風險”；移除如此 worktree 需要額外權限（即不能靜默刪除）。此權限檢查依據 `permissions.blockWritesOutsideWorkingDirectories` ？實際上應為新增權限規則（如 `permissions.allowRiskyWorktreeRemoval`），但為簡化，可將此行為視為需要 `Edit` 權限於 worktree 目錄本身（因為刪除目錄是寫操作）。實作上可在移除前檢查是否有未提交變更（透過 `git status --porcelain` 在 worktree 內），若有則要求 `Edit` 權限於 worktree 路徑。
- FR-189-07（worktree.baseRef 設定）：讀取用戶設定（`~/.claude/settings.json`）中的 `worktree.baseRef` 欄位，可為 `fresh` 或 `head`；未設定則預設為 `fresh`。
- FR-189-08（`.worktreeinclude` 檔案）：
  - (a) 用途只有複製檔案。ommd 以任何途徑建立新 worktree 後（`EnterWorktree`、`--worktree`（REQ-055）、子代理的 `isolation: "worktree"`），讀取主工作樹根目錄的 `.worktreeinclude`，依 `.gitignore` 語法（含註解、空白行、`!` 例外）比對，把符合樣式**且**被 git 忽略的檔案複製到新 worktree 的相同相對路徑。切換至既有 worktree 時不複製。
  - (b) 已追蹤的檔案，以及未追蹤但沒有被忽略的檔案，都不複製。
  - (c) 來源與目的地都必須在各自的工作樹內；絕對路徑與 `..` 不會比對到工作樹外的檔案。符號連結不跟隨，也不複製（ommd 自訂）。
  - (d) 檔案權限保留。單一檔案複製失敗時警告並繼續，worktree 仍可使用（ommd 自訂）。
  - (e) **此檔案不得放寬任何讀寫限制**，FR-189-04、FR-189-09、FR-189-10 的判定不讀取它，不論它位於主工作樹或 worktree。
  - 任務分工：移除現有放行規則為 D-171；複製功能為 SA-189。
- FR-189-09（worktree 隔離強制）：預設會阻擋任何 Edit/Write/Bash 命令將目標設為主工作樹的路徑（即工作樹外的檔案），除非有顯式批准（如 `--add-dir` 或權限規則明確允許）。此行為與 FR-189-04 重疊，實作上可視為一個更嚴格的預設規則：worktree 內部的工具呼叫預設禁止存取工作樹外的檔案，除非顯式允許。
- FR-189-10（blockWritesOutsideWorkingDirectories 權限）：讀取用戶設定中的 `permissions.blockWritesOutsideWorkingDirectories` 布林值；若為 true，則整體封鎖所有寫入工作樹外的檔案嘗試（包括編輯、建立檔案、刪除等），無論是否在 worktree 內部或外部。此權限優先於 worktree 內部的隔離規則（即即使在 worktree 內部也不能寫入外部檔案）。
- FR-189-11（TUI 呈現）：`EnterWorktreeTool` 呼叫結果顯示為 `● EnterWorktreeTool(<name|path>)`，結果以 `⎿` 縮排顯示前幾行＋`… +N lines`（例如顯示建立的 worktree 路徑與分支名）。`ExitWorktreeTool` 呼叫結果顯示為 `● ExitWorktreeTool`，結果以 `⎿` 縮排顯示前幾行＋`… +N lines`（例如顯示「已回到原始工作目錄」或「已移除 worktree <name>」）。
- FR-189-12（非互動模式）：`-p` 模式下，工具仍可執行並回傳結構化結果（JSON），不依賴 TUI。
- FR-189-13（權限）：`EnterWorktreeTool` 及 `ExitWorktreeTool` 需要適當的權限（建立 worktree 需要對 `.claude/worktrees/` 目錄的寫入權限；切換至既有 worktree 需要對該 worktree 路徑的讀取權限；worktree 內部的存取依據 Edit/Read 權限；移除 worktree 需要對 worktree 目錄的寫入權限）。`KNOWN_TOOLS` 新增 `enterworktree`、`exitreeworktree` tokens（視需要）；`deny` 規則可整體停用。
- FR-189-14（subagent）：subagent 內觸發 EnterWorktree／ExitWorktree 工具時，結果冒泡至主 session TUI 上呈現（與 permission prompt 同通道）。
- FR-189-15（hooks）：`PreToolUse` matcher 可匹配 `EnterWorktreeTool`、`ExitWorktreeTool`（沿用現有 hook 機制）。
- FR-189-16（worktree 路徑的符號連結，2026-12-23 新增，任務 D-228）：`is_inside_worktrees_dir` 判定 `path` 是否位於 `.claude/worktrees/` 內時，必須以解析符號連結後的實際路徑比對（`path` 與 `.claude/worktrees/` 都 canonicalize 後再判斷前綴），不得只做文字正規化。`.claude/worktrees/` 內指向該目錄外部的符號連結，視為位於外部，須依 FR-189-04 取得顯式允許（非互動 `-p` 一律拒絕）。與沙箱是否啟用無關。
  - **`.claude` 或 `.claude/worktrees` 本身是符號連結（lead 追加，PM 2026-12-23 採用，從嚴）：** 只比對 `path` 與 `.claude/worktrees` 兩邊解析後的前綴不夠——repo 可提交一條把 `.claude` 或 `.claude/worktrees` 指到專案外的符號連結，兩邊解析後仍落在同一個專案外位置、前綴相符，於是繞過本條、`-p` 直接進入專案外。因此**解析後的 `.claude/worktrees` 必須仍在解析後的 git 庫根目錄（`git rev-parse --show-toplevel`）之內**；不在其內時，其下的所有 worktree 一律視為外部，依 FR-189-04 取得顯式允許、`-p` 拒絕。
  - **建立新 worktree（FR-189-02）套用同一判斷：** 以 `name` 建立時，解析後的 `.claude/worktrees/worktree-<name>` 的父鏈若已不在 toplevel 內，拒絕建立（避免經連結寫到專案外），不建立目錄。
  - **情況 C（`name` 建立遇預置連結，lead git 實測）：** repo 事先把 `.claude/worktrees/worktree-<名稱>` 放成指向專案外的連結時，現行在 `create_dir_all` 與 `git worktree add` 之前不檢查，`git worktree add` 可回傳 0、worktree 建在專案外。必修：**建立前以解析後的完整目標判斷**（`.claude/worktrees` 可能尚不存在時，解析最深的既存祖先再接回其餘部分，與 `worktree_access.rs::canonicalize_target` 共用），`worktree-<名稱>` 的完整目標不在解析後的 git toplevel 內就直接拒絕；名稱含 `/` 時中間層是連結也要擋。拒絕時專案外**不得產生任何目錄或檔案，也不得留下新分支**；不詢問。
  - **情況 D（`--worktree`／REQ-055，lead git 實測）：** `--worktree [name]`（`oh-my-moda-cli/src/setup.rs::setup_worktree`）用的 `.ommd-worktrees/<名稱>` 套用同一判斷；其後以 `worktree_access::write_state` 寫狀態檔到 `.claude/worktrees/`，故建立前也要確認**狀態檔目錄在庫根內**（以 `state_dir()` 的庫根比對，不是 linked worktree 的 toplevel），不在就拒絕、不留 worktree 與分支。
  - **狀態檔不得寫到專案外（PM ed6629f1c）：** 互動模式使用者同意進入外部 worktree、而 `.claude/worktrees` 解析後在專案外時，照常進入但**不寫狀態檔**，並於結果訊息說明 `ExitWorktree` 無法自動回到原目錄；此時 `current_worktree_root()` 改由目前目錄判斷，寫入隔離仍有效。
  - **共用判斷：** C、D 與前述前綴、父層連結判斷共用同一個函式（放 `oh-my-moda-agent/src/tool/worktree_access.rs`），兩個呼叫端（`EnterWorktreeTool`、`setup_worktree`）不得各寫一份。
  - **理由：** `.claude`／`.claude/worktrees` 連結由 repo 內容控制，屬不可信輸入（比照 `.worktreeinclude` FR-189-08 (e) 與資料夾信任）。CC 若較寬鬆（見驗收對照），ommd 仍採較嚴。

# 非功能需求

- NFR-189-01：不破壞對話流——工具執行期間，渲染不閃爍、不遺失已輸入內容；結果回傳後 TUI 狀態（status line、計畫等）完整恢復。
- NFR-189-02：效能——單次 `git worktree add` 或 `git worktree remove` 操作應在 2 秒內完成（視網路與磁碟速度而定）；工作目錄切換即時。
- NFR-189-03：不新增重依賴——僅透過 `git` 指令（依賴已安裝的 git）實作 worktree 功能，不引入第三方 git 庫。
- NFR-189-04：錯誤訊息明確：於無效參數、工作樹不存在、權限不足、嘗試存取工作樹外檔案等情況下，回傳 error result 並提供具體原因字串。

# 非目標（本 REQ 不做）

- 工作樹的自動備份或雲端同步。
- 工作樹間的自動合併或衝突解決（僅提供建立與清除）。
- 多重工作樹的同時顯示或比較功能（僅能一次處於一個工作樹）。
- 工作樹的名稱自動生成或基於票號的命名 convention。

# 驗收條件（可測試）

- AC-189-01：在乾淨的 git 工作目錄（無未提交變更）中呼叫 `EnterWorktreeTool({name: "feature-x"})` → TUI 顯示工具標題，結果以 `⎿` 縮排顯示前幾行＋`… +N lines`（例如顯示「已建立 worktree：/home/ubuntu/Workspace/oh-my-moda-wt/REQ-189-worktree-tools-swe-1/oh-my-moda」與分支名 `worktree-feature-x`）。檢查 `.claude/worktrees/feature-x` 目錄存在且為有效 git worktree，分支名為 `worktree-feature-x`。
- AC-189-02：在同一 session 中呼叫 `ExitWorktreeTool` → TUI 顯示工具標題，結果以 `⎿` 縮排顯示前幾行＋`… +N lines`（例如顯示「已回到原始工作目錄」），且當前工作目錄恢復為呼叫 `EnterWorktreeTool` 前的目錄；原先建立的 worktree 目錄被移除（`.claude/worktrees/feature-x` 不再存在）。
- AC-189-03：建立 worktree 後，在 worktree 內部嘗試編輯位於主工作樹外的檔案（例如 `Edit /home/ubuntu/Workspace/oh-my-moda/README.md`） → 權限被拒絕，回傳 error result，訊息含「權限不足」或「禁止寫入工作樹外」字樣。
- AC-189-04：將 `.claude/worktrees/` 外部的路徑（例如 `/tmp/test`) 作為 `path` 參數呼叫 `EnterWorktreeTool({path: "/tmp/test"})` → 若該路徑不是有效的 git worktree，則回傳 error result；若是有效 worktree 則需要額外權限批准（此時應該被擋下，因未設定允許路徑）。
- AC-189-05：在 worktree 內有未提交變更的情況下呼叫 `ExitWorktreeTool` → TUI 顯示詢問訊息（例如「工作樹內有未提交變更，是否仍要移除？[y/N]」），使用者輸入 `y` 後才移除 worktree；輸入 `n` 或其他則保持 worktree 不變。
- AC-189-06：設定 `worktree.baseRef: "head"` 後呼叫 `EnterWorktreeTool({name: "test-head"})` → 建立的 worktree 分支基礎為當前 HEAD（可透過 `git -C <worktree> merge-base HEAD worktree-test-head` 驗證）。
- AC-189-07（複製）：主工作樹有被忽略的 `.env`、`config/secrets.json`（假值）與 `debug.log`、未忽略且未追蹤的 `new.txt`、已追蹤的 `a.txt`；`.worktreeinclude` 為 `.env`、`config/secrets.json`、`new.txt`、`a.txt` 四行。以 `EnterWorktree` 與 `--worktree` 各建立一次（子代理隔離落地後加測一次）→ 每次 `.env` 與 `config/secrets.json` 內容相同，`debug.log` 與 `new.txt` 不存在，`a.txt` 為 git 簽出的版本。
- AC-189-12（不放寬限制，D-171）：同一 repo 有 w1、w2 兩個 linked worktree，在 w1 內以 bypassPermissions 執行。w1 與主工作樹根目錄的 `.worktreeinclude` 內容依序為 `/`、w2 的絕對路徑、`../w2`、`*`，各執行一次 → Write 與 Edit 寫入 w2 都被拒絕，w2 內容不變；寫入 w1 內照常成功；結果與沒有此檔時相同。
- AC-189-08：設定 `permissions.blockWritesOutsideWorkingDirectories: true` → 在 worktree 內部嘗輯編輯主工作樹外的檔案（例如 `Edit ../README.md`） → 權限被拒絕，回傳 error result。
- AC-189-09：`-p` 模式下呼叫 EnterWorktreeTool／ExitWorktreeTool → 回傳 JSON 結果（含 operation、success、path 等），無 panic、無掛起。
- AC-189-10：`Permission.deny` 加入 EnterWorktreeTool／ExitWorktreeTool → 呼叫被拒（沿用 deny 路徑）；未 deny → 無 permission prompt（依據具體權限需求而定）。
- AC-189-11：subagent 內觸發 EnterWorktreeTool → 結果出現在主 session TUI；主 session 完成後 subagent 收到結果並繼續。
- AC-189-13（FR-189-16，D-228；重現 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-226/t3.py`）：專案 repo 內 `.claude/worktrees/evil` 為符號連結，指向專案外的有效 git worktree。`-p`：`EnterWorktreeTool` `path=.claude/worktrees/evil` → **拒絕**（等同外部 worktree），工作目錄不變（修正前切換到專案外，`pwd` 落在該外部 worktree）。對照：同一外部目標以絕對路徑傳入 → 一樣拒絕；`.claude/worktrees/` 內的真實 worktree → 照常進入。
- AC-189-14（FR-189-16 父層連結，D-228 lead 追加；重現 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-228/t228.py`）：repo 內 (a) `.claude` 整個是指向專案外的符號連結、(b) `.claude/worktrees` 是指向專案外的符號連結，各含一個有效 worktree。`-p`：`EnterWorktreeTool path=.claude/worktrees/evil` → 兩種都**拒絕**（解析後的 `.claude/worktrees` 不在 git toplevel 內，視為外部），工作目錄不變（修正前兩種都進入專案外，`pwd` 落在 `outside/...`）。建立新 worktree：`.claude`／`.claude/worktrees` 解析後在專案外時 → 拒絕建立、不在專案外產生目錄。對照：`.claude`、`.claude/worktrees` 都在 toplevel 內的真實目錄 → 照常進入與建立。
- AC-189-15（FR-189-16 情況 C，D-228 lead 追加）：repo 內預置 `.claude/worktrees/worktree-evil` 為指向專案外有效目標的符號連結。`-p`：`EnterWorktreeTool name=evil` → **拒絕**（解析後目標不在 git toplevel 內），專案外不產生任何目錄或檔案、**不留下 `worktree-evil` 分支**（現行會建在專案外或留下殘分支）。名稱含 `/`（中間層為連結指向專案外）→ 同樣拒絕。對照：`name` 正常（父鏈都在 toplevel 內）→ 照常在 `.claude/worktrees/worktree-<name>` 建立。
- AC-189-16（FR-189-16 情況 D，D-228 lead 追加；與 REQ-055 `--worktree` 交叉）：`--worktree evil` 的 `.ommd-worktrees` 為指向專案外的連結 → **拒絕**，專案外不產生 worktree 與分支。`.claude/worktrees`（狀態檔目錄）解析後在專案外 → 建立前拒絕；互動模式使用者同意進入外部 worktree 時 → 照常進入但不寫狀態檔、訊息說明 `ExitWorktree` 無法自動回原目錄，且無狀態檔時寫入隔離仍有效（另加測試）。狀態檔目錄以 `state_dir()` 庫根比對，非 linked worktree toplevel。

# 開放問題

- OQ-1【Lead】：是否應該允許 `EnterWorktreeTool` 在不提供 `name` 也不提供 `path` 時，預設使用當前目錄的 basename 作為工作樹名稱？建議不採用，必須明確參數。
- OQ-2【PM】：工作樹建立成功後，是否應該自動切換至該 worktree（即自動執行工作目錄切換）？建議不自動切換，僅回傳資訊讓使用者自行決定是否使用 `cd` 或後續工具。
- OQ-3【Lead】：是否應該支援 `EnterWorktreeTool` 的 `path` 參數接受相對路徑（相對於當前工作目錄）？建議支援，並透過 `fs::canonicalize` 解析為絕對路徑後再驗證。
- OQ-4【已決，依 CC 文件】：`.worktreeinclude` 採 `.gitignore` 語法，因此支援註解與空白行。

# 相依

- REQ-001（內建工具框架）
- REQ-154（互動 TUI／回合渲染）
- REQ-153（權限模式）
- REQ-116（deny 規則驗證）
- 程式碼：`crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs`、`crates/oh-my-moda-agent/src/tool/exit_worktree_tool.rs`（新）、`crates/oh-my-moda-cli`（TUI 呈現、git 工作樹操作呼叫）、`crates/oh-my-moda-config`（`worktree.baseRef`、`permissions.blockWritesOutsideWorkingDirectories` 解析與驗證）、`crates/oh-my-moda-config/src/permission_rules.rs`（新增 `enterworktree`、`exitreeworktree` tokens）。

# 建議里程碑

待 PM 裁決（建議 M3，與 REQ-186／REQ-187 同批）。本 REQ 為規格，不構成實作授權；派工由 Lead 决定。

# 變更紀錄

- 2026-12-07：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（EnterWorktree／ExitWorktree 工具節）與 worktrees 頁面（2026-12-05 讀取）。ommd 現況：無 EnterWorktree／ExitWorktree 工具實作、無相關 token、無 worktree 建立或清理功能、無 `.claude/worktrees/` 慣例、無 worktree.baseRef、.worktreeinclude、blockWritesOutsideWorkingDirectories 設定。
- 2026-12-23：新增 FR-189-16、AC-189-13（D-228；`.claude/worktrees/` 內符號連結可把工作目錄切到專案外，#716 建置實測重現）。
- 2026-12-23：FR-189-16 補父層連結（lead 追加，PM 採用，從嚴）：`.claude`／`.claude/worktrees` 本身為連結時，解析後的 `.claude/worktrees` 須在 git toplevel 內，否則視為外部、`-p` 拒絕；建立新 worktree 同判。新增 AC-189-14。#716 建置實測兩種父層連結都繞過現行判定。
- 2026-12-23：FR-189-16 再補情況 C（`name` 建立遇預置外部連結）、D（`--worktree`／REQ-055 的 `.ommd-worktrees` 外部連結、狀態檔不得寫專案外）（lead 再追加，PM ed6629f1c 採用）：建立前以解析後完整目標判斷、不在 toplevel 內直接拒絕、專案外不產生任何內容也不留新分支；共用同一判斷函式。新增 AC-189-15、16（16 與 REQ-055 交叉）。
- 2026-12-23：依 PM 審查更正 `.worktreeinclude`（D-171）。初版誤寫為「允許存取的額外路徑清單」，CC 的用途是把被忽略的檔案複製到新 worktree。修訂 CC 行為要點、FR-189-08、AC-189-07、OQ-4，新增 AC-189-12；FR-189-08 (a)、AC-189-07 涵蓋 `--worktree` 與子代理的 worktree。PM 實測三版：內容為 `/` 或絕對路徑時，現行程式會關閉 worktree 寫入隔離。
