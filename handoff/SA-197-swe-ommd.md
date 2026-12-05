**Task ID:** SA-197
**From:** lead（wD:pT） **To:** swe-ommd（pane wD:pDM）
**日期：** 2026-12-05
**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd`（分支 `SA-197-swe-ommd`，自 develop `dd83ca8` 開）
**cwd：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd/oh-my-moda`（cargo 指令在此執行）

## 背景
使用者決定第一個 ommd swe 任務即 SA-197（session scratchpad 目錄，CC 對齊）。REQ-197 已定稿、六個 OQ 全數裁決（PM：OQ-1/4/5；Lead：OQ-2/3/6，見 REQ 內「開放問題」節）。M3。

## 需求來源（先讀）
`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-197-scratchpad.md`（全文必讀，含 FR-197-01～10、NFR-197-01～04、AC-197-01～11、OQ 裁決、依賴章節）。

## 工作項目（實作全部 FR）
1. **FR-01/05**：session 建立時立即建立 scratchpad（Unix `<root>/ommd-<uid>/<slug>/<session-id>/scratchpad/`，`OMMD_TMPDIR` 可覆寫根；Windows `<%TEMP%>\ommd\<hash16>\<session-id>\scratchpad\`，hash16＝slug 之 SHA-256 前 16 hex）；`ommd-<uid>` 層 `0700`；已存在沿用。
2. **FR-02**：scratchpad 路徑（含子樹）讀/寫/改**不觸發權限提示**；使用者 `deny` 規則優先；plan 模式放行寫入（deny 仍優先）；納入 REQ-172（blockWritesOutsideWorkingDirectories）豁免語義。
3. **FR-03**：system prompt 組裝時（CLAUDE.md 階層之後）注入說明段（絕對路徑、優先於 /tmp、隨 session 清除、交付物寫回專案）；**bare 模式（`--bare`）不注入**（OQ-3）；非 bare（含 `-p`）一律注入。
4. **FR-04**：本 REQ 不實作刪除（繫於 REQ-069/176）；僅保證路徑語義與文件說明。
5. **FR-06**：PreToolUse／Stop hook 共通 JSON 加 `"scratchpad_dir": "<絕對路徑>"`（`crates/oh-my-moda-hooks/src/hook.rs`，僅新增欄位）；Bash 子程序環境注入 `OMMD_SCRATCHPAD_DIR`。
6. **FR-07**：`OMMD_DEBUG=1` log 印出 scratchpad 路徑；若 `/status` 或等效診斷存在且列 session 資訊，一併列出。
7. **FR-08/09**：任何失敗（根目錄不可寫、symlink、長度、slug 失敗）→ stderr 一次警告、本 session 停用 scratchpad（不注入 prompt／hooks 不帶欄位／豁免不生效）、session 照常、**不得 panic**；建立 `ommd-<uid>` 時 symlink 或屬主不符 → 拒用該樹。使用 `O_NOFOLLOW` 或建後 fstat 驗證型別與屬主。
8. **FR-10**：`--help`／使用者文件說明路徑規則、`OMMD_TMPDIR`、生命週期、「交付物寫回專案」、**bare 模式下模型不自動知道路徑**。

## 步驟
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`；回覆開頭附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md` 輸出。
2. Read REQ-197 全文（上方絕對路徑）。
3. 探索定位實作點（例：session 建立與 transcript 路徑 `crates/oh-my-moda-cli/src/main.rs`／`session.rs`；system prompt 組裝；`crates/oh-my-moda-hooks/src/hook.rs`；權限／REQ-172 相關模組；plan mode；bare mode）。先 `grep`/Read 確認實際結構再動手。
4. 依 FR 逐項實作；可寫單元測試（路徑/hash/權限/降級邏輯）；**不執行 `cargo test`**（平台批次執行）。
5. `cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-197-swe-ommd/oh-my-moda && cargo check --workspace`，修到 exit 0；貼最後 5 行真實輸出。
6. `git add <你改的檔案>`（**禁止 `git add -A`／`git add .`**）；commit，訊息以 `SA-197:` 開頭；**不 merge、不 push、不動 develop／main**。
7. 寫合併單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-197-merge-platform.md`，內容：Task ID、分支、worktree、`cargo check` 最後 5 行、`git log --oneline develop..HEAD`、改動檔案與原因、FR→實作位置對照、AC 覆蓋狀態（哪些測了、哪些靠平台批次驗）、已知限制（如 Windows 無 CI → hash 單元測試代替 AC-197-10）。寫完後執行 `herdr agent prompt wD:pT "SA-197 合併單已交"`；若失敗就算了，推進器會偵測檔案。

## 限制
- 只在 worktree 內作業；不碰主 tree、develop worktree、其他 worktree；不 push、不 fetch。
- 不改 backlog、不改 REQ 檔（SA 職權）。
- 不跑 `cargo test`、`cargo build --release`。
- hooks（git-guard 等）為強制防護：被擋下時不要繞過，改在合併單註明。
- 環境：`OMD_MAX_ITERATIONS=100` 已設；hooks 生效；`OMMD_*` 為正式命名（REQ-184）。

## 驗收（平台批次執行，供你自查）
AC-197-01～11（見 REQ）。實作時以 fake model／既有測試基建思路設計；平台將實際跑 `cargo test --workspace`。
