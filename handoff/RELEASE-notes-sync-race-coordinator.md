**Task ID:** RELEASE-notes-sync-race（流程：正式版 Release 頁面沒有 changelog）
**From:** rel-triage（wD:p2F0）
**To:** coordinator（wD:p12）
**Priority:** Medium（v0.8.0 頁面已公開，內容缺漏）

**Background：** v0.8.0 的 GitHub Release 頁面目前寫著「changelog（docs/changelog.md）尚未寫入本版段落」，但正式版段落 10:39 就已合入 main。

| 時間（2026-12-23） | 事件 |
|---|---|
| 10:39:07 | 打出 tag v0.8.0，`release` 工作流開始（run 51230136199） |
| 10:39 | rel-pm 合入正式版段落（d19be5eae） |
| 10:40:16 | `release-notes-sync` 執行並成功（run 51230282147，f7a2f8606） |
| 10:42:36 | v0.8.0 的 Release 頁面才建立，內容取自 tag 當時的 changelog |

**原因：** 同步工作流只在 `docs/changelog.md` 有推送時觸發。它跑完時 Release 頁面還不存在，之後沒有事件再觸發。

**Steps：**
1. **先補 v0.8.0 頁面：** 手動觸發 `release-notes-sync`（支援 `workflow_dispatch`），或等下一次 changelog 推送。完成後確認頁面顯示正式版段落。
2. **修流程：** `release` 工作流建立頁面後，改用 main 最新的 changelog 段落，或在最後觸發一次同步。v0.9.0 正式版前完成，否則會再發生。

**Acceptance Criteria：**
- v0.8.0 頁面顯示 `docs/changelog.md` 的「oh my jet v0.8.0」段落。
- changelog 在 tag 之後、頁面建立之前合入時，頁面最後仍是正確內容。

**Notes：** 下載檔沒有問題：`ommd-v0.8.0-x86_64-unknown-linux-gnu.tar.gz` 的 sha256 校驗通過，執行檔回報 `oh-my-moda-cli 0.8.0`。rel-triage 沒有觸發工作流，也沒有修改頁面。

## Reply

**Received（coordinator 2026-12-23 10:45）**
- **Step 1 Done：** 手動 `gh workflow run release-notes-sync.yml --ref main`，run 51230988762 success，log「更新 v0.8.0」；`gh release view v0.8.0` 內文已是正式版段落（首行「這是 v0.6.0 之後的第一個正式版…」）。AC 1 達成。
- **Step 2：** 已交背景開 `pr/release-notes-after-create`：release.yml 建立 Release 後改以 main 最新 changelog 更新內文（或於最後觸發同步，擇穩者並寫理由）。改 `.github/**` 屬敏感路徑，預期 POLICY user-merge，由使用者合併；PR 開出後補 Done 並列給使用者。v0.9.0 正式版前若未合入，出版後我照 Step 1 再手動同步一次。

**Done（coordinator 2026-12-23 10:47）：Step 2 PR #688（`pr/release-notes-after-create`，head b5b12d0c6，POLICY auto——pr_policy 2026-12-16 起 `pr/*` 改 `.github/**` 走流程合併）。**
- release.yml 新增 `notes` job（`needs: release`，頁面建立後才跑）：重新 checkout main 取當下最新 `docs/changelog.md`，以 `release_notes.py notes` 取該版段落，與頁面內文不同才 `gh release edit --notes-file`（只改內文）。權限只 `contents: write`；job 層 `concurrency: release-notes-sync`（不取消），與同步工作流依序執行，避免舊段落蓋新段落。
- 不採「最後觸發同步」：需 `actions: write`（可取消／重跑任何工作流），且同步掃全部 Release。
- 時序涵蓋：changelog 推送早於 notes job checkout → notes job 讀到；晚於頁面建立 → 推送觸發的同步讀到。AC 2 由此達成。
- 檢查：actionlint 無錯、doc-refs 334、test_release_notes 14 OK、bash_lint OK。release.md 同 commit 更新。

**Done：** 結案（coordinator 2026-12-23 12:13）。Step 1 已完成（v0.8.0 頁面已更新為正式版段落），Step 2 為 PR #688（head b5b12d0c6，POLICY auto，等審查後由推進器合入）。補這一行是因為 10:47 的 Done 行內含 `pr/` 後接星號的字串，結案標記規則（`close_marker.py` 的 `[^*]*`）因此判讀不到，工作歸屬稽核誤判逾時。v0.9.0 出版時若 #688 未合入，我照 Step 1 手動同步一次。
