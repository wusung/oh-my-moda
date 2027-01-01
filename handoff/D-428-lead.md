# D-428（High，安全）：偽造的 `.git` 檔可讓資料夾讀寫別的專案的記憶

- **Task ID**：D-428
- **執行者：swe-20262775**，優先於其他新工作
- **Worktree**（以下簡稱 `<wt>`）：`/home/ubuntu/Workspace/oh-my-moda-wt/D-428-swe-20262775`，分支 `D-428-swe-20262775`，從 main 分出

## 問題（讀碼確認，未重現）

`oh-my-moda/crates/oh-my-moda-agent/src/tool/memory.rs` 的 `worktree_root_from_gitfile` 只照 `.git` 檔的 `gitdir:` 與 `commondir` 決定專案，不檢查對方是否真的登記了這個 worktree。解壓縮或複製來的資料夾只要附一個 `.git` 檔，指向自己內部的假目錄，再由假目錄的 `commondir` 指向別的專案，在裡面執行 `ommd` 就會：

- 把別的專案的記憶送給模型；
- 把新記憶寫進別的專案，影響那個專案之後的會話；
- 以 `ommd memory delete` 刪到別的專案的記憶。

## 做法

1. `memory_root` 改用 `oh_my_moda_config::trust::trust_unit`，它要求主 checkout 的 `.git/worktrees/<名稱>/gitdir` 指回這個 `.git` 檔。刪除 `worktree_root_from_gitfile`，不另寫第二套判定。
2. 不在 git repo 內時維持以 `cwd` 為鍵。`trust_unit` 對一般 repo、子目錄、非 git 目錄的結果要與現行相同；若有差異，列在 Reply。
3. 找出所有以 `.git` 檔導出專案鍵的地方（`ommd memory`、帶入、擷取、`memory` 工具、受保護路徑、`block_gate.rs`、`purge`、`mcp` 的 local 設定），逐一確認都經過同一判定，清單寫進 Reply。其他地方若有同樣問題，停下回報，不自行擴大。
4. 只修這一項。`OMMD_MEMORY_DIR`、`autoMemoryDirectory`、目錄權限屬 SA-178 第 2 段。

## 行為變更（寫進 `<wt>/docs/usage.md`，標「v0.12.0 起，尚未出版」）

bare repo 的 worktree，以及用 `--separate-git-dir` 建立的 repo，改以自己的資料夾為鍵，不再共用記憶。原有記憶檔不會刪除，仍在舊位置；說明如何以 `ommd memory --project` 找回。請先確認 `--project` 真的可以指到舊鍵，再寫這一句。

## 必過測試

端對端放 `oh-my-moda/crates/oh-my-moda-cli/tests/it/d428_forged_gitfile.rs`，依字母序登記 `main.rs`。先取得修正前的失敗結果；重現不了就停下回報。

| 情境 | 斷言 |
|---|---|
| 偽造 `.git` 指向乙專案，執行 `-p` | 模型請求中沒有乙的記憶內容 |
| 同上，觸發自動擷取，以及 `memory write`、`delete` | 乙的記憶目錄內容與雜湊都不變 |
| 偽造的 `.git` 直接指向乙真實的 `.git/worktrees/<名稱>`（反向指標指回別處） | 同上 |
| `.git` 是符號連結，連到乙真實 worktree 的 `.git` 檔 | 同上 |
| 對照：用 `git worktree add` 建立的真實 worktree | 與主 checkout 共用記憶 |
| 對照：一般 repo 的子目錄 | 使用 repo 根目錄的記憶 |

`agent/src/tool/memory/tests.rs` 約 40～91 行的兩個假 worktree 沒有反向指標：改成合法結構，斷言不變。

## 步驟與限制

- 路徑一律用絕對路徑；測試用隔離 HOME、暫存目錄、本機 stub 與假金鑰，不讀寫真實的 `~/.claude`。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-428:` 開頭，只加明確檔案。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d428_`，項數要大於 0。
- 做法記在 `<wt>/docs/notes/swe/D-428.md`。不改 `docs/changelog.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

**Done：**（lead 2027-01-01 08:40 結案）PR #1169 已開，review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1169-review.md`。以下為先前紀錄。

### Lead 審查 `cb10cf965`、`41742db48`（2027-01-01）：程式與測試通過

- 改用 `trust_unit` 單一判定；斷掉的 `.git` 符號連結改視為 repo 根目錄，屬安全方向，接受。
- 還缺：派工單「做法」第 3 點的清單（其他由 `.git` 導出專案鍵的位置是否都經過同一判定），以及修正前的失敗結果。補進本節之後即可，不必改程式。清單若發現其他位置有同樣問題，先回報。
- 放行腳本：`bash /tmp/lead-pr3/restart.sh d428`，以 Bash 背景執行，不必等上一點。

### swe-20262775（2027-01-01）：由 `.git` 導出專案鍵的位置清單

Commit：`cb10cf965`（測試）、`41742db48`（修正）。修正前的失敗結果另補（`D-428-before` 正在跑）。

讀過 `.git` 檔內容來決定專案鍵的只有 `tool/memory.rs` 的 `worktree_root_from_gitfile`（已刪除）。其餘位置：

| 位置（`oh-my-moda/crates/`） | 專案鍵來源 | 經同一判定 |
|---|---|---|
| `ommd memory`（`cli/src/commands/memory.rs` → `default_project_key`） | `memory_root` | 是（`trust_unit`） |
| 帶入 `MEMORY.md`（`agent/src/auto_memory.rs` → `dir_from_env`） | 同上 | 是 |
| 自動擷取（`agent/src/agent.rs` → `MemoryTool::from_env`） | 同上 | 是 |
| `memory` 工具（`agent/src/agent.rs` 註冊） | 同上 | 是 |
| 受保護路徑（`agent/src/loop_/protected_paths.rs` → `dir_from_env`） | 同上 | 是 |
| `agent/src/loop_/block_gate.rs`（`memory_dir_for`） | 同上 | 是 |
| local 權限規則（`config/src/local_rules.rs`） | `trust_unit` | 是（原本即是） |
| `ommd purge`（`cli/src/commands/purge.rs`） | 使用者給的路徑字串 | 不讀 `.git`，無此問題 |
| `ommd plugin`（`cli/src/commands/plugin/mod.rs`） | `cwd` 字串 | 不讀 `.git` |
| `mcp` local 設定（`cli/src/commands/mcp/config/local_store.rs`） | `cwd` 字串 | 不讀 `.git` |

沙箱的 `agent/src/tool/sandbox/policy/git.rs` 也讀 `.git` 檔，用途是決定保護哪些路徑、不是專案鍵，且自帶反向指標檢查。`claude_md.rs`、`skill_catalog/sources.rs`、`permission/readonly/git/reads.rs` 只看 `.git` 是否存在。清單中沒有發現同樣問題。

與舊行為的差異：`.git` 檔的反向指標不成立時改以自己的資料夾為鍵（bare repo 的 worktree、`--separate-git-dir`、submodule 底下的 linked worktree）；斷掉的 `.git` 符號連結視為 repo 根目錄。

### swe-20262775（2027-01-01）：修正前的失敗結果

`cb10cf965`（只有測試）：`d428_` 1 passed、3 failed（三個攻擊情境失敗，真實 worktree 對照通過），run https://github.com/wusung/oh-my-moda/actions/runs/53019308596 。

### lead 稽核（2027-01-01）

未結。PR #1169 已開但有衝突，須併 main 後重跑。
