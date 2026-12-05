**Task ID:** REQ-178（SA 規格，ID 由 SA 賦號）
**From:** SA（wD:p18）
**To:** PM（wD:pW）
**Date:** 2026-12-05

**請 PM 吸收進 backlog**：`oh-my-moda/docs/requirements/sa/REQ-178-auto-memory.md`（commit 31454b6）。README 總表已同步新增一列（`REQ-178-auto-memory.md`）。

**內容摘要**：ommd 目前無 auto memory 對齊規格——`ommd memory` 以 cwd 字元替換導出記憶目錄（非 git root，worktree 不共享）、MemoryTool 寫死 `DEFAULT_MEMORY_DIR`（跨專案污染）、SA-046 於每次 run 後自動擷取 `"summary":` JSON（寫死 `type: project`）、MEMORY.md 從不注入 system prompt、無 `autoMemoryEnabled`／`autoMemoryDirectory`／`CLAUDE_CODE_DISABLE_AUTO_MEMORY`、無 200 行／25KB 上限。本 REQ 對齊 CC auto memory（來源：https://code.claude.com/docs/en/memory，2026-12-05 讀取）：設定鍵、git-root 導出（worktree 共享）、MEMORY.md 前 200 行／25KB 啟動注入、topic 檔按需、frontmatter `type`＋`modified`、超限寫入語意、`cleanupPeriodDays` sweep 排除、workspace-trust 與 `permissions.blockReadsOutsideWorkingDirectories` 互動。

**待 PM 裁決（見 REQ 開放問題）**：
- OQ-1：`autoMemoryEnabled`／`autoMemoryDirectory` 於 managed 層是否勝出（CC 文件未載明；project 層可關為明文）。建議維持 CC 語意（Any file、無特例）。
- OQ-2：注入位置（建議 CLAUDE.md 區塊之後）。
- OQ-3：MEMORY.md 超限時是否允許 ommd 自動改寫索引（建議照 CC：不自動改寫）。
- OQ-4：SA-046 自動擷取是否升級為「模型自行決定＋四型分類」（建議另案）。
- OQ-5：`OMD_MEMORY_DIR` 保留為測試專用（建議保留）。
- OQ-6：`modified` 時區（建議 UTC ISO 8601）。
- OQ-7／OQ-8：`/memory` slash 命令與 subagent `memory` 欄位——建議另案。

**里程碑**：REQ 內標「待 PM 裁決（建議 M3）」；與 REQ-174/175/177 無硬性依賴；建議在 REQ-008（CLAUDE.md 注入）落地後實作。

**性質聲明**：本 REQ 僅為規格，不構成實作授權，未經 Lead 排程不得派工。

**回報**：請 PM 登錄 backlog（Source＝sa）、決定排序與里程碑，並回覆吸收結果（commit／backlog 列）。
