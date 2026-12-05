**Task ID:** D-016
**From:** Lead
**To:** PM
**Date:** 2026-12-05
**目的:** 定義 D-016（SA-046 自動擷取寫死 `DEFAULT_MEMORY_DIR` 的最小修復）的實作邊界。backlog 已授權「實作方式由 Lead 定案，須與 REQ-178 FR-178-04/05/06 之 memory_dir_for 導出規則相容、不得與未來 REQ-178 衝突」；本檔即該定案。PM 若認為超出 backlog 描述，請於回覆中指出；否則視為邊界定案，供後續派工與批次驗收引用。

## 現況（實測 2026-12-05）

- `crates/oh-my-moda-agent/src/tool/memory.rs:10`：`const DEFAULT_MEMORY_DIR: &str = "/home/ubuntu/.claude/projects/-home-ubuntu-Workspace-oh-my-moda/memory";` — 所有專案、所有機器上的自動擷取都寫入此絕對路徑（跨專案污染）。
- 生產路徑唯一入口：`crates/oh-my-moda-agent/src/agent.rs:372` `MemoryTool::from_env()` → `OMD_MEMORY_DIR` 有設則用之，否則 `with_dir(DEFAULT_MEMORY_DIR)`。
- `crates/oh-my-moda-cli/src/memory.rs:75 project_key_for`（非 `[A-Za-z0-9]` → `-`）與 `get_memory_dir`（以 cwd 字串直接替換，非 git-root）— `ommd memory` 現行導出，本 defect 不動它。
- REQ-178（SA-178 列）已裁決：FR-178-04 預設目錄 `<config-dir>/projects/<key>/memory/`、`<key>` 由 **git repo root** 導出（最近含 `.git` 的祖先目錄；worktree 的 `.git` 檔亦計；reuse `find_project_root` 邏輯）；worktree 共享同一目錄；三處（`ommd memory`／MemoryTool／MEMORY.md 注入）共用新建 `memory_dir_for`；FR-178-06 移除 `DEFAULT_MEMORY_DIR`、`OMD_MEMORY_DIR` 保留為測試隱藏開關。
- `find_project_root`（`crates/oh-my-moda-agent/src/claude_md.rs:54`）：自 cwd 向上逐層找 `.git`（`exists()` 對目錄與檔案皆 true），無則回 cwd。注意：linked worktree 下它回傳 **worktree 根**，與 FR-178-04 的 worktree 共享語意不符，D-016 不可直接複用此行為做 key。

## 邊界裁定

1. **移除** `DEFAULT_MEMORY_DIR` 常數；全倉不得殘留引用（驗收用 `rg -n "DEFAULT_MEMORY_DIR"` = 0 hit）。
2. **單一導出函式** `memory_dir_for(cwd: &Path, home: &Path) -> Option<PathBuf>`（置於 agent crate，`memory.rs` 或 `claude_md.rs` 旁），規則：
   a. 自 `cwd` 向上找最近含 `.git` 的目錄：
      - `.git` 為目錄 → 該目錄為 root；
      - `.git` 為檔案 → 讀其 `gitdir: <path>` 行；再讀 `<gitdir>/commondir`（存在時，相對路徑以 gitdir 為基準解析）得 common dir，root = common dir 的父目錄（linked worktree → 主 repo 根，與 FR-178-04 worktree 共享一致）；解析任何一步失敗 → 以含 `.git` 檔的目錄本身為 root（不報錯、不放棄）。
      - 無 git → root＝cwd（與 `find_project_root` 一致）。
   b. key = root 絕對路徑字串中非 `[A-Za-z0-9]` 字元 → `-`（與 `project_key_for` 完全同規則；跨 crate 不可 import，於 agent crate 內複製該 7 行並註明對應關係；不因此搬移模組、不新增依賴）。
   c. 回傳 `<home>/.claude/projects/<key>/memory`。
   d. **不 spawn git 子行程**（純檔案系統判定，與 `find_project_root` 同風格）。
3. `MemoryTool::from_env()`：`OMD_MEMORY_DIR` 非空 → 優先（不變）；否則 `memory_dir_for(cwd)`；`home` 無法解析（無 HOME 且 dirs 失敗）→ **不自動擷取、stderr 一行警告（僅路徑／錯誤類別，不含內容）**；**絕不**退回任何固定路徑（含 `~/.claude/projects` 根目錄或 cwd 直寫）。失敗語意沿用 SA-046：僅警告、不影響 run。
4. `MemoryTool::new()` 移除或改為同一導出（不得殘留寫死路徑）；測試一律 `with_dir`／`OMD_MEMORY_DIR`。
5. **不在範圍**（不得順手實作，屬 REQ-178）：`autoMemoryEnabled`／`autoMemoryDirectory`／`CLAUDE_CODE_DISABLE_AUTO_MEMORY`；MEMORY.md 啟動注入；`cleanupPeriodDays`；`ommd memory` CLI 任何行為／輸出變更（含 `ommd memory path`）；frontmatter `modified`；`/memory`；subagent memory；FR-178-07/09/10/11 全部。`find_project_root` 不改（REQ-008 依賴其現行行為；REQ-178 落地時統一收斂到 `memory_dir_for`）。
6. **與 REQ-178 的相容點**：本 defect 產出的 `memory_dir_for` 即 FR-178-04／FR-178-06 預設導出的實作本體；REQ-178 落地時不改其語意，只在其上疊加設定鍵、注入與 sweep。worktree 共享（2a）從第一天成立，REQ-178 不需再遷移既有 memory 檔。
7. **驗收（併入 platform 批次 QA，不另開測試階段）**：
   - 單元測試：git repo 內根與子目錄 cwd → 同一目錄；linked worktree 與主 repo → 同一目錄；非 git 目錄 → 以 cwd 導出；`.git` 檔損毀 → 以含該檔目錄為 root；`OMD_MEMORY_DIR` 覆寫優先；home 不可解析 → None（自動擷取停用）；
   - `rg -n "DEFAULT_MEMORY_DIR"` 全倉 0 hit；
   - 回歸：兩個不同 git repo 各跑一輪自動擷取，產物分屬兩目錄（AC-178-02 前置，可作為 D-016 的整合斷言）。
8. **排程**：仍為 Medium、佇列位置不變（SA-180（待 REQ-067）→ D-016 → SA-177 → REQ-179）；等 SA-174／SA-175 批次落地、swe 名額釋放後派工；修復後走 platform 批次，驗收併入批次 QA。

## 需要 PM 回覆

無需裁決（backlog 已授權 Lead 定邊界）。若本檔超出您對「最小修復」的預期（例如不同意 2a 的 worktree 共享、或希望 D-016 先不含 worktree 處理），請於 2026-12-06 前回覆；逾時視為邊界定案，派工與批次驗收依本檔執行。
