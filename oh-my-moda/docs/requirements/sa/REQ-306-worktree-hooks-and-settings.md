# REQ-306：worktree 的 hook 與設定（`WorktreeCreate`、`WorktreeRemove`、`symlinkDirectories`、`sparsePaths`）

**狀態：** 已採用（PM，2026-12-23），OQ-1 已核准，OQ-2 由 lead 決定。**任務：** SA-342（A 階段，設定）、SA-343（B 階段，hook）。
**相關：** REQ-055（`--worktree`）、REQ-189（EnterWorktree／ExitWorktree、`baseRef`、`.worktreeinclude`、隔離）、REQ-084（agent view、`worktree.bgIsolation`）、REQ-283（背景會話刪除）、REQ-004（hooks）、REQ-305（HTTP hook）。

# 功能描述
- 以 hook 取代預設的 `git worktree`，讓 SVN、Perforce 等專案也能使用隔離的工作目錄，或把 worktree 放在別處。
- 以設定減少 worktree 佔用的空間與建立時間：大型目錄改用符號連結，或只簽出部分目錄。

# 現況（ommd）
讀碼（2026-12-23）：
- `oh-my-moda-hooks` 沒有這兩個事件；`settings/worktree.rs` 只有 `base_ref`。
- `--worktree` 建在 `<repo>/.ommd-worktrees/<name>`，非 git 目錄直接報錯，離開時不清理（REQ-055）。
- 子代理的 `isolation: "worktree"` 沒有實際建立 worktree（REQ-189）。

# Claude Code 行為
**文件：** https://code.claude.com/docs/en/hooks 「WorktreeCreate」「WorktreeRemove」；https://code.claude.com/docs/en/worktrees ；https://code.claude.com/docs/en/settings-reference 的 `worktree`。
**實測：** CC 2.1.356，2026-12-23，隔離 HOME、本機 stub、測試用 repo。建立以 `-p --worktree w1` 測，清理以互動模式 `--worktree` 測。

## 建立

| # | `WorktreeCreate` hook | 結果 |
|---|---|---|
| C1 | 印出雜訊後，最後一行印目錄 | 會話在該目錄執行；沒有建立 git worktree。輸入含 `name: "w1"` 與 `cwd` |
| C2 | 不是 git repo，有 hook | 正常 |
| C3 | 不是 git repo，沒有 hook | 結束碼 1，`Can only use --worktree in a git repository … Configure a WorktreeCreate hook …` |
| C4 | 以 1 或 2 結束 | 結束碼 1，`Error creating worktree: WorktreeCreate hook failed: <command>: <stderr 或 no output>` |
| C5 | 成功但沒有輸出 | 結束碼 1，`hook succeeded but returned no worktree path` |
| C6 | 印出不存在的目錄 | 結束碼 1，`worktree directory <路徑> does not exist or is not a directory` |
| C7 | 相對路徑 `../out/rel` | 以 hook 執行的目錄解析，正常 |
| C8 | 絕對路徑含 `..` | 結束碼 1，`path with dot segments` |
| C9 | 目錄在 repo 內且不是獨立的 worktree | 結束碼 1，`Refusing to use <路徑> as an isolation worktree: git resolves its working tree to …` |
| C10 | HTTP hook 回 `hookSpecificOutput.worktreePath` | 正常 |
| C11 | `EnterWorktree` 加 `name` | 執行 hook，會話切換到該目錄 |

## 清理（hook 建立的 worktree）

| # | 情境 | 結果 |
|---|---|---|
| R1 | 未命名的會話以 `/exit` 離開，沒有變更，有 `WorktreeRemove` | 不詢問，hook 收到 `worktree_path`，顯示 `Worktree removed` |
| R2 | 同上，hook 以 1 結束，目錄還在 | 保留，`Couldn't remove worktree. Kept at …` |
| R3 | 同上，hook 以 0 結束，但沒有刪目錄 | 視為已移除，目錄留在磁碟 |
| R4 | 沒有 `WorktreeRemove`，不是 git worktree | 保留，`Couldn't remove worktree` |
| R5 | 沒有 `WorktreeRemove`，是 git worktree | 顯示詢問：保留或移除，並說明無法判斷是否有未推送的 commit |
| R6 | `ExitWorktree`，`action: "remove"`，無法以 git 檢查 | 拒絕，要求先向使用者確認並改用 `discard_changes: true` |
| R7 | 同上，加 `discard_changes: true` | 執行 hook，會話回到原目錄；hook 失敗時說明目錄保留 |

## 設定

| # | 設定 | 結果 |
|---|---|---|
| S1 | `symlinkDirectories: ["node_modules"]` | worktree 內為指向主工作樹的符號連結 |
| S2 | `../out`、`/etc`、`node_modules/../sub`、不存在的目錄、已簽出的目錄 | 都略過，worktree 照常建立，`-p` 沒有訊息 |
| S3 | `sparsePaths: ["sub"]` | 只簽出 `sub` 與根目錄的檔案 |
| S4 | `sparsePaths` 為不存在的目錄 | 只有根目錄的檔案，沒有錯誤 |

