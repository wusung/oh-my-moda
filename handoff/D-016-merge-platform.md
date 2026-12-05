**Task ID:** D-016
**From:** swe-1079（D-016-memory-dir worktree）
**To:** platform 批次（QA 併入批次 QA）
**Date:** 2026-12-05
**分支:** `D-016-memory-dir`（自 develop `9a30901` 建立，修復 commit `8327942`）
**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/D-016-memory-dir`（cargo root：`…/oh-my-moda`）
**對照:** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-016-swe-1079.md`、`/home/ubuntu/Workspace/oh-my-moda/handoff/D-016-scope-lead.md`
**環境基線:** `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md` `git log -1 --format=%h` = `77406af`，`wc -l` = 398

## cargo check 最後 5 行（真實輸出）

```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s
```

`cargo check --workspace` exit 0（僅既有 warnings：未用依賴／未使用 import，皆與本次改動無關；`cargo check --workspace --tests` 亦 exit 0，無指向 memory.rs 的警告）。**未跑 cargo build／cargo test**（交由平台批次）。

## rg DEFAULT_MEMORY_DIR（真實輸出）

```
$ rg -n "DEFAULT_MEMORY_DIR" /home/ubuntu/Workspace/oh-my-moda-wt/D-016-memory-dir
（無輸出，rg exit 1＝0 hit）
```

（改動前另有 2 筆歷史 QA 文件殘留引用，已一併改為「D-016 已移除」註記，見下）

## git log develop..HEAD

```
8327942 D-016: derive memory dir from git root via memory_dir_for
```

## 改了哪些檔與原因

1. `oh-my-moda/crates/oh-my-moda-agent/src/tool/memory.rs` — 本次核心：
   - 移除 `DEFAULT_MEMORY_DIR` 常數；新增導出函式 `memory_dir_for(cwd: &Path, home: &Path) -> Option<PathBuf>`（D-016 §2 / REQ-178 FR-178-04/06 實作本體）。
   - 導出規則：自 cwd 向上找最近含 `.git` 的目錄；`.git` 為目錄→該目錄為 root；`.git` 為檔案→解析 `gitdir:` 行（相對路徑以含 `.git` 檔之目錄為基準）→ 讀 `<gitdir>/commondir`（相對路徑以 gitdir 為基準）→ root＝common dir 之父目錄（linked worktree 與主 repo 共用同一 memory dir）；任何一步解析失敗→以含 `.git` 檔的目錄為 root（不報錯、不放棄、不退回固定路徑）。無 `.git`→ root = cwd。
   - key＝root 絕對路徑字串非 `[A-Za-z0-9]`→`-`（與 `oh-my-moda-cli/src/memory.rs::project_key_for` 同規則，跨 crate 不可 import，已在 agent crate 內複製並註明對應關係；未搬移模組、未新增依賴）。回傳 `<home>/.claude/projects/<key>/memory`。純檔案系統判定，未 spawn git。
   - `MemoryTool` 改持 `memory_dir: Option<PathBuf>`：`OMD_MEMORY_DIR` 非空優先（行為不變）；否則 `memory_dir_for(cwd, home)`；home 無法解析→`None`：**不自動擷取**（`invoke` 回 `written:false`）、stderr 一行警告（僅錯誤類別、不含內容）、絕不退回任何固定路徑。失敗語意沿用 SA-046：僅警告不影響 run。
   - 移除 `MemoryTool::new()` 與 `Default` impl（原語意即固定路徑）；`with_dir` 保留供測試；無橫向呼叫端受影響（唯一生產呼叫點 `agent.rs:372 MemoryTool::from_env()` 不動）。`find_project_root` 未動。
   - 新增 `#[cfg(test)]` 單元測試（見下「驗收」）。
2. `docs/test-reports/SA-046.md`、`docs/qa/SA-046.md` — 僅將 AC-4 兩處提及已移除常數的敘述改為「D-016 已移除／AC-4 失效」，消除殘留引用；不改寫歷史結論。
3. 無其他檔案變更（CLI、settings、REQ-178 範圍項目均未觸碰）。

## 驗收條件

1. `rg -n "DEFAULT_MEMORY_DIR"` 全倉 0 hit — **已達成**（輸出見上）。
2. 單元測試覆蓋（`cargo test --workspace` 由平台批次執行）— `crates/oh-my-moda-agent/src/tool/memory.rs` `#[cfg(test)] mod tests`：
   - git repo root 與子目錄 cwd → 同一 memory dir；
   - linked worktree（`.git` 檔＋`commondir` 夾具，純檔案 fixture，未 spawn git）與主 repo → 同一目錄（絕對與相對 `gitdir:`／`commondir` 兩種寫法）；
   - 非 git 目錄 → 以 cwd 導出；
   - `.git` 檔損毀三態：無 `gitdir:` 行／`commondir` 不存在／`commondir` 為空 → 一律以含 `.git` 檔目錄為 root；
   - `OMD_MEMORY_DIR` 覆寫優先（`from_env`）；
   - home 不可解析（空路徑）→ `None`（自動擷取停用）；
   - `project_key_for` 複製版與 CLI 規則一致性示例。
3. 整合斷言（批次 QA 執行）：兩個不同 git repo 各跑一輪自動擷取，產物分屬兩個 memory 目錄（AC-178-02 前置）。

## 已知限制／備註

- worktree 共享語意（2a）自本 commit 成立；REQ-178 落地時只需在 `memory_dir_for` 之上疊加設定鍵／注入／sweep，不需遷移既有 memory 檔。
- `cargo test` 未在本機執行，故單元測試之**執行結果**以平台批次為準；本機已驗證 `cargo check --workspace --tests` 通過（含測試目標編譯）。
- SA-046 文件僅去除對已移除常數的字面引用，歷史內容保持原樣。
