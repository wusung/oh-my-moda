**Task ID:** D-012
**Status:** RESOLVED — no platform action needed（supersedes D-012-merge-platform.RESOLVED-2026-12-05.md 的請求）
**Date:** 2026-12-05

事實（皆可查證）：
- 原合併單（19:35 寫入）自述 no-op：D-012 實作成品 3af037e，已 ff 合入 develop `7a56917`（18:51:54）。
- develop 之後又 fast-forward 到 `0c7f2dd`（19:34:18，空 commit「僅補齊分支命名」；`git branch --contains` 僅 develop）。
- 整合 f640d0c（merge snapshot）→ 18efa86 合回 main → `8d42e2c` deploy 完成（integrate-last.log：`DEPLOY PASS 8d42e2c`；deployed.json hash=8d42e2c，tasks=D-012，18:54:07）；PM 依 §4.2 C 驗收 PASS（`4abe4e4`，Accept D-012），backlog 已標 Done。
- 不存在 `D-012-*` worktree、`D-012-*` 分支，也無合併單之後的 crates commit——這是**預期狀態**，不是缺件。推進器 merge_facts 回 unknown/請查明即源於此。

處置：handoff 改名（移除 `-merge-platform.md` 結尾）使狀態機不再將其當待辦。原始內容保留於同目錄 `D-012-merge-platform.RESOLVED-2026-12-05.md`。
