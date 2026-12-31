# 功能說明

Claude Code 提供內建的 git worktree 工具，使使用者能在當前 session 中建立、切換和清理 git worktree，而不離開終端。`EnterWorktree` 工具可依參數建立新 worktree（預設路徑 `.claude/worktrees/<name>/` 建立分支 `worktree-<name>`）或切換至既有 worktree（透過 `path` 參數），但指向 `.claude/worktrees/` 外的路徑需要額外批准；進入 worktree 後，檔案工具不能寫入主工作樹（防止誤寫，FR-189-22～25）。`ExitWorktree` 工具回到原始工作目錄，依參數保留或移除 worktree；有未提交的檔案或 commit 時，須明確指定才會移除（FR-189-26）。此外，還有 `worktree.baseRef`（fresh/head）設定、`.worktreeinclude` 檔案、worktree 隔離強制（阻擋檔案工具寫入主工作樹，以及 Bash 把 git 導向主工作樹）、以及 `permissions.blockWritesOutsideWorkingDirectories` 可整體停用寫入工作樹外的檔案。

# Claude Code 行為要點（來源：https://code.claude.com/docs/en/tools-reference、https://code.claude.com/docs/en/worktrees（2026-12-05 讀取））

- `EnterWorktree`：
  - 無參數：在 `.claude/worktrees/` 目錄下建立子目錄 `worktree-<name>`，並在此路徑上建立 git worktree，分支名稱為 `worktree-<name>`（基礎分支為當前 HEAD）。
  - `path=<existing_worktree_path>`：切換至既有的 worktree 路徑（該路徑必須是有效的 git worktree）。
  - 若 `path` 指向 `.claude/worktrees/` 外部的目錄，則需要額外的權限批准（類似於 `--add-dir` 或權限規則）。
  - worktree 內部的檔案存取：讀取不受限制；寫入的限制見「worktree 隔離強制」。
- `ExitWorktree`：
  - `action`（必填）：`keep` 回到原始目錄並保留 worktree 與分支；`remove` 另外移除兩者。`discard_changes`（選填）：有未提交檔案或 commit 時，必須為 `true` 才會移除。〔實測 2.1.357〕
  - 沒有變更的 worktree：直接移除，連同分支，不詢問。
  - 有未提交的檔案、未追蹤的檔案或 commit：沒有 `discard_changes: true` 時拒絕並列出數量；被忽略的檔案不算。
  - 從 v2.1.327 起，`discard_changes: true` 在 default、acceptEdits 模式仍需使用者核准；`-p` 沒有允許規則時拒絕。
- `worktree.baseRef`：可設定為 `fresh`（總是從基礎分支的最新狀態建立）或 `head`（基於當前 HEAD）。
- `.worktreeinclude`：放在專案根目錄，採 `.gitignore` 語法。建立 worktree 時，把「符合樣式且被 git 忽略」的檔案（例如 `.env`）從主工作樹複製到新 worktree；已被 git 追蹤的檔案不複製。它不影響任何存取權限。【來源：https://code.claude.com/docs/en/worktrees 「Copy gitignored files into worktrees」（2026-12-23 讀取）】
- worktree 隔離強制：只適用以 `--worktree` 或 `EnterWorktree` 進入的會話。檔案工具不得寫入主工作樹；Bash 只擋把 git 導向主工作樹的命令，以及目前目錄在主工作樹的命令，一般的檔案寫入不擋。`--add-dir` 與允許規則都不能放行。【來源：worktrees「How Claude Code enforces isolation」與 2.1.357 實測，見「寫入隔離與離開參數：實測」】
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
- FR-189-02（建立新 worktree）：當僅提供 `name` 時，在 `.claude/worktrees/` 目錄下建立子目錄 `<name>`（分支 `worktree-<name>`）（若目錄不存在則自動建立），並在此路徑上執行 `git worktree add -b worktree-<name> <base>`，其中 `<base>` 依據 `worktree.baseRef` 設定：`fresh` 有遠端時使用 `origin/<預設分支>`（不含本機領先的 commit），**沒有遠端時使用當前 HEAD**（不退到本機 `main`／`master`；照 CC 2.1.358 實測，PM 2027-01-01）；`head` 使用當前 HEAD。`isolation: worktree` 用同一規則。若 `.claude/worktrees/` 不存在則先建立。
- FR-189-03（切換既有 worktree）：當提供 `path` 時，驗證該路徑是否為有效的 git worktree（包含 `.git` 目錄與工作樹連結）；若有效則將當前工作目錄切換至該路徑；若路徑位於 `.claude/worktrees/` 外部，則需要使用者核准，見 FR-189-13。
- FR-189-04（worktree 內部存取限制，2026-12-24 改寫，D-250）：讀取不受隔離限制，走一般權限流程（D-032）。寫入的限制見 FR-189-22～25。原條文「僅允許 worktree 內的路徑，可由 `--add-dir` 或權限規則放行」與 CC 不符，取消。
- FR-189-05（ExitWorktree 行為，2026-12-24 改寫，D-249）：回到進入前的目錄，並依參數保留或移除 worktree，見 FR-189-26。
- FR-189-06（移除有變更的 worktree，2026-12-24 改寫，D-249）：見 FR-189-26。不新增設定，也不使用 `Edit` 權限代替。
- FR-189-07（worktree.baseRef 設定）：讀取用戶設定（`~/.claude/settings.json`）中的 `worktree.baseRef` 欄位，可為 `fresh` 或 `head`；未設定則預設為 `fresh`。
- FR-189-08（`.worktreeinclude` 檔案）：
  - (a) 用途只有複製檔案。ommd 以任何途徑建立新 worktree 後（`EnterWorktree`、`--worktree`（REQ-055）、子代理的 `isolation: "worktree"`），讀取主工作樹根目錄的 `.worktreeinclude`，依 `.gitignore` 語法（含註解、空白行、`!` 例外）比對，把符合樣式**且**被 git 忽略的檔案複製到新 worktree 的相同相對路徑。切換至既有 worktree 時不複製。
  - (b) 已追蹤的檔案，以及未追蹤但沒有被忽略的檔案，都不複製。
  - (c) 來源與目的地都必須在各自的工作樹內；絕對路徑與 `..` 不會比對到工作樹外的檔案。符號連結不跟隨，也不複製（ommd 自訂）。
  - (d) 檔案權限保留。單一檔案複製失敗時警告並繼續，worktree 仍可使用（ommd 自訂）。
  - (e) **此檔案不得放寬任何讀寫限制**，FR-189-04、FR-189-09、FR-189-10 的判定不讀取它，不論它位於主工作樹或 worktree。
  - 任務分工：移除現有放行規則為 D-171；複製功能為 SA-189。
- FR-189-09（worktree 隔離強制，2026-12-24 改寫，D-250）：見 FR-189-22～25。寫入 repo 以外的位置（`/tmp`、其他 repo）不屬於隔離，走一般權限流程。
- FR-189-10（blockWritesOutsideWorkingDirectories 權限）：讀取用戶設定中的 `permissions.blockWritesOutsideWorkingDirectories` 布林值；若為 true，則整體封鎖所有寫入工作樹外的檔案嘗試（包括編輯、建立檔案、刪除等），無論是否在 worktree 內部或外部。此權限優先於 worktree 內部的隔離規則（即即使在 worktree 內部也不能寫入外部檔案）。
- FR-189-11（TUI 呈現）：`EnterWorktreeTool` 呼叫結果顯示為 `● EnterWorktreeTool(<name|path>)`，結果以 `⎿` 縮排顯示前幾行＋`… +N lines`（例如顯示建立的 worktree 路徑與分支名）。`ExitWorktreeTool` 呼叫結果顯示為 `● ExitWorktreeTool`，結果以 `⎿` 縮排顯示前幾行＋`… +N lines`（例如顯示「已回到原始工作目錄」或「已移除 worktree <name>」）。
- FR-189-12（非互動模式）：`-p` 模式下，工具仍可執行並回傳結構化結果（JSON），不依賴 TUI。
- FR-189-13（權限，2026-12-24 改寫，D-095，照 CC）：是否需要核准依動作決定，不以整個工具決定。

  | 動作 | default、acceptEdits、plan | dontAsk | bypassPermissions | auto |
  |---|---|---|---|---|
  | 以 `name` 建立並進入 | 直接執行 | 直接執行 | 直接執行 | 直接執行 |
  | 以 `path` 進入 `.claude/worktrees/` 內登記的 worktree | 直接執行 | 直接執行 | 直接執行 | 直接執行 |
  | 以 `path` 進入 `.claude/worktrees/` 外（7e） | 核准 | 拒絕 | 核准（ommd 自訂，CC 直接執行） | 詢問本機使用者（FR-189-13 末段） |
  | `keep`，不論有沒有變更 | 直接執行 | 直接執行 | 直接執行 | 直接執行 |
  | `remove`，沒有變更 | 直接執行 | 直接執行 | 直接執行 | 直接執行 |
  | `remove`，有變更，沒有 `discard_changes: true`（7f） | 拒絕（FR-189-26） | 拒絕 | 拒絕 | 詢問本機使用者（FR-189-13 末段） |
  | `remove`，有變更，加上 `discard_changes: true`（7f） | 核准 | 拒絕 | 直接執行 | 詢問本機使用者（FR-189-13 末段） |

  - `-p` 需要核准時一律視為拒絕。內外的判斷依 FR-189-16，登記的檢查依 FR-189-20，兩者都在核准之前。
  - **規則優先：** `deny` 規則使工具不可用；`ask` 規則命中時，表中「直接執行」的動作也要核准，包含 plan 與 bypassPermissions。
  - **允許規則：** `ExitWorktreeTool` 的允許規則可免除有變更的 `remove` 的核准，plan、dontAsk 也適用。`EnterWorktreeTool` 的允許規則、`additionalDirectories` 不能免除進入外部 `path` 的核准。
  - 每次呼叫最多詢問一次。外部 `path` 的詢問須說明會改變工作目錄與可寫入的範圍，並會載入該處的專案設定；不得先出現一般的工具核准，再出現一次 `[y/N]`。
  - **plan 模式：** CC 預設把有變更的 `remove` 交給 `auto` 的安全檢查；檢查無法使用時，互動模式改為詢問，`-p` 拒絕。設定 `useAutoModeDuringPlan: false` 時與 default 相同。ommd 的 plan 模式沒有這項檢查（REQ-203），因此與 default 相同。
  - **`auto` 模式（2026-12-24，PM 裁決 REGRESS-37f7cf48f Q3）：** 表中 7e（以 `path` 進入 `.claude/worktrees/` 外）與 7f（移除有變更的 worktree，不論是否有 `discard_changes`）一律詢問本機使用者，不交給分類器，也不以分類器結果放行或拒絕。互動模式顯示詢問；`-p` 與 FR-189-13 其他需要核准的情形相同，視為拒絕。其餘直接執行的動作不受影響。依 REQ-289 FR-289-05，分類器只審查其他需要核准的動作；7e、7f 不在其內（CC 未實測）。