- **依文件，未實測：** 子代理結束後保留 hook 建立的 worktree，不執行 `WorktreeRemove`；CC 不刪除 hook 建立的分支；回傳路徑不得經過 repo 內的符號連結；兩個 hook 的 `systemMessage`、`continue` 不採用；有 hook 時不處理 `.worktreeinclude`；`sparsePaths` 會在共用的 `.git/config` 啟用 `extensions.worktreeConfig`。
- `.gitignore` 寫 `node_modules/`（結尾斜線）不會忽略符號連結，`git status` 會列出它（S1 實測，當時沒有 `.gitignore`；斜線規則為 git 的行為）。

# 功能需求（FR）
## A. hook
- **FR-306-01 觸發：** ommd 自己建立 worktree 時觸發 `WorktreeCreate`：`--worktree`、`EnterWorktree`（只給 `name` 時）、子代理的 `isolation: "worktree"`、背景會話。切換到既有 worktree、Bash 內的 `git worktree add` 不觸發。沒有 matcher。
- **FR-306-02 取代預設行為：** 有 hook 時不執行 `git worktree add`，也不處理 `.worktreeinclude`、`baseRef`、`symlinkDirectories`、`sparsePaths`。不要求目前目錄是 git repo。
- **FR-306-03 輸入：** 共通欄位加 `name`，為使用者指定或自動產生的名稱。`WorktreeRemove` 則加 `worktree_path`（絕對路徑）。
- **FR-306-04 回傳路徑：** command hook 取 stdout 去除 ANSI 後的最後一個非空白行；HTTP hook 取 `hookSpecificOutput.worktreePath`（隨 REQ-305）。相對路徑以 hook 的執行目錄解析。
- **FR-306-05 失敗：** 任何非 0 結束、逾時、沒有路徑、路徑不是可進入的目錄，都使建立失敗，不退回 git。`onFailure` 不影響這個規則。`--worktree` 以結束碼 1 結束並印出原因；工具呼叫回傳錯誤，會話留在原目錄。
- **FR-306-06 路徑檢查：** 絕對路徑含 `.` 或 `..`、經過 repo 根目錄以下的符號連結、git 將其工作樹解析為主工作樹、或包含主工作樹時，拒絕使用。拒絕時不刪除該目錄。
- **FR-306-07 隔離：** 接受的目錄就是該會話的 worktree，REQ-189 的隔離規則以它為範圍，不因位於 `.claude/worktrees/` 外而失效或另行詢問。
- **FR-306-08 記錄來源：** 記下 worktree 是否由 hook 建立。`WorktreeRemove` 只用於 hook 建立的 worktree，git 建立的維持原流程。
- **FR-306-09 清理：**
  - 時機：離開 worktree 會話並決定移除時、`ExitWorktree` 移除時、刪除背景會話時（REQ-283）。`-p` 結束時不清理。
  - 能以 git 確認沒有變更且會話未命名時不詢問；無法確認時，互動模式詢問保留或移除，`ExitWorktree` 須有 `discard_changes: true`。目錄不是 git 工作樹時依 R1 處理。
  - hook 結束碼 0：視為完成，不再以 git 移除。非 0：目錄還在就視為失敗並保留，已不存在則視為完成。
  - 沒有 `WorktreeRemove`：以 `git worktree remove --force` 移除；git 不認得就保留並顯示路徑。不得改用遞迴刪除。
  - 子代理結束時保留 worktree，不執行 hook。
  - 不刪除 hook 建立的分支，並在 usage.md 說明。
- **FR-306-10 信任與說明：** hook 的信任規則同其他 hook（REQ-293）。`ommd hooks` 列出兩個事件；usage.md 附 SVN 範例，並提醒 `WorktreeRemove` 刪除前先檢查未提交的內容。

## B. 設定（只用於 git 建立的 worktree）
- **FR-306-11 `worktree.symlinkDirectories`：** 字串陣列，相對於 repo 根目錄，任何層都能設並合併。在新 worktree 建立指向主工作樹同名目錄的符號連結。
- **FR-306-12 略過的項目：** 絕對路徑、含 `..`、來源不存在、來源解析後在主工作樹外、目的地已存在。略過時 worktree 照常建立，並在 stderr 印一行警告（ommd 自訂；CC 在 `-p` 沒有訊息）。
- **FR-306-13 與隔離的關係：** 連結目標在主工作樹內。REQ-189 的寫入隔離以解析後的實際路徑判定，所以經連結的 Write、Edit 仍被擋下；讀取依一般規則。本設定不得當成額外允許寫入的清單（同 D-171 的教訓）。
- **FR-306-14 移除：** 移除 worktree 時只刪連結，不得刪除連結目標的內容。檢查未提交的變更時忽略 ommd 自己建立的連結。
- **FR-306-15 `worktree.sparsePaths`：** 字串陣列，相對於 repo 根目錄，任何層都能設並合併。以 git sparse-checkout 的 cone 模式只簽出列出的目錄與根目錄的檔案。不得先簽出整個工作樹再移除。
- **FR-306-16 sparse 失敗：** 絕對路徑或含 `..` 的項目略過並警告。git 指令失敗時，建立失敗並清除未完成的 worktree 與分支，不得悄悄改為完整簽出。主工作樹的簽出範圍不變。
- **FR-306-17 適用範圍：** `--worktree`、`EnterWorktree`、子代理與背景會話共用同一個建立流程，不各自實作。`worktree.bgIsolation` 見 REQ-084 FR-084-08。

