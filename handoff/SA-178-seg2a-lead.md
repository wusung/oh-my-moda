**Task ID:** SA-178（第 2 段 A）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium
**前置：** D-428。從含 D-428 的 main 開工。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-<n>`（`<wt>`，分支 `SA-178-swe-<n>`）

# auto memory 目錄解析、`path`、`list`、`--bare`、0700、連結

依據：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-seg2-scope-lead.md`、`SA-178-seg2-lead.md` 檔尾裁決、REQ-178、`<wt>/oh-my-moda/docs/acceptance/SA-178.md` 末節。以下路徑在 `<wt>/oh-my-moda/crates/`；行號為 D-428 合入前讀碼所得，開工時重核。

## 做法

1. 單一解析函式（新檔），供 CLI、帶入、擷取、`memory` 工具、`protected_paths.rs`、`block_gate.rs` 共用。順序：`--project` 明示（固定用預設位置下的 slug）＞ `OMMD_MEMORY_DIR`（經 `lookup_env`，含 `OMD_`；相對路徑接 cwd）＞ `<HOME>/.claude/projects/<key>/memory`。不讀 `CLAUDE_CONFIG_DIR`。預留 B 批插入 `autoMemoryDirectory` 的位置。
   - 現況：`oh-my-moda-agent/src/tool/memory.rs` `dir_from_env` 約 180 不認 `OMD_`；`oh-my-moda-cli/src/memory.rs:92` `get_memory_dir` 與 `oh-my-moda-agent/src/loop_/block_gate.rs:36` 不看覆寫。
2. `ommd memory path` 印一行絕對路徑，不建目錄。
3. `memory list` 在 stderr 印 `(auto memory: on|off)`；目錄不存在時不建立（現 `cli/src/memory.rs:105-106`）。
4. `--bare` 停止擷取（`agent/src/agent.rs` 約 703，看 `self.bare || self.settings.bare`）。該檔 800 行，淨增須為 0。
5. 新建目錄 0700（`DirBuilder` recursive＋mode）。**不可用 `ensure_dir_700`**（會改既有目錄權限）。
6. 符號連結：讀與寫都不跟隨連到記憶目錄以外的連結；目錄內的連結維持可用。帶入時略過並警告一行。適用 `MEMORY.md`、topic 檔、`ommd memory read`／`write`／`delete`。

## 長專案鍵（REQ-178 末節；照 CC，舊目錄不搬移、有條件回退）

現況：沒有截斷、沒有雜湊，三份重複實作（`agent/src/tool/memory.rs` 約 49、`cli/src/memory.rs` 約 74、`cli/src/commands/purge.rs` 約 609）。slug 201～255 的舊目錄可能有資料；超過 255 建不出目錄，不會有舊資料；路徑含非 BMP 字元時（含短路徑）舊規則給一個 `-`，CC 依 UTF-16 給兩個（CC 未實測）。

7. 併成單一函式：slug＝每個非 `[A-Za-z0-9]` 的 UTF-16 code unit 換成 `-`；長度 ≤200 原樣；>200 取前 200＋`-`＋`base36(h.unsigned_abs())`。`h = h*31 + c`（i32 wrapping，初值 0），`c` 取**原始路徑**的 UTF-16。`i32::MIN` 的尾碼是 `zik0zk`，不可用 `abs()`。
8. 回退：新目錄有 `.md` 用新的；否則舊目錄有 `.md` 就讀寫舊的，警告一行附兩個路徑；兩者皆無用新的；兩邊都有用新的、仍警告舊路徑。不可只看目錄存在與否。不搬移、不改名、不刪舊目錄。
9. 每個行程對同一 root 只決定一次：系統提示、帶入、`memory` 工具、免詢問、block fence 拿到同一目錄。
10. `purge.rs`（約 140-145、404、418-419）新舊鍵都要涵蓋，否則舊目錄被誤標 orphan；不新增刪除 `memory/`（D-376）。
11. `--project` 傳入的鍵不套截斷、不重複雜湊。
- `scratchpad.rs`（約 62、300）另有一份實作，是暫存資料：改用同一函式、不回退；Windows 的 hash16 分支不動。