- FR-189-14（subagent）：subagent 內觸發 EnterWorktree／ExitWorktree 工具時，結果冒泡至主 session TUI 上呈現（與 permission prompt 同通道）。
- FR-189-15（hooks）：`PreToolUse` matcher 可匹配 `EnterWorktreeTool`、`ExitWorktreeTool`（沿用現有 hook 機制）。
- FR-189-16（worktree 路徑的符號連結，2026-12-23 新增，任務 D-228）：`is_inside_worktrees_dir` 判定 `path` 是否位於 `.claude/worktrees/` 內時，必須以解析符號連結後的實際路徑比對（`path` 與 `.claude/worktrees/` 都 canonicalize 後再判斷前綴），不得只做文字正規化。`.claude/worktrees/` 內指向該目錄外部的符號連結，視為位於外部，須依 FR-189-04 取得顯式允許（非互動 `-p` 一律拒絕）。與沙箱是否啟用無關。
  - **`.claude` 或 `.claude/worktrees` 本身是符號連結（lead 追加，PM 2026-12-23 採用，從嚴）：** 只比對 `path` 與 `.claude/worktrees` 兩邊解析後的前綴不夠——repo 可提交一條把 `.claude` 或 `.claude/worktrees` 指到專案外的符號連結，兩邊解析後仍落在同一個專案外位置、前綴相符，於是繞過本條、`-p` 直接進入專案外。因此**解析後的 `.claude/worktrees` 必須仍在解析後的 git 庫根目錄（`git rev-parse --show-toplevel`）之內**；不在其內時，其下的所有 worktree 一律視為外部，依 FR-189-04 取得顯式允許、`-p` 拒絕。
  - **建立新 worktree（FR-189-02）套用同一判斷：** 以 `name` 建立時，解析後的 `.claude/worktrees/<name>` 的父鏈若已不在 toplevel 內，拒絕建立（避免經連結寫到專案外），不建立目錄。
  - **情況 C（`name` 建立遇預置連結，lead git 實測）：** repo 事先把 `.claude/worktrees/worktree-<名稱>` 放成指向專案外的連結時，現行在 `create_dir_all` 與 `git worktree add` 之前不檢查，`git worktree add` 可回傳 0、worktree 建在專案外。必修：**建立前以解析後的完整目標判斷**（`.claude/worktrees` 可能尚不存在時，解析最深的既存祖先再接回其餘部分，與 `worktree_access.rs::canonicalize_target` 共用），`worktree-<名稱>` 的完整目標不在解析後的 git toplevel 內就直接拒絕；名稱含 `/` 時中間層是連結也要擋。拒絕時專案外**不得產生任何目錄或檔案，也不得留下新分支**；不詢問。
  - **情況 D（`--worktree`／REQ-055，lead git 實測）：** `--worktree [name]`（`oh-my-moda-cli/src/setup.rs::setup_worktree`）用的 `.claude/worktrees/<名稱>`（分支 `worktree-<名稱>`；舊的 `.ommd-worktrees/<名稱>` 沿用時亦同）套用同一判斷。（原有「狀態檔目錄須在庫根內」的檢查，在 D-235 將狀態檔移出 repo 後取消，見 FR-189-17。）
  - **狀態檔位置改依 FR-189-17（D-235，取代 PM ed6629f1c 的「進入外部 worktree 時不寫狀態檔」）：** 狀態檔不再放在 repo 內，與 `.claude/worktrees` 指向何處無關。使用者同意進入外部 worktree 時照常記錄，`ExitWorktree` 可以回到原目錄。D-235 合入前，維持 D-228 的做法。
  - **共用判斷：** C、D 與前述前綴、父層連結判斷共用同一個函式（放 `oh-my-moda-agent/src/tool/worktree_access.rs`），兩個呼叫端（`EnterWorktreeTool`、`setup_worktree`）不得各寫一份。
  - **理由：** `.claude`／`.claude/worktrees` 連結由 repo 內容控制，屬不可信輸入（比照 `.worktreeinclude` FR-189-08 (e) 與資料夾信任）。CC 若較寬鬆（見驗收對照），ommd 仍採較嚴。
- FR-189-17（worktree 狀態的位置，2026-12-24 新增，任務 D-235）：狀態由 ommd 自己保管，不採信 repo 內的任何檔案。
  - **位置：** `$HOME/.local/state/ommd/worktrees/<會話 id>.json`，與沙箱登記檔（FR-073-23）使用同一個上層目錄，只看 `HOME`，不看 `XDG_STATE_HOME`。目錄 0700、檔案 0600，以暫存檔改名寫入。沙箱內一律唯讀，`allowWrite` 涵蓋時也一樣。
  - **每個會話一份：** 不同會話不讀取、不覆寫、不刪除彼此的狀態；唯一例外是 `/clear`（FR-189-21）。fork 出的會話不繼承。執行中的會話以行程內的狀態為準，檔案只供 resume 使用；不保存會話時只留在行程內。
  - **內容：** 庫的 git common dir、worktree 與原目錄，都是解析後的絕對路徑；另記錄進入方式：ommd 建立（`name`、`--worktree`）或切換到既有的（`path`）。
  - **舊位置：** `.claude/worktrees/.enter_worktree_state.json` 不讀取、不寫入、不搬移、不刪除，存在時只寫 debug log。
  - **檔案不可信時視為沒有狀態：** 是符號連結、擁有者不是目前使用者、格式錯誤，或含相對路徑。
  - **寫入失敗：** 照常進入，並警告「resume 後無法以 ExitWorktree 離開」。
- FR-189-18（使用狀態前的驗證，D-235）：每次使用前都要驗證，不只在載入時。
  - **條件：** 目前目錄所屬的庫與記錄相同；worktree 存在，而且與 `git worktree list --porcelain` 中的一筆 linked worktree 完全相同。主工作樹、bare 庫與子目錄都不算。
  - **寫入隔離：** 目前目錄在 linked worktree 內時，一律以該 worktree 為準。不在其中時（例如從主工作樹 resume），才採用通過驗證的狀態。狀態只能增加限制，不能取代或放寬依目前目錄得出的結果。
  - **`ExitWorktree` 驗證不過：** 回傳錯誤並說明原因；不切換目錄、不移除 worktree，也不刪除狀態。沒有狀態時相同，並說明只能離開本會話進入的 worktree。
  - **例外：** 狀態可信，但 worktree 目錄已被刪除，而且目前目錄因此不存在：回到原目錄並清除狀態，不執行移除。否則會話之後的命令都會失敗（實測）。
  - **移除的對象：** 只移除 ommd 為該會話建立的 worktree。以 `path` 進入的只能以 `keep` 離開；`remove` 回傳錯誤，留在原地（FR-189-26，照 CC）。
  - **移除的方式：** git 命令指定在主工作樹執行，不依賴原目錄。移除失敗時回到原本的 worktree 並保留狀態；現行會停在另一個目錄。原目錄已不存在時改回主工作樹，並告知使用者。
  - **resume 與 `--worktree`（REQ-055）：** 以同一個會話 id 恢復時讀取該會話的狀態，仍可離開。全新的會話不接手先前會話的 worktree；`/clear` 產生的新會話除外（FR-189-21）。
- FR-189-19（寫入隔離與懸空連結，D-235）：寫入目標是連結，或途中有連結時，以連結最終指向的位置判斷，該位置尚不存在也一樣。連結循環、沒有權限等無法解析的情況，一律拒絕。適用 Write、Edit，以及 Bash 命令中現行會檢查的路徑。與 `location.rs` 的解析共用，不得再退回連結本身的路徑。
- FR-189-20（`path` 必須是登記的 worktree，D-235，照 CC）：`EnterWorktreeTool` 的 `path` 解析後，必須與目前庫的 `git worktree list` 中一筆 linked worktree 完全相同。先做這項檢查，再判斷是否需要核准。
  - 下列一律拒絕，錯誤說明「不是本庫登記的 worktree」：一般目錄、worktree 的子目錄、主工作樹、`.git`、bare 庫、放在 `.claude/worktrees/` 內的另一個 repo。
  - 不得只以 `git rev-parse --is-inside-work-tree` 判斷：它在 bare 庫輸出 `false`，但結束碼仍為 0。
