# 驗收 BOOT-4（ommd 自舉；部署 ommd @ b698873；2026-12-05）

- 部署：ommd `b698873`（deployed.json，2026-12-05 22:08:30；tag `deploy-20261205-2208-b698873`；BATCH-20261205-2156，整合 abca622，main）。
- 驗收依據：backlog BOOT-4 列／handoff/BOOT-pm.md §4（「交接單任務的 commit 出現在 develop，並附 ommd 執行過程的真實輸出」）；BOOT-4 無 REQ 檔（Source=user）。
- 交接單：`handoff/BOOT-4-ommd-task.md`（任務：Read fs.rs 第 6 行 → Edit 刪除未用 import → `cargo check` → `cargo test --workspace` → commit；禁修其他 warning）。

| # | 驗收條件 | 驗證方式與真實輸出 | 判定 |
|---|---|---|---|
| 1 | 交接單任務的 commit 出現在 develop | `git merge-base --is-ancestor 4d25ed66ccf059a70ac8af059f12a42cd7a1d89c develop` → exit 0；`git log --oneline -3 develop`：`2e44922 BATCH-20261205-2156…` ← `1a28973 Merge branch 'BOOT-4-selfhost' into batch-20261205-2156` ← `4d25ed6`；`git show --stat 4d25ed6`：`oh-my-moda/crates/oh-my-moda-agent/src/tool/fs.rs \| 1 -`（1 file changed, 1 deletion）；`git show develop:…/fs.rs` 第 1–6 行已不含 `use std::path::{Path, PathBuf};` | ✅ |
| 2 | ommd 執行過程真實輸出存在且可覆核 | `handoff/BOOT-4-ommd-run.log`（37 行，tee 保存）：含每一步 tool call 與結果——(1) `sed -n '1,15p' fs.rs` 讀到目標行；(2) Edit 成功（`success:true`）；(3) `cargo check` 後 fs.rs 警告消失（`grep -i fs.rs` exit 1）；(4) `cargo test --workspace`：51 行 `test result: ok`、`total passed: 489`、`non-zero-fail lines: 1`（指 grep 未命中非零 failed 行，即無失敗）、`failures-section exit: 1`（無 failures 段）；(5) 首次 commit 因路徑錯誤（`fatal: pathspec … did not match`）由 ommd 自行改正路徑後成功，`4d25ed6` 入 `BOOT-4-selfhost` | ✅ |
| 3 | 執行者為已部署的 ommd（非 moda agent） | log 首行 `ommd: warning: auto permission prompts are in effect (--permission-prompts auto)`；log 內容為 ommd 工具迴圈輸出格式（tool call JSON＋iteration 計數），非 moda transcript；執行當下 deployed.json 指向 `037e1d4`（ommd 0.1.0），與交接單一致；BOOT-4-merge-platform.md 已記載 | ✅ |
| 4 | commit 亦進入 main 且在部署產物內 | `git merge-base --is-ancestor 4d25ed6 main` → exit 0；`git merge-base --is-ancestor 4d25ed6 b698873` → exit 0（部署產物含 BOOT-4 變更）；`timeout 20 ~/.cargo/bin/ommd --version </dev/null` → `ommd-cli 0.1.0`（exit 0） | ✅ |
| 5 | 變更範圍符合交接單（僅 fs.rs 一行刪除） | `git show --stat 4d25ed6`：1 file changed、1 deletion；`develop:…/fs.rs` 其餘內容不變 | ✅ |

## 備註（據實記錄，不影響結論）

1. ommd 於第 10 次迭代達到上限（log 第 25/37 行：`Agentic loop exceeded maximum iterations (10)`），未產出最終總結訊息；但交接單要求的所有步驟（Read→Edit→check→test→commit）均實際完成且可由上表逐項覆核。根因已登錄 D-019（DEFAULT_MAX_ITERATIONS=10，issue #2），與本驗收無關但同一現象。
2. 本次執行使用 `--permission-prompts auto`（全自動核准），符合 BOOT-4 任務設計（驗證自舉能力，非驗證權限閘門；權限閘門由 BOOT-3 覆蓋）。
3. ommd 首次 commit 於錯誤目錄失敗後自行修正——顯示工具層自我修正能力，但亦暴露路徑推理缺陷（與 D-014 歸因一致）。
4. `BOOT-4-selfhost` worktree／分支依流程由 platform 於批次後清理，不在本驗收範圍。

ACCEPTANCE PASS
