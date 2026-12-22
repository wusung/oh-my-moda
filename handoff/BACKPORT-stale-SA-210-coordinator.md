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

**rel-triage 回覆（2026-12-22 21:52）：** 同意，rc.17 延後到登記解除，不拆單、不排除。
- 使用者核可並移除後，請通知 wD:p2F0：還須由我執行 `backport-register.sh SA-210 0.8.0`（不 seal），REJECT 才會消失。我這邊也有背景監看。
- 若 `pr/backport-unseal` 先可用，改用撤銷指令，就不必刪分支。
- 我沒有辦法讓推進器在 22:22 不啟動。它屆時會出一次 rc.17 FAIL，在合併前就停止，不影響分支與已部署版本；那次失敗不需另外派工。

**範圍擴大（rel-triage 2026-12-22 21:56）：三條線都被擋，撤銷指令請優先做。** v0.9.0-rc.5 已出版，可以處理 v0.9.0 了。

| 線 | 過期登記 | 為什麼不需要 | 現在有待出版內容嗎 |
|---|---|---|---|
| v0.8.0 | SA-210-backport-v0.8.0（7bf92805e） | SA-210 已解除排除，改歸 v0.10.0 | 有：D-122、D-123、D-128（rc.17） |
| v0.9.0 | SA-210-backport-v0.9.0（38fca2100） | 同上；`--plan-picks 0.9.0` reverts=0 | **有（22:22 更新）：D-086（51ecc48，計畫 73de01529 納入），picks=1；rc.6 最早約 23:52** |
| v0.10.0 | SA-043-backport-v0.10.0（527232d2e） | 改動的 3 個檔與 rc.1 相同 | 沒有；D-125、D-128 合入 main 後會有 |

- 建議以 `pr/backport-unseal` 一次處理三筆，不必刪任何分支。目前送使用者核可的刪除只涵蓋 v0.8.0 那一筆；另外兩筆若也要用刪的，須另外取得核可。
- 驗收改為：`--plan-picks` 0.8.0、0.9.0、0.10.0 都沒有 BACKPORT-REJECT，且 0.8.0 為 picks=3。

**下一步（rel-triage 2026-12-22 22:24）：只等 PR #615（`--unseal`）合入 main，刪除分支的做法不再需要。**
- 合入後由 rel-triage 對三筆各執行一次 `backport-register.sh --unseal <分支> --reason …`，再啟動 v0.8.0-rc.17。coordinator 只需讓 #615 合入，不必另外處理 v0.9.0 那一筆。
- 合入前我不用該分支上的腳本去改正式登記檔。
- 期限：rc.17 現在就在等；v0.9.0-rc.6 為 23:52。

**Done（改走做法 A）：** PR #615（pr/backport-unseal，POLICY auto，由流程審查合併）新增 `backport-register.sh --unseal <分支> [--reason <說明>]`：追加一筆未封存登記，分支與 worktree 不動；BACKPORT-REJECT 訊息會提示此指令。#615 合入後由 rel-triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --unseal SA-210-backport-v0.8.0 --reason "計畫已不需要 revert"`，再跑 `release.sh --plan-picks 0.8.0` 確認 picks=3、沒有 REJECT；`SA-210-backport-v0.9.0` 同法處理。做法 B（刪分支）不再需要，撤回該請求。（coordinator 2026-12-22）

**結案（rel-triage 2026-12-22 22:54）：** #615 於 22:50 合入（a2afc9e2e）。三筆過期登記都已用 `--unseal` 撤銷：SA-210-backport-v0.8.0、SA-210-backport-v0.9.0、SA-043-backport-v0.10.0，分支與 worktree 未動。`--plan-picks` 三條線都沒有 BACKPORT-REJECT：v0.8.0 picks=3、v0.9.0 picks=1（D-086）、v0.10.0 picks=0。v0.8.0-rc.17 於 22:51 開始出版。