- FR-189-21（`/clear` 沿用 worktree，2026-12-24 新增，照 CC 2.1.357 實測）：在 worktree 內執行 `/clear`（含別名）後，新會話沿用目前的 worktree 狀態。
  - **沿用的內容：** 目前目錄、寫入隔離、原目錄與進入方式都不變。適用 `name`、`path`、`--worktree` 三種進入方式。worktree 不因 `/clear` 移除。
  - **離開：** 新會話可用 `ExitWorktree` 離開。以 `name` 或 `--worktree` 進入的可以移除，以 `path` 進入的仍只能保留（FR-189-18）。
  - **狀態檔：** 來源是行程內的狀態，不是讀取舊會話的檔案。新會話以自己的 id 另寫一份，之後 `--resume <新會話 id>` 也能離開。舊會話的檔案不變，因此恢復舊會話後仍可離開。
  - **一方已離開：** 新會話離開並保留 worktree 後，恢復舊會話仍可再離開或移除。新會話已移除 worktree 時，舊會話的狀態驗證不過，依 FR-189-18 處理。
  - 只適用同一行程中的 `/clear`。另外啟動的新會話仍依 FR-189-18，不接手。
- FR-189-22（寫入隔離的適用範圍，2026-12-24 新增，D-250）：依進入 worktree 的方式分兩種。
  - **進入的會話：** 以 `--worktree` 啟動、以 `EnterWorktree` 進入，或由 `/clear` 沿用（FR-189-21），而且目前目錄在該 worktree 內。適用 FR-189-23～25 全部。這種會話產生的子代理相同〔CC 文件，未實測〕。
  - **手動進入的會話：** 使用者自行在 linked worktree 目錄內啟動 ommd。可以寫入主工作樹，只禁止寫入其他 linked worktree（D-028）。CC 在這種情況完全不隔離；禁止寫入其他 worktree 是「ommd 自訂」。
  - 恢復的會話回到 worktree 後（FR-189-27）屬「進入的會話」。沒有回去（FR-189-28）而目前目錄在主工作樹時，只禁止寫入其他 linked worktree。
  - **與 D-034 的關係：** 「可以寫入主工作樹」是 D-034 的裁決，原因是 swe-ommd 要把交接單寫到主工作樹。swe-ommd 屬手動進入，本條不影響它。D-034 當時以「CC 除 deny 規則外一律允許」為依據，對進入的會話不成立（實測 E1）。
  - 這是避免誤寫的保護，不是安全邊界。對外文件維持此說法。
- FR-189-23（檔案工具，D-250，照 CC）：進入的會話以 Write、Edit 寫入下列位置時拒絕。
  - 主工作樹目錄內的任何位置，目前的 worktree 除外。包含被忽略的檔案、`.claude/` 與 `.git/`。
  - 其他 linked worktree，不論位於何處。位於主工作樹目錄外的，CC 不擋；ommd 沿用 D-028，屬「ommd 自訂」。
  - **沒有例外：** `--add-dir`、`additionalDirectories`、允許規則、acceptEdits 與 bypassPermissions 都不能放行（實測）。在詢問核准之前就拒絕，不顯示詢問。
  - 錯誤訊息寫出目前的 worktree，並要求改為編輯 worktree 內的同一個檔案。
  - 路徑先展開 `~`、相對路徑與連結（FR-189-19）再判斷。
- FR-189-24（Bash 寫入檔案，D-250）：
  - **寫入主工作樹：** 不擋，照 CC，走一般權限流程。CC 文件也說明 `cp`、重新導向仍可寫入主工作樹。
  - **寫入其他 linked worktree：** 拒絕，兩種會話都適用。CC 不擋，屬「ommd 自訂」（D-028，OQ-9）。
  - **檢查命令中的每一個寫入目標，** 不是第一個絕對路徑。包括重新導向，以及 `cp`、`mv`、`tee`、`touch`、`mkdir`、`rm` 等指令的目標，涵蓋 `;`、`&&`、管線與子殼層中的每一段。只要有一個目標在其他 worktree，整條命令都不執行。
  - 路徑須處理 `~`、`$HOME`、`${HOME}`、相對路徑，以及前面的 `cd`。
  - **只讀取其他 worktree 的命令不擋。** 現行會誤擋 `cat <w2>/a > mine`。
  - 沿用 `permission/bash_files.rs` 的 `files()`（SA-323、D-223），不另寫解析。該函式略過變數，`$HOME` 的展開只供本檢查使用，不得改變 Read、Edit 規則的判定。取代 `worktree_access.rs` 的 `tool_main_path` 與 `is_write_command` 的 Bash 部分。
  - 腳本內容不檢查，照常執行。寫入目標含變數時只展開 `$HOME`、`${HOME}`；命令內改過 `HOME` 或含其他變數、無法確定目標時，仍拒絕（fail-closed，lead 裁決，「ommd 自訂」）。`bash -c` 的字串沿用 D-289 的寫入目標判定。
- FR-189-25（Bash 中的 git，D-250，照 CC）：進入的會話執行的 git 命令，如果指向主工作樹或另一個 linked worktree，一律拒絕，唯讀的 `status`、`log` 也一樣。
  - **辨認的寫法：** `git -C`、`--git-dir`、`--work-tree`；`GIT_DIR`、`GIT_WORK_TREE`（寫在命令前或以 `export` 設定）；git 之前的 `cd`、`pushd`；`env -C`；子殼層；同一條命令中已指定固定值的變數。
  - **不擋：** 在目前 worktree 執行的 git（包括 `git worktree list`、`git log main`）、指向其他 repo 的 git、腳本內容。
  - **指向無法確定時：** 唯讀 git（含 `worktree list`）不擋；會寫入的 git 維持 D-289 的拒絕。
  - **`bash -c`、`eval`、命令替換內：** 不判定 git 指向哪個庫，沿用 D-289 的寫入目標判定。
  - **已知限制：** 不判斷 `if`、管線等控制流程，變數與目錄依命令文字順序更新。本檢查用於避免誤寫，不是安全邊界。
  - 位於主工作樹目錄外的 linked worktree，CC 不擋；ommd 現行會擋絕對路徑的寫法，維持擋下，屬「ommd 自訂」。
  - 手動進入的會話：指向主工作樹的不擋，指向其他 linked worktree 的仍擋。
  - 訊息說明目前的 worktree，以及 git 命令必須在其中執行。`--add-dir` 與允許規則不能放行。
- FR-189-26（`ExitWorktree` 的參數，2026-12-24 新增，D-249，照 CC）：
  - **`action`（必填）：** `keep` 或 `remove`。沒有提供、其他值或多餘的參數 → 回傳錯誤，不做任何事。
  - **`discard_changes`（選填，布林，預設 `false`）：** 只對 `remove` 有作用，與 `keep` 一起出現時忽略。
  - **`keep`：** 回到原目錄，保留 worktree 與分支，結果說明兩者的位置。有變更時也不詢問，plan 模式也一樣。
  - **`remove`，沒有變更：** 直接移除 worktree 與 ommd 為它建立的分支，不詢問；plan 模式也直接執行。git 拒絕刪除分支時保留分支，並在結果說明。現行不刪除分支，所以離開後不能再以同名進入。
  - **`remove`，有變更而沒有 `discard_changes: true`：** 拒絕，不切換目錄也不移除。錯誤寫出未提交檔案數與 commit 數，並要求先向使用者確認，再以 `discard_changes: true` 重新呼叫，或改用 `keep`。任何權限模式都一樣，包含 bypassPermissions。
  - **變更的定義：** `git status` 列出的已修改與未追蹤檔案，以及原分支沒有的 commit。被忽略的檔案不算。無法判斷時視為有變更。
  - **`remove` 加 `discard_changes: true`，有變更：** default、acceptEdits、plan 模式顯示一般的核准畫面，內容寫出會遺失的數量。使用者拒絕 → 留在 worktree，不移除。bypassPermissions 或有 `ExitWorktreeTool` 允許規則時不詢問。`-p` 需要核准而沒有允許規則 → 拒絕。
  - **`--force`：** 只有在 `discard_changes: true` 且已通過核准時才帶。取代現行的 `[y/N]` 問題，不得同時保留兩種詢問。被 `git worktree lock` 鎖住的仍移除失敗（AC-189-21）。
  - **背景任務：** worktree 內還有背景 Bash 任務在執行時，`remove` 拒絕並列出任務；`discard_changes: true` 可以移除。
  - 工具說明須寫明：只在使用者要求離開時使用，移除有變更的 worktree 前先向使用者確認。
- FR-189-27（resume 回到 worktree，SA-364，2026-12-31）：恢復的會話有 worktree 狀態（FR-189-17）且通過 FR-189-18 驗證時，目前目錄切到該 worktree。
  - **適用：** `--resume <id>`、`--resume` 選單、載入了既有會話的 `--continue`，互動與 `-p` 都一樣；互動模式的 `/resume`；`/teleport` 切換會話時比照 `/resume`（ommd 自訂指令）。
  - **啟動位置：** 主工作樹、其子目錄、同庫的另一個 worktree、該 worktree 本身，都切到記錄的 worktree 根目錄（實測 R1、R7～R9；`sub` 與 w2 同）。
  - **切換後：** 與用 `EnterWorktree` 進入相同：`system/init` 的 `cwd`、Bash、相對路徑、hook 輸入的 `cwd`、狀態列、給模型的環境說明都是 worktree；寫入隔離依 FR-189-23～25；`ExitWorktree` 回到**狀態中記錄的原目錄**，不是這次的啟動目錄。
  - **信任：** 不重新詢問，不提高信任。worktree 與主 checkout 是同一個信任單位（`trust::trust_unit`）。
  - **不切換：** 已用 `ExitWorktree` 離開的會話；`--fork-session`（留在啟動目錄，原會話的狀態不變）。
  - **同時給 `--worktree <名稱>`：** 以 `--worktree` 為準，該會話的狀態改記新的 worktree，下次 resume 回到它（實測 R10）。
