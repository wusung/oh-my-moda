**Task ID:** D-375
**From:** lead　**To:** swe-20262792
**優先度：** High（安全）
**執行者：** swe-20262792
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792`，分支 `D-375-swe-20262792`，從目前的 main 開出（以下簡稱 `<wt>`）

# 主機端以改名取代檔案後，沙箱對該檔的保護會消失

## 正本

`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next4-20261231-triage.md` 的「沙箱掛載失效」一節：實測、根因、寫入點與必過測試。本單有不同之處時，以本單為準。

## 根因

沙箱逐檔掛載來保護或隱藏檔案。主機端以 `rename` 取代該檔時，執行中沙箱內的掛載會被卸除：設定檔變成可寫，被隱藏的檔案變成可讀。

## Lead 裁決

1. **範圍加上憑證檔。** `oh-my-moda-agent/src/auth/store.rs:131` 也用改名寫回 `~/.ommd/.credentials.json`，沙箱同樣是逐檔隱藏。這是讀碼推定，由測試證實；不論結果，都改成原地寫入。
2. **原地寫入的做法**（新檔 `oh-my-moda-config/src/file_update/in_place.rs`）：
   - 目標已存在：解析連結後以不跟隨連結的方式開啟，確認是一般檔案，在同一個 inode 寫入。
   - 新內容比舊內容短時，後面先補換行到舊長度，一次寫完，再 `set_len` 到新長度。這樣沒有持鎖的讀取者看到的內容仍是合法 JSON。
   - 寫入失敗時把舊內容寫回並回報錯誤。
   - **不留備份檔**（取代規格的「0600 備份」）：憑證檔的備份不在沙箱的隱藏清單內。
   - 權限在同一個檔案描述子上設定，憑證維持 0600；完成後 `sync_all`。
   - 目標不存在：沿用現有的暫存檔＋改名。
   - 保留各處現有的鎖與「內容是否被改過」的檢查。
3. **寫入點：** 規格列出的全部，加上 `auth/store.rs`、`plugin/state.rs:108`、`plugin/hook_notice.rs:102`。再以 `rg 'persist\(|fs::rename'` 逐一核對：凡是目標屬於沙箱的受保護或隱藏清單（`tool/sandbox/policy.rs`、`tool/sandbox/credentials.rs`）都要改；不改的在 Reply 寫明理由。
4. **外部程式的改名擋不住**（編輯器、`git config`、`npm login` 等），在 `docs/usage.md` 的沙箱一節寫明，標「v0.12.0 起，尚未出版」。
5. 「檔案原本不存在」的情形補測一次，結果寫進 Reply。

## 三個 commit，各自停下等審查

1. 共用函式與單元測試，套用到 `file_update.rs`、`local_rules.rs`、`entry_edit.rs`、`local_choices.rs`。
2. `auth/store.rs` 與其餘寫入點。
3. 整合測試 `cli/tests/it/d375_in_place.rs`、`docs/usage.md`、筆記 `<wt>/docs/notes/swe/D-375.md`。

## 必過測試

規格表格的全部（「備份存在」那列改為「寫入失敗時內容仍是舊的，沒有殘留檔案」），另加：

| 斷言 | 對照 |
|---|---|
| 背景沙箱命令執行中，主機端以假 token 更新 `~/.ommd/.credentials.json`，之後命令仍讀不到內容 | 同一命令讀得到 HOME 內的一般檔案；憑證更新確實寫入 |
| 新內容比舊內容短：檔案是合法 JSON、沒有殘留的尾端 | 新內容較長 |
| 目標是連結：寫到連結的目標，連結保留 | 一般檔案 |
| 權限不變，憑證維持 0600 | 原本 0644 的設定檔維持 0644 |

先寫憑證那一項測試，並確認在改之前的程式會失敗；若不會失敗，把實際結果寫進 Reply。

## 步驟

1. Read 規格與每個寫入點。用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `D-375:` 開頭。
3. 每個 commit 完成後，把 commit 與實際輸出寫進 Reply（用 `###` 標題），通知 lead，停下等審查。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不開 PR、不合併、不移除 worktree。
- 測試只用隔離 HOME 與假憑證，不讀取真實的 `~/.ommd`、`~/.claude`、`~/.ssh`、`~/.aws`、`~/.config`、`~/.gitconfig`；不對真實 repo 做沙箱實驗。
- 不放寬、不刪除既有測試；需要改時先停下回報。不用 `git add -A`、`git stash`、`git reset --hard`。

## Reply

### Lead 補充（2026-12-31）：憑證檔的背景

憑證檔的情況先前已實測成立（`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-258/design.md` 附錄），完整的解法是 D-361（移到整個隱藏的目錄）。本單對 `auth/store.rs` 只做「檔案已存在時原地寫入」，不處理首次登入與刪除後重建；這兩種情況留給 D-361，不必補測。
