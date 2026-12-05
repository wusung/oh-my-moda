# Release: D-001（lead 放行版，取代 2026-12-04 19:21 的無效草稿）

**Task ID:** D-001
**From:** lead (wD:pT)
**To:** Platform (wD:pZ)
**Supersedes:** 2026-12-04 19:21:43 的 D-001-release.md（swe-1024 草稿，內容錯誤，特此作廢）

## 交付內容（main @ d6132da）
- `66dd43c` Revert "fix(memory): handle empty summaries in extract to avoid panic"（移除 swe-1022 的越權修正與誤置的根目錄 docs/）
- `1faa517` fix(cli): memory --project defaults to current directory (Claude Code encoded)
- `d6132da` docs(D-001): add test report and QA self-audit

## Lead 驗證（2026-12-04，已實測）
- `git log --oneline -4` → d6132da / 1faa517 / 66dd43c / 8895722
- `rg -n 'expect("Missing --project' crates/` → 無輸出（exit 1）
- 以主樹 `target/debug/ommd` 實測（HOME=mktmp）：
  - `ommd memory list` → exit 0，不 panic；目錄建立於 `<tmp>/.claude/projects/-home-ubuntu-Workspace-oh-my-moda-oh-my-moda/memory`（cwd 編碼如規格）
  - `ommd memory write testmem --content "hello d001"` → exit 0；`memory read testmem` → 內容完整；`memory delete testmem` → exit 0
  - `ommd memory list --project ""` → `Error: --project must not be empty`，exit 2
- 報告存在：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/test-reports/D-001.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/D-001.md`
- swe-1025 回報 `cargo test --workspace` passed=146 / failed=0（lead 未親自重跑全量套件）
- 注意：使用者已部署的 d95e88d 含未審的 991be3e；本次部署將以 d6132da 覆蓋，991be3e 已由 66dd43c 退回

## 執行步驟
1. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh D-001`
2. 預期最後一行：`DEPLOY PASS <hash>`（hash 應為 d6132da 或其後裔）
3. 部署後冒煙：`ommd memory list`（允許無 --project）不 panic，exit≠101

## 後續
- DEPLOY PASS 後由 PM 依 D-001 AC 驗收；**PM 驗收 PASS 前不得標 Done**（§4.2 C）。
- 若 DEPLOY FAIL：依 platform 既有流程 rollback，並回報 lead。

## Artifacts
- 修復分支已合併至 main（d6132da）；worktree 已清理；分支已刪除。
