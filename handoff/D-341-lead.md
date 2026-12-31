**Task ID:** D-341
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md` 的「第二輪 1：D-341 派工規格」
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 的 REQ-189，FR-189-30、AC-189-19、38、39

# `--continue` 依會話結束時所在的目錄挑選

依規格實作，一個 commit。lead 裁決：

- `--worktree` 啟動的會話以 `ExitWorktree` 離開後，把 `record.cwd` 改寫成原目錄。只在離開成功後才寫；寫入失敗時警告，不影響離開的結果。
- 動手前先列出所有讀取 `record.cwd` 的位置（`--resume`、會話清單、背景工作階段、資料夾信任、清理），逐一確認改寫後行為仍正確，寫進 Reply。有任何一處會改變信任或權限的判定，先停下回報。
- `--resume <id>` 的行為不變，要有對照測試。
- 規格點名要改的既有測試（`l8`、`l3` 中 `--continue` 的例子）是條文改變所致，可以改；其他既有斷言不可放寬。

## 步驟

1. 先讀規格與條文，核對行號（main 可能已前進）；與規格不符時寫進 Reply 通知 lead，不要自行改設計。
2. 用 Edit／Write 修改 `<wt>` 內的檔案。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。
4. 只加明確檔案，訊息以 `D-341:` 開頭。`<wt>/docs/usage.md` 的新說明標「v0.12.0 起，尚未出版」，做法記在 `<wt>/docs/notes/swe/D-341.md`。
5. 把 commit 與實際輸出寫進 Reply，停下通知 lead 審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 測試一律用隔離 HOME、假金鑰與暫存 repo，不對主 tree 的 `.git` 做實驗。

## Reply

### Lead 核對（2027-01-01）：排隊中，尚未派出

swe 名額 4/4 已滿。Low，排在 Medium 以上的項目之後。開工時注意：`--resume` 的對照測試只斷言載入的對話，不要斷言 `pwd`。

### Lead 補充（2027-01-01，依 triage 複核）

1. `d235_worktree_state.rs` 第 220 行附近（l8）的前提會過期，已核准修改；第 225 行附近（l3）先不改，測試失敗再回報。
2. 驗收腳本 `D-235.sh` 的 AC-189-19e（`--continue` 接回已進 worktree 的會話）前提也會過期。swe 不改腳本；合入並部署後由 qa 改寫。
3. `async_main` 目前 416 行、上限 444，單內的行數以此為準。

### Lead 派工（2027-01-01）

**執行者：swe-20262788**。`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-341-swe-20262788`（分支 `D-341-swe-20262788`，從 main 分出）。與 SA-199 都會動到會話紀錄相關程式，有衝突由後合入者解。送審時註明哪些測試還沒有結果。