# 驗收條件（AC）
隔離 HOME、假金鑰、本機 stub、臨時 repo。除另有註明外使用 `-p --worktree w1`，模型要求執行 `pwd; ls -la`。
- AC-306-01：C1 的 hook → `pwd` 為該目錄，`git worktree list` 沒有新增，`.worktreeinclude` 列出的檔案沒有被複製；hook 的輸入含 `hook_event_name: "WorktreeCreate"` 與 `name: "w1"`。
- AC-306-02：非 git 目錄 → 有 hook 時成功；沒有 hook 時結束碼 1，訊息提到 `WorktreeCreate`。
- AC-306-03：C4、C5、C6、C8、C9 與 hook 逾時各測一次 → 結束碼 1，stderr 含原因，模型 stub 收到 0 個請求，沒有建立 git worktree，回傳的目錄沒有被刪除。加 `onFailure: "continue"` 結果相同。
- AC-306-04：hook 回傳 repo 內指向外部的符號連結底下的路徑 → 拒絕，訊息指出該連結。相對路徑（C7）→ 成功。
- AC-306-05：`EnterWorktree`（`name`）與子代理 `isolation: "worktree"` → 都執行 hook 並在該目錄工作；在其中以 Write 寫入主工作樹 → 被拒。子代理結束後目錄仍在，`WorktreeRemove` 沒有執行。以 `path` 切換既有 worktree → hook 沒有執行。
- AC-306-06（互動）：R1～R5 各測一次，結果如上表。R3 之後目錄仍在，且沒有執行 `git worktree remove`。
- AC-306-07：`ExitWorktree` 無 `discard_changes` → 拒絕，目錄仍在；加上後 → hook 執行，會話回到原目錄；hook 以 3 結束且目錄仍在 → 結果說明目錄保留的位置。
- AC-306-08：git 建立的 worktree，只設 `WorktreeRemove` → 移除時 hook 沒有執行。
- AC-306-09：`symlinkDirectories: ["node_modules"]` → worktree 內為連結，內容可讀；以 Write 寫入 `node_modules/x` → 被拒，主工作樹沒有該檔。移除 worktree 後，主工作樹的 `node_modules` 內容逐檔不變，而且沒有因為該連結而詢問未提交的變更。
- AC-306-10：S2 的每一項 → worktree 建立成功，沒有產生連結，stderr 各有一行警告。
- AC-306-11：`sparsePaths: ["sub"]` → 只有 `sub` 與根目錄檔案；`git sparse-checkout list` 為 `sub`；主工作樹的檔案不變。`["nope"]` → 只有根目錄檔案。含 `../x` → 略過並警告。
- AC-306-12：`--worktree` 與 `EnterWorktree` 各執行一次 AC-306-09、AC-306-11 的建立部分，結果相同。
- AC-306-13：沒有設定 hook 與兩個鍵時，既有 worktree 測試全部通過，行為不變。

# 不做
`worktree.location`（只用於 Desktop SSH）、`--tmux`、`/batch`、`remote-control` 的 worktree 模式。

# 相依與分階段
- **A 階段（設定，SA-342）：** FR-306-11～17。前置 SA-189 的共用建立流程、D-171。
- **B 階段（hook，SA-343）：** FR-306-01～10。前置 SA-189；HTTP 部分等 REQ-305，背景會話部分等 REQ-084 與 REQ-283。

# 開放問題
- OQ-1【已決，PM 2026-12-23】：核准 FR-306-12，略過時印警告。
- OQ-2【lead】：`--worktree` 目前建在 `.ommd-worktrees/`，REQ-189 用 `.claude/worktrees/`。兩者共用建立流程時是否一併統一位置，請在派工前決定；CC 為 `.claude/worktrees/<name>`，分支 `worktree-<name>`。

# 建議里程碑
開放線，P3。A 階段 S，B 階段 M。

# 變更紀錄
- 2026-12-23：PM 採用（9bfe633a0），拆為 SA-342、SA-343。
- 2026-12-23：初版（SA，官方文件巡檢，cc-changelog UPTODATE v2.1.356）。
