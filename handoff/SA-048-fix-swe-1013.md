**Task ID:** SA-048-fix（前綴驗證 ':' 缺陷修正）
**From:** lead (wD:pT)
**To:** swe-1013
**Assignee:** swe-1013
**Background:** SA-048 已部署（74ba778，DEPLOY PASS 2026-12-04 18:15）。部署後發現前綴驗證與錯誤訊息不一致：`oh-my-omda/crates/oh-my-omda-cli/src/main.rs` 約 571 行 `prefix.chars().all(...)` 允許 `c == ':'`，但緊鄰的錯誤訊息為 `--remote-control-session-name-prefix only allows [A-Za-z0-9._-]`。決策：修程式而非改文案（規格即 `[A-Za-z0-9._-]`）。

**Scope（僅此範圍）：** 移除 `':'` 允許項；補一個拒絕含 `:` 前綴的測試；其餘不動。

**強制流程：**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA048-fix-swe-1013 /home/ubuntu/Workspace/oh-my-moda-wt/SA048-fix-swe-1013 main`；回報路徑與分支。
2. Read `oh-my-omda/crates/oh-my-omda-cli/src/main.rs` 約 555–600 行。
3. Edit：移除 `|| c == ':'`；確認錯誤訊息不變。
4. 若 `tests/remote_control.rs` 已有前綴驗證測試，新增一案：前綴含 `:` 時指令以 exit code 1 失敗；否則在該檔補上。
5. Bash：`cargo test --workspace`（worktree 內），全綠才可繼續；貼真實輸出。
6. Write `docs/test-reports/SA-048-fix.md`（真實輸出；此為小修，QE 報告可精簡但不得虛構）。
7. `git rebase main` → 重跑測試 → `git -C /home/ubuntu/Workspace/oh-my-moda merge --ff-only SA048-fix-swe-1013`。
8. 清理：`git worktree remove`、`git branch -d SA048-fix-swe-1013`；`git worktree list` 確認無殘留。
9. Write `handoff/SA-048-fix-release.md`（說明修正內容、對部署的影響：下一次部署即含此修正，可隨下次 release 一起發）；Bash：`herdr agent prompt wD:pZ "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-048-fix-release.md"`。
10. 回報：merge 後 main hash、測試輸出摘要、worktree list、platform prompt 回傳值。

**絕對禁止：** 假工具標記；擴大範圍（不得動 `--remote-control` 其他行為、不得動 FR-047-03）；修改主 working tree；虛構測試結果。

**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-048-fix-swe-1013.md