- FR-189-28（resume 時狀態不能用）：

  | 情況 | 互動模式 | `-p`、stream-json | 狀態 |
  |---|---|---|---|
  | worktree 目錄不存在 | 提示已不存在，留在啟動目錄繼續 | stderr `Notice:` 後繼續，結束碼照常 | 清除 |
  | 目錄裡的 `.git` 是一個目錄（換成了別的 repo） | 提示拒絕進入的原因，留在啟動目錄繼續 | stderr `Error:`，結束碼 1，不送出任何模型請求 | 清除 |
  | 其他驗證不過（未登記、被換成連結、git 執行失敗、啟動目錄屬於另一個庫） | 提示這次無法確認，留在啟動目錄繼續 | 同上一列 | **保留**，下次 resume 再驗 |

  - 留在啟動目錄時不套用「進入的會話」的隔離，只有 D-028。`ExitWorktree` 依 FR-189-18 回傳錯誤，不切換、不移除。
  - 訊息寫出 worktree 路徑；「清除」時寫明已清除。`-p` 中止時寫明重跑會怎樣（清除：在目前目錄繼續；保留：再次驗證）。
  - `--output-format json`、`stream-json` 中止時，stdout 另有一筆 `result`：`subtype: error_during_execution`，`errors` 是同一段文字，`startup_failure_reason` 為 `worktree_resume_refused`（清除）或 `worktree_unverified`（保留）。
- FR-189-29（互動模式 `/resume` 的目錄）：
  - 目標會話有可用狀態 → 依 FR-189-27 切到它的 worktree。
  - 目標會話沒有狀態，而目前會話是「進入的會話」→ 切回目前狀態記錄的原目錄（已不存在時為主工作樹），解除隔離；目前會話的 worktree 與狀態檔不動。
  - 目標會話的狀態不能用 → 先依上一點離開目前的 worktree，再依 FR-189-28 提示。
  - 目前會話是手動在 worktree 目錄啟動的（沒有狀態）→ 目標沒有狀態時不切換。
- **FR-189-30（`--continue` 依會話目前所在目錄挑選，D-341）：** 會話歸屬於它結束時所在的目錄，不是建立時的目錄。停在 worktree 內結束的會話，只有在該 worktree 內 `--continue` 找得到；`exit`（`keep` 或 `remove`）後結束的會話歸回原目錄。worktree 狀態驗證不過（AC-189-20 的情形）時，歸屬退回建立目錄。`--resume <id>` 不受影響。互動模式與 `-p` 相同。
  - 依據：CC 2.1.358 `-p` 實測（`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/revise-d/out/d341.txt`、`d341-exit.txt`）：在 worktree 內結束 → 主樹 `--continue` 開新會話、worktree 內恢復；同一行程 `EnterWorktree` 後 `ExitWorktree` → 主樹恢復、worktree 內開新會話。互動模式未測。
