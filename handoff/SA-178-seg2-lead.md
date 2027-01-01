**Task ID:** SA-178（第 2 段）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，含安全修正（`.git` 指向他專案；是否另開 defect 先行待裁決）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-<n>`（`<wt>`，分支 `SA-178-swe-<n>`，從 main 建）

# auto memory 目錄解析與其餘項目

依據：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-seg2-scope-lead.md`、REQ-178、`<wt>/oh-my-moda/docs/acceptance/SA-178.md` 末節。以下路徑在 `<wt>/oh-my-moda/crates/`，只讀碼，未執行。

## 現況

- `oh-my-moda-agent/src/tool/memory.rs`：`memory_dir_for` 約 34、`dir_from_env` 180（不認 `OMD_`）、`from_env` 188（認）。
- `oh-my-moda-cli/src/memory.rs:92` `get_memory_dir` 不看覆寫；`oh-my-moda-agent/src/loop_/block_gate.rs:36` 也不看。
- **安全核對（scope 單要求）：** 專案／local 設定的 `env` 改不了記憶目錄（`config/src/settings_env/merge.rs:43-50` 只採 managed、`--settings`、user；未找到 `.env`、plugin env、hooks 寫父行程環境的路徑）。`blocked.rs` 不改，**只補回歸測試**。
- **實際缺口：** `tool/memory.rs:83-134` 解析 `.git` 檔不驗反向指標。解壓或複製來的資料夾放 `.git`（`gitdir:` 指向資料夾內假目錄，其 `commondir` 指向他專案）即可讀入他專案記憶並寫入、刪除。`git clone` 帶不進 `.git` 檔。讀碼推得，未重現。

## 做法與裁決

1. 單一解析函式，供 CLI、帶入、擷取、`memory` 工具、`protected_paths.rs`（約 60 行）、`block_gate.rs` 共用。順序：`OMMD_MEMORY_DIR`（經 `lookup_env`；相對路徑接 cwd）＞ `autoMemoryDirectory` ＞ `<HOME>/.claude/projects/<key>/memory`。不讀 `CLAUDE_CONFIG_DIR`。`--project` 明示時固定用預設位置下的 slug。
2. `memory_root` 改用 `oh_my_moda_config::trust::trust_unit`（`trust.rs:76`，有驗證），不另寫 worktree 判定。
3. `autoMemoryDirectory`：絕對路徑或 `~/`，否則警告一行並忽略。project／local（含 `ommd.json|yaml`）未信任時忽略並警告；`blockReadsOutsideWorkingDirectories` 生效時 repo 指定的目錄不讀不寫。走既有設定載入（D-414 快照）。
4. 受保護路徑的 `.md` 例外（`config/src/permission/protected/session.rs:39`）**不套用**到 project／local 指定的目錄，避免指向 `~/.claude` 後免詢問改 `CLAUDE.md`。
5. `ommd memory path` 印一行絕對路徑，不建目錄。`memory list` 在 stderr 印 `(auto memory: on|off)`；目錄不存在時不再建立（現 `cli/src/memory.rs:105-106`）。
6. `--bare` 停止擷取（`agent/src/agent.rs` 約 703，看 `self.bare || self.settings.bare`）。該檔 800 行，淨增須為 0。
7. 新建目錄 0700（`DirBuilder` recursive＋mode）。**不可用 `ensure_dir_700`**（會改既有目錄權限）。
8. CLI 與擷取寫檔改為同目錄暫存檔＋rename；暫存檔名不得以 `.md` 結尾。
9. 擷取檔加 `metadata.modified`（UTC `YYYY-MM-DDTHH:MM:SSZ`）。
10. 寫後 `MEMORY.md` 超限（沿用 `agent/src/auto_memory.rs` 的 200 行／25,000 字元判定）：檔案保留；CLI 回非 0 並要求重寫索引；擷取只印 `warning:`。
11. 加入教模型寫記憶的系統提示段落（參考 `<wt>/oh-my-moda/docs/architecture/SA-178/cc-2.1.357-system-section.txt`，自行撰寫、不照抄）；關閉、`--bare`、`--safe-mode`、子代理不帶。

## 不在本單

- purge 刪記憶：D-376（`commands/purge.rs` 約 100 行目前不含 `memory/`）。
- `CLAUDE_CONFIG_DIR`、SA-279。

## 要問 sa（未實測不得自定）

- CC 對記憶目錄內寫入是否免詢問；project 指定目錄時是否相同。
- 模型以 Write／Edit 寫記憶時是否補 `modified`、超限是否回錯誤。
- 記憶目錄內符號連結（`MEMORY.md`、topic 檔）的讀寫行為。
- 超過 200 字元的 key 截斷加雜湊（REQ-069 實測）所用演算法。

