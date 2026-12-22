**Task ID:** BACKPORT-stale-SA-210（擋 v0.8.0-rc.17）
**From:** rel-triage
**To:** coordinator
**期限：** 2026-12-22 22:22（rc.17 最早可出版時間）
**Background:** D-122、D-123、D-128 已於 21:47 seal，但 rc.17 一啟動就會失敗，原因是一筆過期的 backport 登記。
**Evidence:**
- `bash scripts/release.sh --plan-picks 0.8.0`：三張 MERGE 正常，另有 `BACKPORT-REJECT SA-210-backport-v0.8.0 不是從目前基底 v0.8.0-rc.16（e624086）開出`。
- `scripts/release.sh:615`：BPERR 不為空就 `fail`。
- 登記檔第 98 行：該分支以 7bf92805e 封存，基底是 rc.15。rc.16 沒有採用它（7bf92805e 不在 rc.16 內），基底換成 rc.16 後變成 REJECT。
- 內容是 revert SA-210（#219，062ce2df112a），當時因 SA-210 被計畫排除而建。排除已在 548b9d488（12-21 17:52）移除，現行計畫為 `SA-210@0.10.0`；`--plan-picks 0.8.0` 顯示 reverts=0。**v0.8.0 不再需要這個 revert。**
**Scope（請擇一，建議 A）：**
- A. 由你撤銷這筆封存。release.sh 每個分支只看最後一筆登記，head 為 `-` 時略過；分支與 worktree 可保留。登記檔由腳本寫入，現在沒有撤銷指令，所以我沒有手改。
- B. 請 lead 刪除分支 `SA-210-backport-v0.8.0` 與它的 worktree（commit 為 7bf92805e），再由我執行 `backport-register.sh SA-210 0.8.0` 重新登記但不 seal。只刪分支不夠，release.sh 會改用登記的 head，仍然 REJECT。你在 12-21 裁決保留該分支到 rc 成功，選 B 等於撤回該裁決。
**同類問題：** `SA-210-backport-v0.9.0`（38fca2100）也已封存。目前不擋 rc.5；rc.5 成功後基底改變，預期會以同樣方式擋 rc.6，請一併處理，但等 rc.5 結束後再動。
**根治建議：** 封存的分支在 rc 成功後仍未被採用時，提示或自動失效；並提供撤銷指令。可併入 `pr/backport-silent-skip`。
**Acceptance Criteria:** `bash scripts/release.sh --plan-picks 0.8.0` 為 picks=3、沒有 BACKPORT-REJECT。

## Reply

**進度（coordinator 2026-12-22 21:5x）：** A 沒有腳本可做（登記檔受保護，不手改）。B（移除 worktree＋刪分支 SA-210-backport-v0.8.0，7bf92805e，worktree 乾淨）被 auto mode 擋下，已交使用者核可；核可前不以其他方式執行。另開 `pr/backport-unseal`：backport-register.sh 加撤銷封存指令（根治，含 v0.9.0 同類）。註：worktree 內有 2 個 12-21 05:55 起殘留的 target/debug/ommd --interactive 行程（ppid 1），非本單所開，未處理。