- AC-189-38（FR-189-30）：主樹啟動、進入 w1 後結束 → 在主樹 `--continue -p` 送出的請求不含原會話的提示，在 w1 內則含。
- AC-189-39（FR-189-30，對照）：同一會話進入 w1 後以 `keep` 離開才結束 → 結果相反：主樹含，w1 內不含。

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
- AC-189-02：在同一 session 中呼叫 `ExitWorktreeTool({action: "remove"})` → TUI 顯示工具標題，結果以 `⎿` 縮排顯示前幾行＋`… +N lines`（例如顯示「已回到原始工作目錄」），且當前工作目錄恢復為呼叫 `EnterWorktreeTool` 前的目錄；原先建立的 worktree 目錄被移除（`.claude/worktrees/feature-x` 不再存在）。
- AC-189-03：由 AC-189-26 取代（2026-12-24，D-250）。
- AC-189-04：將 `.claude/worktrees/` 外部的路徑（例如 `/tmp/test`) 作為 `path` 參數呼叫 `EnterWorktreeTool({path: "/tmp/test"})` → 若該路徑不是有效的 git worktree，則回傳 error result；若是本庫登記的 worktree，則依 FR-189-13 需要核准（`-p` 拒絕）。
- AC-189-05：由 AC-189-30 取代（2026-12-24，D-249）。
- AC-189-06：設定 `worktree.baseRef: "head"` 後呼叫 `EnterWorktreeTool({name: "test-head"})` → 建立的 worktree 分支基礎為當前 HEAD（可透過 `git -C <worktree> merge-base HEAD worktree-test-head` 驗證）。
- AC-189-07（複製）：主工作樹有被忽略的 `.env`、`config/secrets.json`（假值）與 `debug.log`、未忽略且未追蹤的 `new.txt`、已追蹤的 `a.txt`；`.worktreeinclude` 為 `.env`、`config/secrets.json`、`new.txt`、`a.txt` 四行。以 `EnterWorktree` 與 `--worktree` 各建立一次（子代理隔離落地後加測一次）→ 每次 `.env` 與 `config/secrets.json` 內容相同，`debug.log` 與 `new.txt` 不存在，`a.txt` 為 git 簽出的版本。
- AC-189-12（不放寬限制，D-171）：同一 repo 有 w1、w2 兩個 linked worktree，在 w1 內以 bypassPermissions 執行。w1 與主工作樹根目錄的 `.worktreeinclude` 內容依序為 `/`、w2 的絕對路徑、`../w2`、`*`，各執行一次 → Write 與 Edit 寫入 w2 都被拒絕，w2 內容不變；寫入 w1 內照常成功；結果與沒有此檔時相同。
- AC-189-08：設定 `permissions.blockWritesOutsideWorkingDirectories: true` → 在 worktree 內部嘗輯編輯主工作樹外的檔案（例如 `Edit ../README.md`） → 權限被拒絕，回傳 error result。
- AC-189-09：`-p` 模式下呼叫 EnterWorktreeTool／ExitWorktreeTool → 回傳 JSON 結果（含 operation、success、path 等），無 panic、無掛起。
- AC-189-10：`Permission.deny` 加入 EnterWorktreeTool／ExitWorktreeTool → 呼叫被拒（沿用 deny 路徑）；未 deny 時依 FR-189-13，見 AC-189-32。
- AC-189-11：subagent 內觸發 EnterWorktreeTool → 結果出現在主 session TUI；主 session 完成後 subagent 收到結果並繼續。
- AC-189-13（FR-189-16，D-228；重現 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-226/t3.py`）：專案 repo 內 `.claude/worktrees/evil` 為符號連結，指向專案外的有效 git worktree。`-p`：`EnterWorktreeTool` `path=.claude/worktrees/evil` → **拒絕**（等同外部 worktree），工作目錄不變（修正前切換到專案外，`pwd` 落在該外部 worktree）。對照：同一外部目標以絕對路徑傳入 → 一樣拒絕；`.claude/worktrees/` 內的真實 worktree → 照常進入。
- AC-189-14（FR-189-16 父層連結，D-228 lead 追加；重現 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-228/t228.py`）：repo 內 (a) `.claude` 整個是指向專案外的符號連結、(b) `.claude/worktrees` 是指向專案外的符號連結，各含一個有效 worktree。`-p`：`EnterWorktreeTool path=.claude/worktrees/evil` → 兩種都**拒絕**（解析後的 `.claude/worktrees` 不在 git toplevel 內，視為外部），工作目錄不變（修正前兩種都進入專案外，`pwd` 落在 `outside/...`）。建立新 worktree：`.claude`／`.claude/worktrees` 解析後在專案外時 → 拒絕建立、不在專案外產生目錄。對照：`.claude`、`.claude/worktrees` 都在 toplevel 內的真實目錄 → 照常進入與建立。
- AC-189-15（FR-189-16 情況 C，D-228 lead 追加）：repo 內預置 `.claude/worktrees/evil` 為指向專案外有效目標的符號連結。`-p`：`EnterWorktreeTool name=evil` → **拒絕**（解析後目標不在 git toplevel 內），專案外不產生任何目錄或檔案、**不留下 `worktree-evil` 分支**（現行會建在專案外或留下殘分支）。名稱含 `/`（中間層為連結指向專案外）→ 同樣拒絕。對照：`name` 正常（父鏈都在 toplevel 內）→ 照常在 `.claude/worktrees/<name>` 建立。
- AC-189-16（FR-189-16 情況 D，D-228 lead 追加；與 REQ-055 `--worktree` 交叉）：`--worktree evil` 的 `.claude/worktrees` 為指向專案外的連結 → **拒絕**，專案外不產生 worktree 與分支。D-235 合入後，狀態檔相關部分改由 AC-189-17～21 驗收：互動模式使用者同意進入外部 worktree → 進入後寫入隔離有效，`ExitWorktree` 回到原目錄且不移除該 worktree；專案外的連結目標沒有出現狀態檔。
- AC-189-17（FR-189-17、18，repo 提供的狀態檔；重現 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-235/p1.py`、`p2.py`）：庫有 w1、w2，另有不相關的庫 other（含 worktree ow）。
  - 舊位置放入狀態檔，`current_worktree` 依序為 w2、`/`，從 w1 啟動 → Write 寫入 w2 都被拒絕，寫入 w1 成功。`/` 一例改以 `git clone` 帶入，結果相同。
  - 從主工作樹啟動並執行 `ExitWorktreeTool`，狀態檔依序為：w2 加主工作樹、相對路徑 `.claude/worktrees/w2` 加 `.`、ow 加 other、w2 加 HOME → 全部回傳錯誤；`pwd` 不變；w2、ow 都還在；舊檔內容不變。
- AC-189-18（正常進出，對照）：`name` 進入 → 狀態檔在 `$HOME/.local/state/ommd/worktrees/`，權限 0600、目錄 0700；repo 內沒有狀態檔。寫入 w2 被拒絕。離開 → 回到原目錄，worktree 移除，狀態檔刪除。`--worktree` 相同。以 `path` 進入 w1 再以 `keep` 離開 → 回到原目錄，w1 還在。
  - 本節其他 AC 只寫「離開」或 `ExitWorktreeTool` 而沒有寫參數時，一律指 `action: "remove"`。
- AC-189-19（多個會話與 resume）：
  - 會話甲進入 aa，會話乙進入 bb，甲先離開 → 只移除 aa；乙的目錄與檔案不受影響，之後乙可以正常離開。
  - `--session-id X` 進入後結束，`--resume X` 執行 `ExitWorktreeTool` → 移除並回到原目錄；`--worktree` 啟動的會話相同。
  - 以 `name` 進入後結束，在**該 worktree 內** `--continue` 恢復同一個會話 id，執行 `ExitWorktreeTool` → 移除並回到原目錄，與 `--resume` 相同。在主工作樹 `--continue` 不載入它（FR-189-30）。`--continue` 沒有載入先前的會話時，視為全新的會話。（PM 2026-12-31：非互動且沒有可續接的會話時，以 REQ-010 FR-010-10 為準，exit 1；本句只適用互動模式。）
  - 不帶 resume 的新會話、fork 的會話執行 `ExitWorktreeTool` → 錯誤，worktree 還在。
  - 從主工作樹 resume 進入過 w 的會話 → 寫入 w2 被拒絕。
- AC-189-20（狀態不可信，單元或整合測試；PM 2026-12-31 裁決）：(a) **狀態檔本身**是符號連結、損毀的 JSON、相對路徑 → 忽略，隔離依目前目錄判斷。(b) 狀態檔可讀但**目標驗證不過**（已取消登記、另一個庫、指向主工作樹）→ 依 FR-189-28 處理，指向主工作樹者不清除狀態。兩者 `ExitWorktreeTool` 都不切換也不移除。沙箱啟用且 `allowWrite` 涵蓋 `~/.local` → 命令改寫狀態檔失敗。
- AC-189-21（離開時的異常）：
  - 以 `git worktree lock` 鎖住後離開 → 移除失敗，`pwd` 仍在該 worktree，解鎖後可再次離開。
  - 原目錄已刪除 → 回到主工作樹，worktree 移除。
  - 在 worktree 內刪除該 worktree 目錄後離開 → `pwd` 為原目錄，沒有執行移除。
- AC-189-22（FR-189-19）：w1 內放置指向 `w2/new.txt`（不存在）的連結，絕對與相對各一；另放兩層連結與互相指向的循環連結。從 w1 以 Write、Edit，以及 `echo x > <連結的絕對路徑>` 寫入 → 都被拒絕，`w2/new.txt` 不存在。對照：指向 `w1/ok.txt`（不存在）的連結 → 可以寫入。
- AC-189-23（FR-189-20）：`.claude/worktrees/t` 依序為一般目錄、bare 庫、另一個 repo 的 clone；另測 `w1/sub`、`.git`、主工作樹 → 都拒絕，`pwd` 不變，沒有寫入狀態。對照：w1 → 進入。
- AC-189-24（FR-189-21，互動模式 PTY）：以 `name` 進入 w1 後執行 `/clear`。
  - `pwd` 仍是 w1，w1 還在；寫入主工作樹被拒絕。
  - `ExitWorktreeTool` `keep` → 回到原目錄，w1 還在，之後可以寫入主工作樹。另一次改用 `remove` → 回到原目錄，w1 已移除。
  - `--worktree` 啟動的會話 → `keep` 結果相同。以 `path` 進入的 → `remove` 回傳錯誤，`pwd` 不變；改用 `keep` → 回到原目錄，該 worktree 還在。
  - `/clear` 後結束行程，以新會話的 id `--resume` → 可以離開並移除。
- AC-189-25（FR-189-21，恢復舊會話，互動模式 PTY）：以 `name` 進入 w1，`/clear` 後 `/resume` 舊會話 → 可以離開並移除。新會話先以 `keep` 離開，再 `/resume` 舊會話 → 仍可移除。新會話先移除 w1，再 `/resume` 舊會話 → 離開時回傳錯誤，`pwd` 是存在的目錄，其他 worktree 不受影響。
- AC-189-26（FR-189-22、23，檔案工具）：庫有 `.claude/worktrees/w2`，另有位於庫外的 worktree wo 與不相關的庫 other。以 `--worktree w1` 啟動，依序測 bypassPermissions、加上 `--add-dir <主工作樹>`、`additionalDirectories`、允許規則 `Edit(//<主工作樹>/**)`，共四次，每次結果相同：
  - Write 寫入主工作樹的新檔、被忽略的檔案、`.claude/x.md`、w2、wo，以及 Edit 修改主工作樹已有的檔案 → 都被拒絕，檔案不存在或內容不變，沒有出現詢問。
  - 對照：Write 寫入 w1 成功，Read 讀取主工作樹成功。bypassPermissions 時寫入 other 成功。
  - 改以 `EnterWorktree` 的 `name`、`path` 進入，各測一次主工作樹與 w2 → 相同。
- AC-189-27（FR-189-22，手動進入的會話，不得退步）：在 wo 目錄內直接啟動，bypassPermissions → Write、Edit、Bash 寫入主工作樹成功，`git -C <主工作樹> status` 成功；Write 寫入 w2 被拒絕。
- AC-189-28（FR-189-24，Bash 的寫入目標）：以 `--worktree w1` 與手動進入各執行一次，bypassPermissions。`<w2>` 為絕對路徑。
  - 下列都被拒絕，目標檔不存在，命令的其他部分也沒有執行：`echo x > <w2>/f`、`echo x > ~/…/w2/f`、`echo x > "$HOME/…/w2/f"`、以相對路徑寫入 w2、`cp a ~/…/w2/f`、`cd <w2> && echo x > f`。
  - **一條命令有多個目標，** w2 都不是第一個：`echo x > <other>/f; echo x > <w2>/f`、`cp <other>/a <w2>/f`、`echo x | tee <other>/f <w2>/f`、`touch ok <w2>/f`、`(echo x > <other>/f && echo x > <w2>/f)` → 都被拒絕，兩邊都沒有新檔。
  - 對照：`cat <w2>/a > mine`、`cp <w2>/a mine` 成功；`echo x > <主工作樹>/f`、`cp a <主工作樹>/f` 成功。
- AC-189-29（FR-189-25，git）：以 `--worktree w1` 啟動，bypassPermissions，加上與不加 `--add-dir <主工作樹>` 各一次。以 R 表示主工作樹。
  - 都被拒絕：`git -C R status`、`git -C ~/… log`、`git -C R commit --allow-empty -m z`（R 沒有新的 commit）、`git --git-dir=R/.git log`、`git --work-tree=R status`、`GIT_DIR=R/.git git log`、`export GIT_DIR=R/.git; git log`、`cd R && git status`、`pushd R && git status`、`(cd R && git status)`、`env -C R git status`、`D=R; git -C "$D" status`、`git -C <w2> status`。
  - 都成功：`git status`、`git worktree list`、`git log main`、`git -C <other> status`。
- AC-189-30（FR-189-26，參數與變更）：以 `name` 進入 w1，bypassPermissions。
  - 沒有參數、`action: "bad"`、`{action: "keep", foo: 1}` → 錯誤，`pwd` 不變，w1 還在。
  - 沒有變更，或只有被忽略的檔案 → `remove` 成功，w1 與分支都不存在；之後以同名再進入成功。
  - 有一個未追蹤檔案、有一個 commit，各測一次 → `remove` 被拒絕，訊息含數量，`pwd` 不變，檔案與 commit 都在；加上 `discard_changes: true` → 移除，分支不存在。
  - 有變更時 `keep`（含同時帶 `discard_changes: true`）→ 回到原目錄，w1、檔案與分支都在。
  - 有背景 `sleep` 時 `remove` → 拒絕，訊息含任務；加上 `discard_changes: true` → 移除。
- AC-189-31（FR-189-26，核准；D-249）：有未追蹤的檔案，呼叫 `remove` 加 `discard_changes: true`。
  - 互動模式 PTY、default：出現核准畫面，內容含數量。同意 → 移除並回到原目錄。拒絕 → `pwd` 不變，檔案還在。只詢問一次。
  - 互動模式 PTY、default，沒有變更 → `remove` 不詢問，直接移除。
  - `-p`，default 與 acceptEdits → 拒絕，檔案還在。加上 `--allowedTools ExitWorktreeTool` → 移除。
- AC-189-33（FR-189-13 `auto` 欄）：庫外有登記的 worktree out1，`auto` 模式。
  - 互動模式 PTY：以 `path` 進入 out1 → 只詢問本機使用者一次，且分類器的請求次數為 0；同意後 `pwd` 為 out1，拒絕後不變。有未追蹤檔案的 `remove` 不論有無 `discard_changes` → 同樣只詢問一次，不呼叫分類器。
  - `-p` 同樣的兩個動作 → 都拒絕，`pwd` 不變，檔案與 commit 都在。
  - 沒有變更的 `remove`、以 `name` 建立、庫內 `path` 進入、`keep` → 直接執行，不詢問。
- AC-189-32（FR-189-13，權限；由 D-095 Redo 實作與驗收，有變更的 `remove` 需要 D-249）：庫內有 `.claude/worktrees/in1`，庫外有登記的 worktree out1；沒有任何規則。
  - `-p`，default、acceptEdits、plan、dontAsk、bypassPermissions 各一次：以 `name` 進入、以 `path` 進入 in1、沒有變更的 `remove`、`keep`、有未追蹤檔案的 `keep` → 都成功。進入 out1 → 都拒絕，`pwd` 不變。
  - 同上五種模式，有未追蹤檔案、有一個 commit 各一次：`remove` → 都拒絕，訊息含數量。加上 `discard_changes: true` → 只有 bypassPermissions 移除，其他拒絕，檔案與 commit 都在；加上 `ExitWorktreeTool` 允許規則 → default、plan、dontAsk 都移除。
  - 規則，default、plan、bypassPermissions 的 `-p` 各一次：`deny` 或 `ask` 為 `EnterWorktreeTool` 時以 `name` 進入 → 拒絕，沒有建立目錄與分支；為 `ExitWorktreeTool` 時 `keep`、沒有變更的 `remove` → 拒絕，`pwd` 不變。
  - default、plan 的 `-p`，加上 `EnterWorktreeTool` 允許規則，或 `additionalDirectories` 含 out1 → 進入 out1 仍拒絕。
  - 互動模式 PTY，default 與 plan 各一次：以 `name` 進入、進入 in1、沒有變更的 `remove` → 沒有詢問。進入 out1 → 只詢問一次；同意後 `pwd` 為 out1，拒絕後不變。有未追蹤檔案的 `remove` 加 `discard_changes: true` → 只詢問一次，內容含數量；同意後移除，拒絕後檔案還在。
- AC-189-34（FR-189-27，`-p`，本機 stub）：`--worktree w1 --session-id X` 後結束。從主工作樹、`sub/`、`w2`、w1 各以 `--resume X` 執行 `pwd` 並 Write 主工作樹 → `pwd` 是 w1、寫入被拒絕。以 `EnterWorktree` `name` 進入的會話結果相同。以 `path` 進入庫外 worktree 的會話 → 回到它，`remove` 回傳錯誤，`keep` 回到原目錄。對照：進入後已 `keep` 離開的會話 → `pwd` 是主工作樹、可寫入。
- AC-189-35（FR-189-27）：`--resume X --fork-session` → 留在啟動目錄、可寫主工作樹、`ExitWorktree` 回傳錯誤；之後 `--resume X` 仍回到 w1。`--resume X --worktree w2` → 在 w2；再 `--resume X` → 仍在 w2。
- AC-189-36（FR-189-28，`-p`）：進入 w1 後結束，分別 (a) 刪除 w1 目錄、(b) w1 換成自有 `.git` 目錄的 repo、(c) 刪除 `.git/worktrees/w1`、(d) w1 換成連結 → (a) `Notice:`、結束碼 0、在主工作樹；再 resume 沒有訊息。(b) 結束碼 1、模型請求 0 次；再跑一次在主工作樹繼續。(c)、(d) 結束碼 1、模型請求 0 次、再跑一次結果相同、狀態檔仍在。(b)～(d) 的 stream-json 有 `startup_failure_reason`。
- AC-189-37（FR-189-28、29，互動模式 PTY）：AC-189-36 的 (a)～(d) → 都能繼續對話，畫面有提示，`pwd` 是啟動目錄。在 w1 的會話 `/resume` 從未進入 worktree 的會話 → `pwd` 是主工作樹、可寫入、w1 還在；再 `/resume` 回原會話 → `pwd` 是 w1。

# worktree 狀態與驗證：實測（2026-12-24，D-235）
ommd 為 D-228 分支建置（469f2c1d0），CC 為 2.1.357；都以 `-p`、bypassPermissions、隔離 HOME、本機 stub 執行。

| 情境 | ommd | CC |
|---|---|---|
| repo 內的狀態檔指向 w2，從 w1 寫入 w2 | **寫入成功**；寫入自己的 w1 反而被拒絕 | 不使用這個檔案 |
| 狀態檔的 `current_worktree` 為 `/`（不必知道路徑，clone 即可帶入） | **隔離完全失效** | 不使用這個檔案 |
| 狀態檔指向同庫的 w2（絕對或相對路徑），執行離開 | **移除 w2** | 不動作：`No-op: there is no active EnterWorktree session to exit…` |
| 狀態檔指向另一個庫的 worktree，執行離開 | **切換到該庫並移除它的 worktree** | 同上 |
| 狀態檔的原目錄為 HOME | 移除失敗，但**目前目錄已變成 HOME** | 同上 |
| 同上，default 模式 `-p` | 離開需要核准，未執行 | 未測 |
| 甲進入 aa、乙進入 bb，甲離開 | **移除乙的 bb**，乙的目錄消失、無法離開 | 各自移除自己的 |
| 新會話執行離開 | 移除前一個會話的 worktree | 不動作 |
| `--resume <id>` 後離開 | 成功 | 成功；resume 時自動回到 worktree〔文件〕 |
| `--continue` 後離開 | 成功（同一個會話 id） | 不動作：該測試中沒有載入先前的會話 |
| 以 `path` 進入 w1 後離開 | **移除 w1** | 拒絕移除：`This session is not the owner of the worktree…`；`keep` 可離開 |
| w1 內的懸空連結指向 `w2/new.txt`，Write 與 Bash（絕對路徑） | **寫入成功** | Write 拒絕寫入任何連結；Bash 未測 |
| 連結指向 w2 內已存在的檔案 | 拒絕 | 拒絕 |
| acceptEdits，懸空連結指向 HOME | 需要核准，未寫入 | 拒絕 |
| `path` 為一般目錄、bare 庫、另一個 repo 的 clone | **進入成功**；後兩者無法離開 | `Cannot enter worktree: … is not a linked worktree of …` |
| `path` 為 w1 的子目錄 | **進入成功** | 拒絕，訊息相同 |
| `path` 為 `.git` | 因在 `.claude/worktrees/` 外而拒絕 | `… is not a registered worktree of …` |

**`/clear` 與 `/resume`（2026-12-24，CC 2.1.357，互動模式 PTY、bypassPermissions）。** 腳本與輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/wt-clear/`（`c.py`、`c2.py`、`S0.txt`～`SB.txt`）。ommd 欄未實測，依 FR-189-17 與 PR #752 為「新會話不能離開」。

| 編號 | 情境 | CC |
|---|---|---|
| S1 | `name` 進入 → `/clear` | 目錄仍是 w1，寫入隔離有效，worktree 保留；`keep` 離開成功並回到原目錄 |
| S2 | 同上，以 `remove` 離開 | 成功，w1 已移除 |
| S3 | `path` 進入 → `/clear` → `remove` | 拒絕：`This session is not the owner of the worktree…`，仍在該 worktree |
| S6 | `--worktree` 啟動 → `/clear` → `keep` | 成功，回到啟動目錄 |
| S8 | `name` 進入 → `/clear` → 再以 `name` 進入另一個 | 拒絕：`Already in a worktree session…` |
| S9 | `name` 進入 → `/clear` → 結束行程 → `--resume` 新會話 | 自動回到 w1，可以移除 |
| S4 | `name` 進入 → `/clear` → `/resume` 舊會話 | 目錄是 w1，可以移除 |
| S5、SB | 新會話以 `keep` 離開 → `/resume` 舊會話 | 自動回到 w1；`keep`、`remove` 都成功 |
| S7 | 新會話移除 w1 → `/resume` 舊會話 | 提示 worktree 已不存在、綁定已清除；目錄是主工作樹，離開回 `No-op…` |
| SA | 會話甲沒有進入 worktree → `/clear` → 新會話進入 w1 → `/resume` 甲 | 回到主工作樹，沒有寫入隔離，離開回 `No-op…`；w1 保留 |

S4、S5、SA 中隨 `/resume` 自動切換目錄的部分屬 SA-364。

CC 的會話歸屬記錄在會話紀錄中〔文件：worktrees「Resume a worktree session」〕，不放在 repo。

# 寫入隔離與離開參數：實測（2026-12-24，D-249、D-250）
CC 2.1.357 與 ommd 0.10.0-rc.6，隔離 HOME、本機 stub。除註明者外都是 `-p`、bypassPermissions。腳本與輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/wt-iso/`：`m.py`、`x.py`、`x2.py`、`d.py`、`o.py`，輸出以編號命名。PM 的探針在 `/home/ubuntu/Workspace/ommd-sandbox/pa/tilde/`。

以 `--worktree` 進入（CC：E1、B1、N1、N2；ommd：O1）：

| 動作 | CC | ommd |
|---|---|---|
| Write、Edit 主工作樹（含忽略檔、`.claude/`） | 拒絕 | **成功** |
| Write 庫內的 w2 | 拒絕 | 拒絕 |
| Write 庫外的 worktree | 成功 | 拒絕（D-028） |
| Bash 寫入主工作樹：絕對路徑、`~`、`$HOME`、`cp`、`cd` 後寫入 | 成功 | 成功 |
| Bash 寫入 w2，第一個絕對路徑就是目標 | 成功 | 拒絕（D-028） |
| Bash 寫入 w2，目標不是第一個絕對路徑 | 成功 | **成功，與 D-028 不一致** |
| `cat <w2>/a > mine` | 未測 | **拒絕（誤擋）** |
| git 指向主工作樹（FR-189-25 列出的寫法） | 拒絕 | **成功**（`--work-tree`、`pushd`、`export`、`env -C` 未測） |
| `git -C <w2>` | 拒絕 | 拒絕 |
| `git -C <庫外的 worktree>` | 成功 | 拒絕 |
| `bash -c "cd <主工作樹> && git status"` | 成功 | 成功 |
| 腳本、`git -C $(…)` | 成功 | 未測 |

例外與範圍（CC）：

| 編號 | 條件 | 結果 |
|---|---|---|
| X1、X3 | `--add-dir`、`additionalDirectories` 指定主工作樹 | 與 E1 相同，不放行；X1 的 Bash 部分與 B1 相同 |
| X2 | default 模式，允許規則涵蓋主工作樹與 `git -C *` | 仍然拒絕 |
| M4 | acceptEdits | 仍然拒絕 |
| M3 | 以 `path` 進入庫外的 worktree | 相同的隔離 |
| M1、M2 | 自行在 worktree 目錄內啟動 | 完全沒有隔離，w2 與主工作樹都能寫入；ommd（O2）只擋 w2 |

`ExitWorktree`（CC：P1～PC、D1～D4；ommd：O3）：

| 情境 | CC |
|---|---|
| 沒有 `action`、無效的值、多餘參數 | 參數錯誤 |
| 沒有變更或只有忽略檔，`remove` | 移除，分支一併刪除，不詢問 |
| 有未提交檔案或 commit，`remove` | 拒絕：`Worktree has 1 uncommitted file. Removing will discard this work permanently. Confirm with the user, then re-invoke with discard_changes: true…` |
| 同上，加 `discard_changes: true` | 移除 |
| 同上，default、acceptEdits 的 `-p` | 拒絕；有允許規則時移除 |
| 同上，default 互動模式 | 顯示核准畫面；同意後移除，Esc 後保留 |
| 有背景任務，`remove` | 拒絕；`discard_changes: true` 可移除 |

**各權限模式（2026-12-24 補測，D-095）：** CC 2.1.357，隔離 HOME、斷網。輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/wt-perm/out/`（`i.*` 為互動模式），測試程式為同目錄的 `p.py`、`i.py`；PM 的探針在 `/home/ubuntu/Workspace/ommd-sandbox/pa/planwt/`。

| 動作 | default、acceptEdits | plan | dontAsk | bypassPermissions |
|---|---|---|---|---|
| `name` 進入、`path` 進入 `.claude/worktrees/` 內、`keep`、沒有變更的 `remove` | 執行 | 執行 | 執行 | 執行 |
| `path` 進入外部，`-p` | 拒絕 | 拒絕 | 拒絕 | 執行 |
| 同上，加 `EnterWorktree` 允許規則或 `additionalDirectories` | 拒絕（只測 default） | 拒絕 | 未測 | 執行（只測允許規則） |
| 有變更的 `remove`，加 `discard_changes: true`，`-p` | 拒絕 | 拒絕：安全檢查無法使用；`useAutoModeDuringPlan: false` 時訊息與 default 相同 | 拒絕 | 執行 |
| 同上，加 `ExitWorktree` 允許規則 | 執行（只測 default） | 執行 | 執行 | 執行 |

- 互動模式的 default 與 plan：第一列都不詢問。外部 `path` 都詢問，同意後進入，Esc 後留在原地。
- 互動模式 plan，有變更的 `remove` 加 `discard_changes: true`：先說明安全檢查無法使用，再詢問，預設選項為 No；`useAutoModeDuringPlan: false` 時畫面與 default 相同，同意後移除，Esc 後保留。端點支援安全檢查時的結果沒有測。
- default、plan、bypassPermissions 都一樣：`deny` 規則使工具不存在；`ask` 規則使 `name` 進入、`keep`、沒有變更的 `remove` 在 `-p` 被拒絕。bypassPermissions 加 `ask` 規則時，有變更的 `remove` 也被拒絕。

ommd 沒有參數，一律移除；分支留著，再以同名進入時失敗：`a branch named 'worktree-w1' already exists`。

# resume 回到 worktree：來源與實測（2026-12-31，SA-364）

**文件**（https://code.claude.com/docs/en/worktrees.md 「Resume a worktree session」「The session resumes outside its worktree」）：
- "When you resume a session that ended isolated in its worktree and that you didn't exit, Claude Code returns the session to that worktree and keeps it isolated. This holds for interactive resumes, for `--continue` and `--resume` in non-interactive mode with `-p`, and for the Agent SDK."
- "**`--fork-session`**: the forked session starts in the directory you launched Claude from, and Claude Code leaves the original session's worktree untouched."
- "**Deleted worktree**: if the worktree directory no longer exists, Claude Code resumes the session in the directory you launched Claude from. It tells you the worktree is gone and clears the session's worktree binding."
- 互動模式驗證不過時 "the session continues without isolation"；`-p`："When it prints an `Error:` message, it refuses the resume and stops."

**實測：** CC 2.1.357，`-p`、bypassPermissions，bwrap 斷網、假金鑰。`probe.py`、`run.sh`、`out/<名>.txt` 在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-364/`。

| # | 情境 | CC | 檔 |
|---|---|---|---|
| R1 | 主工作樹 resume `--worktree` 會話 | 在 w1；寫主工作樹、w2 被拒絕 | `basic` |
| R2 | resume 後 `keep` 離開，再 resume | 在主工作樹 | `basic`、`exited` |
| R3 | 刪除 w1 後 resume | `Notice: … no longer exists … The worktree binding has been cleared.`，繼續 | `deleted` |
| R4 | 刪除 git 登記；w1 換成連結 | `Error: could not verify worktree …`，結束碼 1，重跑相同；`worktree_unverified` | `unregistered`、`symlink` |
| R5 | w1 換成自有 `.git` 的 repo | `Error: cannot resume into worktree …`，結束碼 1，綁定清除；`worktree_resume_refused` | `ownrepo` |
| R6 | `--fork-session` | 留在主工作樹，可寫入；原會話仍回到 w1 | `fork` |
| R7 | 從 w2 啟動 | 切到 w1 | `fromw2` |
| R8 | 從 w1 啟動 | w1，隔離有效 | `fromw1` |
| R9 | 從子目錄啟動 | 切到 w1 | `fromsub` |
| R10 | `--resume` 加 `--worktree w2` | w2；再 resume 也是 w2 | `plusworktree` |
| R11 | `EnterWorktree` `name`／`path`（庫外）進入的會話 | 回到該 worktree；`path` 的 `remove` 被拒絕 | `entered`、`external` |
| R12 | `--continue`：在主工作樹／在 w1 啟動 | 主工作樹**開新會話**（沒找到）／w1 延續原會話 | `continue`、`continuew1` |

互動模式的 `/resume` 目錄切換依上方 `/clear` 與 `/resume` 實測表 S4、S5、S7、SA（該批腳本已被沙盒清除，本次未重測）。啟動目錄屬於另一個庫、git 執行失敗兩種情況**未實測**。

# 開放問題

- OQ-1【Lead】：是否應該允許 `EnterWorktreeTool` 在不提供 `name` 也不提供 `path` 時，預設使用當前目錄的 basename 作為工作樹名稱？建議不採用，必須明確參數。
- OQ-2【PM】：工作樹建立成功後，是否應該自動切換至該 worktree（即自動執行工作目錄切換）？建議不自動切換，僅回傳資訊讓使用者自行決定是否使用 `cd` 或後續工具。
- OQ-3【Lead】：是否應該支援 `EnterWorktreeTool` 的 `path` 參數接受相對路徑（相對於當前工作目錄）？建議支援，並透過 `fs::canonicalize` 解析為絕對路徑後再驗證。
- OQ-4【已決，依 CC 文件】：`.worktreeinclude` 採 `.gitignore` 語法，因此支援註解與空白行。
- OQ-5【已裁決，PM 2026-12-24，D-235】：採用。以 `path` 進入的 worktree，離開時保留，不再移除。照 CC；行為變更，寫入 changelog。
- OQ-6【已裁決，PM 2026-12-24，D-235】：採用。全新的會話不能離開先前會話的 worktree，恢復同一會話才可以。照 CC；行為變更，寫入 changelog，並說明升級前進入而未離開的 worktree 要用 `git worktree remove` 自行移除。
  - 2026-12-24 補充：`/clear` 產生的新會話不屬於「全新的會話」，見 FR-189-21。
- OQ-7【已裁決，PM 2026-12-24，D-235】：採用例外。worktree 目錄已被刪除時，`ExitWorktree` 回到原目錄，不移除任何內容。
- OQ-8【已裁決，PM 2026-12-24，D-235】：resume 自動回到 worktree 另立 SA-364。拒絕寫入任何連結不採用：FR-189-19 已處理逃出隔離的問題，全面拒絕會讓以連結管理設定檔的使用者無法編輯。
- OQ-9【已裁決，PM 2026-12-24，D-250】：維持 D-028。Bash 寫入其他 linked worktree 仍拒絕，並檢查每一個寫入目標（FR-189-24，ommd 自訂，CC 不擋）。D-250 分兩批，第 2 批為 Bash 與 git（FR-189-24、25），等 D-225、D-194 之後，因為都改 `bash_files.rs`。
- OQ-10【已裁決，PM 2026-12-31，SA-364】：採用建議。SA-364 不改會話歸屬；與 CC 不同之處另登錄缺口 D-341。FR-189-27～29、AC-189-34～37 採用（5cc91a0e8）。R12 顯示 CC 把會話記在 worktree 目錄下，主工作樹的 `--continue` 找不到它；ommd 依啟動目錄找，會找到並切進 worktree。建議 SA-364 不改會話的歸屬（AC-189-19 現行行為），另記缺口。
- OQ-11【已裁決，PM 2026-12-31，SA-364：照 CC 中止】：`-p` 驗證不過時中止（照 CC），還是印警告後在啟動目錄繼續？建議**照 CC 中止**：繼續會讓無人看管的命令寫到主工作樹。

# 相依

- REQ-001（內建工具框架）
- REQ-154（互動 TUI／回合渲染）
- REQ-153（權限模式）
- REQ-116（deny 規則驗證）
- 程式碼：`crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs`、`crates/oh-my-moda-agent/src/tool/exit_worktree_tool.rs`（新）、`crates/oh-my-moda-cli`（TUI 呈現、git 工作樹操作呼叫）、`crates/oh-my-moda-config`（`worktree.baseRef`、`permissions.blockWritesOutsideWorkingDirectories` 解析與驗證）、`crates/oh-my-moda-config/src/permission_rules.rs`（新增 `enterworktree`、`exitreeworktree` tokens）。

# 建議里程碑

待 PM 裁決（建議 M3，與 REQ-186／REQ-187 同批）。本 REQ 為規格，不構成實作授權；派工由 Lead 决定。

# 變更紀錄

- 2026-12-31：依 D-275 筆記與 lead 審查（第 1、2 次），FR-189-24、25 補無法確定目標、`bash -c`／命令替換的處理與已知限制。D-275 尚未合入 main。
- 2026-12-31：SA-364。新增 FR-189-27～29、AC-189-34～37、resume 實測表與 OQ-10、11；改寫 FR-189-22 中「SA-364 完成前」一款。
- 2026-12-24：FR-189-13 表新增 `auto` 欄；auto 下 7e、7f 一律詢問本機使用者（PM 裁決 REGRESS-37f7cf48f Q3），新增 AC-189-33。
- 2026-12-24：改寫 FR-189-13，新增 AC-189-32 與各權限模式的實測（D-095，PM 指示）；FR-189-26 寫明 plan 模式；FR-189-03、AC-189-04、10 改為引用 FR-189-13。
- 2026-12-24：D-249、D-250。新增 FR-189-22～26、AC-189-26～31、實測表與 OQ-9。改寫 FR-189-04、05、06、09 與 CC 行為要點：隔離只適用進入的會話，`--add-dir` 與允許規則不能放行，Bash 只擋 git 導向與寫入其他 worktree；`ExitWorktree` 增加 `action`、`discard_changes`。AC-189-03、05 改由新條目取代。
- 2026-12-24：新增 FR-189-21、AC-189-24、25 與 `/clear`、`/resume` 實測表。CC 的 `/clear` 會沿用 worktree，與原 FR-189-17 不同。
- 2026-12-24：PM 採用 D-235 條文（b3d4550b4）；OQ-5～8 標為已裁決，AC-189-19 補 `--continue` 一例。
- 2026-12-24：新增 FR-189-17～20、AC-189-17～23、實測表與 OQ-5～8（D-235）。狀態檔移到使用者層，不採信 repo 內的檔案。修訂 FR-189-16 情況 D、狀態檔款與 AC-189-16 中與狀態檔位置有關的敘述。
- 2026-12-07：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（EnterWorktree／ExitWorktree 工具節）與 worktrees 頁面（2026-12-05 讀取）。ommd 現況：無 EnterWorktree／ExitWorktree 工具實作、無相關 token、無 worktree 建立或清理功能、無 `.claude/worktrees/` 慣例、無 worktree.baseRef、.worktreeinclude、blockWritesOutsideWorkingDirectories 設定。
- 2026-12-23：新增 FR-189-16、AC-189-13（D-228；`.claude/worktrees/` 內符號連結可把工作目錄切到專案外，#716 建置實測重現）。
- 2026-12-23：FR-189-16 補父層連結（lead 追加，PM 採用，從嚴）：`.claude`／`.claude/worktrees` 本身為連結時，解析後的 `.claude/worktrees` 須在 git toplevel 內，否則視為外部、`-p` 拒絕；建立新 worktree 同判。新增 AC-189-14。#716 建置實測兩種父層連結都繞過現行判定。
- 2026-12-23：FR-189-16 再補情況 C（`name` 建立遇預置外部連結）、D（`--worktree`／REQ-055 的 `.ommd-worktrees` 外部連結、狀態檔不得寫專案外）（lead 再追加，PM ed6629f1c 採用）：建立前以解析後完整目標判斷、不在 toplevel 內直接拒絕、專案外不產生任何內容也不留新分支；共用同一判斷函式。新增 AC-189-15、16（16 與 REQ-055 交叉）。
- 2026-12-23：依 PM 審查更正 `.worktreeinclude`（D-171）。初版誤寫為「允許存取的額外路徑清單」，CC 的用途是把被忽略的檔案複製到新 worktree。修訂 CC 行為要點、FR-189-08、AC-189-07、OQ-4，新增 AC-189-12；FR-189-08 (a)、AC-189-07 涵蓋 `--worktree` 與子代理的 worktree。PM 實測三版：內容為 `/` 或絕對路徑時，現行程式會關閉 worktree 寫入隔離。
- 2026-12-31：D-341。新增 FR-189-30、AC-189-38、39，修改 AC-189-19（CC 2.1.358 實測）。
- 2027-01-01（sa，lead 派工）：位置統一為 `<repo>/.claude/worktrees/<name>`、分支 `worktree-<name>`，`--worktree` 與 `EnterWorktree` 共用（lead 2026-12-23 裁決；SPEC-next5 第 1 節）。修訂 FR-189-02、FR-189-16、AC-189-15、16（AC-189-01 原文已是此命名）。舊目錄 `.ommd-worktrees/` 不搬不刪、同名沿用並提示。

# CC 2.1.358 實測：worktree 起點 `baseRef`（sa 2027-01-01，`docs/architecture/SA-391/`）

| 情境 | 未設定／`fresh` | `head` |
|---|---|---|
| 無遠端、功能分支領先 `main` | **HEAD**（功能分支） | HEAD |
| 無遠端、在 `main` | HEAD | HEAD |
| 無遠端、detached HEAD | HEAD（detached commit） | HEAD |
| 有遠端、本機 `main` 領先 `origin/main`、人在 `main` | **`origin/main`**（不含本機領先的 commit） | HEAD |
| 有遠端、人在功能分支 | **`origin/main`** | HEAD |
| 有遠端但無 `origin/HEAD`、功能分支 | `origin/main` | HEAD |

`EnterWorktree` 與代理 `isolation: worktree` 六種情境結果相同；未提交的檔案都不帶入。

**與 FR-189-02 不符（兩處）：** `fresh` 寫的是「目前主分支（如 `main`）的最新提交」。CC：(1) 有遠端時取**遠端追蹤分支** `origin/<預設分支>`，不是本機 `main`；(2) 沒有遠端時取 **HEAD**，不是本機 `main`／`master`。REQ-332 C9 與 CC 一致。是否改 FR-189-02 待 pm。未測：遠端可連線時是否先 fetch、預設分支非 `main`。

## CC 2.1.358 實測：`.worktreeinclude`、`--worktree`、巢狀建立（sa 2027-01-01，SA-189，`docs/architecture/SA-189/`）

暫存 repo（`origin/main` 在 c1，本機 main 多一個 c2）、隔離 HOME、`-p`。

| 項目 | 結果 |
|---|---|
| 列在 `.worktreeinclude` 且被 gitignore 的檔 | 複製，含 `.claude/settings.local.json`、`.claude/` 下其他檔與子目錄、`.mcp.json` |
| 列出但未被 gitignore 的檔 | 不複製 |
| 被忽略的 symlink（指向 repo 外的檔、目錄，或 repo 內的 `.env`） | 不複製 |
| `--worktree` 起點 | 預設與 `fresh`＝`origin/main`（c1）；`worktree.baseRef: "head"`＝本機 HEAD（c2）。**有套用** |
| 同名再開 | 沿用既有 worktree，不重新複製、不覆蓋改過的檔，保留未提交檔 |
| 目錄已手動刪除、分支與登記仍在 | 重新建立成功 |
| `-p` 未信任專案、`--restricted` | 照常複製 |
| 300MB 單檔＋3000 個檔 | 全部複製，未見上限 |
| linked worktree 內 `EnterWorktree name`、`--worktree` | 建在**主 repo 根**的 `.claude/worktrees/`，`.env` 來自主 repo，不是目前的 linked worktree |

未測：互動模式的未信任專案、managed 限制。

**PM 裁決（2027-01-01，SA-189）：照 CC。** (1) `.worktreeinclude` 列出且被忽略的 `.claude/` 下檔案與 `.mcp.json` 要複製（取代派工單 S6 對這兩者的略過；`.git`、巢狀 repo、其他 worktree 仍略過）。(2) `--restricted` 與未信任的 `-p` 照常複製（取代「`--restricted` 不複製」）。(3) symlink、未忽略檔不複製，無上限；同名沿用不重新複製；linked worktree 內一律建在主 repo 根，`.worktreeinclude` 來源為主 worktree。

**PM 裁決（2027-01-01，SA-364）：** 狀態檔指向主工作樹時，照 FR-189-28「驗證不過」處理（`-p` 中止、保留狀態）。啟動時 `--teleport`、`--session-id` 不切換目錄。

**PM 裁決（2027-01-01，SA-364 未測項實測後）：**
- 啟動目錄屬另一庫：**維持 FR-189-28（不切換、保留狀態），與 CC 不同。** 安全理由：切過去會讓啟動庫的專案權限規則與 hooks 作用在另一個庫的檔案上。
- `--restricted`：worktree 在啟動目錄範圍內照 CC 切換；範圍外不切換（CC 未測，從嚴）。
- 啟動時 `--resume`／`--continue`：照 CC，專案設定、hooks、MCP 只載入**啟動目錄**的，切換後不重載、不得改從 worktree 載入。
- 互動 `/resume`：照 CC，切目錄並重載 MCP（`.mcp.json` 照常需核准），`SessionStart` hooks 不改用 worktree 的。
- `Keep worktree` 離開後 resume 不切回（照 CC）。

## CC 2.1.358 實測：resume 回到 worktree 的未測項（sa 2027-01-01，SA-364，`docs/architecture/SA-364/`）

主工作樹與 worktree 各放不同的 `.mcp.json` 與 `SessionStart` hook。

| 情境 | 結果 |
|---|---|
| 主工作樹 `-p --resume <id>` | 切到 worktree；MCP 與 hook 只載入**啟動目錄**的，不重載 |
| **啟動目錄屬另一個庫** | **照樣切到原 worktree**，結束碼 0（與 FR-189-28「啟動目錄屬於另一個庫 → 無法確認」不同，請 pm 裁決） |
| git 執行失敗 | 結束碼 1、`could not verify worktree … binding is kept`（與 FR-189-28 一致） |
| `--restricted --tools Bash` | 照樣切到 worktree |
| 互動 `/resume`（選單 `ctrl+w`） | 切到 worktree；**重載 MCP**（worktree 與其上層的 `.mcp.json`）；`SessionStart` 仍只見主工作樹的 hook |
| 互動會話 `/exit` 選 `Keep worktree` 之後 resume | 不再切回（視同已離開）；`--resume` 與 `/resume` 相同 |

互動 `/resume <id>` 與 `-p` 建立的會話在選單中看不到（回 `was not found`／`No sessions`）。