## 行數

`agent.rs` 800（上限）、`tool/memory.rs` 397、`cli/src/memory.rs` 309、`auto_memory.rs` 124、`block_gate.rs` 109；解析函式放新檔。

## 測試（先寫，確認修正前失敗；`cli/tests/it/sa178_*.rs`，依字母序登記）

- project／local 的 `env` 設 `OMMD_MEMORY_DIR`、`OMD_MEMORY_DIR`、`HOME`：write、delete、帶入仍用預設目錄。對照：user 層設定則生效。
- 偽造 `.git` 指向他專案：不讀、不寫、不刪對方記憶。對照：真實 `git worktree` 共用。
- `autoMemoryDirectory`：各層、相對路徑、未信任、blockReads；project 指定時寫 `.md` 仍受保護。
- `OMMD_MEMORY_DIR` 對 write／read／list／delete／path、帶入、擷取一致。
- `--bare -p` 不產生記憶檔；新目錄 0700、既有目錄權限不變；list 註記、超限、`modified`。

## 前提失效的既有測試

- `agent/src/tool/memory/tests.rs:40-91`：兩個假 worktree 沒有反向 `gitdir`。改為合法結構；偽造情形另立斷言為不跟隨。
- `d145_env_blocked.rs`（約 216-231，user 層 `env`）與 `sa178_auto_memory.rs` 現有案例應維持通過。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-178:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa178_`（項數大於 0），另跑 `d145_`、`d135_`，以及 `test oh-my-moda-agent memory`。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md` 更新記憶一節（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-178.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前待裁決（附 triage 建議）

1. lead：拆三張依序合入（A 解析函式、`.git` 修正、`path`、`list`、`--bare`、0700；B `autoMemoryDirectory` 與保護；C 系統提示、超限、`modified`、原子寫入。C 依賴 sa）。建議拆。
2. lead／pm：`.git` 修正另開 defect 先行。建議是。改用 `trust_unit` 後 bare repo 的 worktree 與 `--separate-git-dir` 版面會以自身目錄為鍵。
3. pm：`--project` 與 `OMMD_MEMORY_DIR` 同時指定時誰優先（擬 `--project`）。
4. pm：超限單位（FR-178-07 寫 25KB，FR-178-05 寫 25,000 字元；擬字元）。
5. lead：裁決 4 的保護是本稿新增，可能與 CC 不同。
6. lead：符號連結目前帶入與 `ommd memory read`／`write` 都跟隨；trusted 專案把目錄指進 repo 時，`MEMORY.md` 連結可把任意檔案帶進模型。建議不跟隨連出記憶目錄的連結。
7. pm：D-376／SA-069（FR-069-22 要處理 `autoMemoryDirectory`）與本單的順序。

## Reply

### Lead 與 pm 裁決（2027-01-01）

- `.git` 偽造已另開 **D-428（High）** 先修，本單第 2 點移出；從含 D-428 的 main 開工。
- 拆三張依序合入，照 triage 建議：A 解析函式、`path`、`list`、`--bare`、0700；B `autoMemoryDirectory` 與保護；C 系統提示、超限、`modified`、原子寫入（等 sa 補測）。
- `--project` 明示時優先於 `OMMD_MEMORY_DIR`。超限單位是 25,000 字元（pm）。
- 裁決 4 的保護採用：由專案指定的目錄不享有 `.md` 免詢問，比 CC 嚴也接受，請 pm 於 B 開工前核准。
- 符號連結：讀寫都不跟隨連到記憶目錄以外的連結；目錄內的連結維持可用。帶入時略過並警告一行。放在 A，不等 B。
- 順序：D-428 → 本單 → D-376（用同一個解析函式，並等 SA-069）。

### triage（2027-01-01）：本單已拆分，**不可再依本單派工**

改派 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-seg2a-lead.md`、`SA-178-seg2b-lead.md`、`SA-178-seg2c-lead.md`（同目錄），依序合入。`.git` 部分由 `D-428-lead.md` 承接。

### Lead 裁決：sa 補測後（2027-01-01，依據 c1071c5e4、REQ-178 末節）

- **A：** 專案鍵過長時照 CC 截斷並加雜湊，放進單一解析函式。舊的長鍵目錄若已存在，不可讓記憶無聲消失：triage 先查現行長鍵的實際行為，再定相容做法。
- **B：** 預設目錄與使用者層指定的目錄，`.md` 寫入免詢問，照 CC。專案或 local 設定指定的目錄仍要詢問，pm 已核准（FR-178-03）。
- **C：** `metadata` 三個欄位、超限時寫入成功並另附訊息、160 行或 20,000 字元起預警，照 CC。sa 的前置已解除，只剩等 B 合入。