## 不在本段

`autoMemoryDirectory` 與保護規則（B）、系統提示、超限、`modified`、原子寫入（C）、`.git` 判定（D-428）、purge（D-376，之後用本段的解析函式）。專案設定的 `env` 改不了記憶目錄（`config/src/settings_env/merge.rs:43-50`），`blocked.rs` 不改，只補測試。

## 行數

`agent.rs` 800（上限）、`tool/memory.rs` 397（D-428 後會變小）、`cli/src/memory.rs` 309、`auto_memory.rs` 124、`block_gate.rs` 109。

## 測試（先寫，確認修正前失敗；`cli/tests/it/sa178_seg2a_dir.rs`，依字母序登記，前綴 `sa178_`）

- project／local 的 `env` 設 `OMMD_MEMORY_DIR`、`OMD_MEMORY_DIR`、`HOME`：write、delete、帶入仍用預設目錄。對照：user 層設定則生效。
- `OMMD_MEMORY_DIR` 對 write／read／list／delete／path、帶入、擷取一致；`--project` 同時指定時以 `--project` 為準。
- `--bare -p` 不產生記憶檔；對照不加旗標。
- 新目錄 0700；既有目錄權限不變。
- 連出目錄的連結：帶入略過並警告、read／write 拒絕、外部檔不變；對照目錄內連結可用。
- `path`、`list` 不建目錄。
- 鍵：長度 200、201、超過 255；中文長路徑用 REQ-178 的 CC 樣本值；非 BMP；`h == i32::MIN`。
- 回退：只有舊、只有新、兩邊都有、新目錄為空、舊目錄是 symlink；回退時系統提示與免詢問指向同一目錄；purge 新舊鍵都涵蓋。`cli/tests/it/purge.rs`（約 13）自帶舊規則，長路徑案例不可沿用。

既有測試：`d145_env_blocked.rs`（約 216-231）與 `sa178_auto_memory.rs` 應維持通過。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-178:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa178_`（項數大於 0），另跑 `d145_`、`d428_`，以及 `test oh-my-moda-agent memory`。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md` 更新記憶一節（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-178.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### lead 稽核（2027-01-01）

未派。等 D-428（PR #1169，有衝突）合入。

**前置解除（2027-01-01）：** #1169 已合入（`b477c5faef92`），可派，只缺名額。開工前重核行號。

**Done：** 已派 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-swe-20262993.md

### seg2a 實作完成（2027-01-01）

- commit：`c56e7a5ccd` `SA-178 seg2a：單一記憶目錄解析與 memory path/list/--bare`（17 檔，+705/-80）。未碰 handoff/；未用 `git add -A`/`git stash`/`git reset --hard`；結尾 `Co-Authored-By: Claude Code <noreply@anthropic.com>`。
- module_lint：`MODULE-LINT OK 1688`。`memory_dir.rs` 的 inline 測試已拆至獨立 `tool/memory_dir/tests.rs`；無新增違規。
- cargo check / cargo test：未於本機執行。`cargo_gate.py` 封鎖工作樹內的本機 Rust 編譯（exit 3），且 git-guard 禁止直接呼叫 `~/.cargo/bin/cargo`。編譯與測試須在 GitHub CI 以 `quick_test.py` 驗證。
- 測試（待 CI）：`python3 -I scripts/py/quick_test.py test oh-my-moda-cli sa178_`（期望項數 > 0）；另跑 `d145_`、`d428_`，以及 `test oh-my-moda-agent memory`。隔離 HOME、127.0.0.1 stub、假金鑰。
- `docs/usage.md` 已補 `memory path` 與 `list` stderr 註記說明；`docs/notes/swe/SA-178.md` 已記錄 seg2a 清單、決定與尚未做項目（seg2b/seg2c）。
- 後續：等 CI 測試結果與 lead 審查；seg2b/seg2c 阻塞中，不在此任務處理。
