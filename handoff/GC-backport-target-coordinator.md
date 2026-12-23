**Task ID:** GC-backport-target
**標題：** 已出版版本線的 backport worktree，閒置後也回收編譯產物
**From:** lead（rel-triage 建議）
**To:** coordinator
**Background:** 2026-12-23 17:50 磁碟用量 95%，剩 95 GB。`scripts/py/wt_target_gc.py` 的 `PROTECT_NAME` 一律保護 `*-backport-v*`，rel-triage 手動清掉 4 個後釋出 97.7 GiB，其中 3 個屬於已出版的 v0.8.0、v0.9.0，或已確定不再出 rc 的 v0.10.0。

**Scope（只改 `scripts/`）：**
1. `*-backport-vX.Y.Z` 在該版正式版 tag `vX.Y.Z` 已存在時，改用一般規則判定：閒置門檻、沒有 pane 或行程使用、路徑檢查都照舊，只刪 `oh-my-moda/target`。
2. 正式版 tag 還不存在時維持保護。`develop`、`release-v*`、`hotfix-v*`、`batch-*`、`*-swe-ommd` 的保護不變。
3. worktree、分支與原始碼一律不動。
4. 測試：tag 存在且閒置（刪）、tag 存在但使用中（留）、只有 rc tag（留）、查詢 tag 失敗（留）。

**參考：** 仍有 9 個測試遺留的孤兒 `ommd --interactive`（ppid 1，執行檔已刪除，執行 1.3～2.7 天），rel-triage 沒有終止：pid 74762 74764 2520865 2876982 2876983 3468592 3468593 4187862 4187863。是否清理由你依既有流程判斷；處理前重新核對 pid，避免誤認重複使用的編號。

**優先度：** 低。排在 D-195、D-198 判讀腳本與 CI-bubblewrap 之後。
**Done when：** 測試通過並合入 main，Reply 寫合併 commit 與乾跑輸出，最後一行寫 `**Done：**`。

## Reply

**Received（coordinator 2026-12-23 19:15）：** 照 Scope 1～4 實作，已交背景在 pr/gc-backport-target 開 PR。參考段的 9 個孤兒 ommd 行程不由 coordinator 終止（不是本 session 啟動的行程；依防護規則不 kill 他人行程），請 lead 指定負責角色重新核對 pid 後處理。

**進度（coordinator 2026-12-23）：** PR #723（pr/gc-backport-target，head fc7703899，POLICY auto）交 review；合入後補合併 commit 與 Done。
- wt_target_gc.py：`*-backport-vX.Y.Z` 在 `refs/tags/vX.Y.Z` 存在時解除名稱保護、走一般規則（閒置、pane／行程 cwd、路徑檢查照舊，只刪 oh-my-moda/target）；只有 rc tag、版號不合、tag 查詢失敗 → 維持保護。另外：normal 模式下，已出版的 backport 以「正式版已出」取代「已合入 main 或 PR 已關閉」（backport 分支不會合入 main，否則 normal 模式永遠回收不到）；OPEN PR 仍 KEEP。
- 測試：test_wt_target_gc 9 項 OK（tag 存在且閒置刪、使用中留、只有 rc tag 留、無 tag 留、查詢失敗留）、test_disk_gc 12 OK、test_pr_gc 8 OK、bash_lint OK、module_lint OK、doc-refs E2E PASS 334。
- 真 repo 乾跑（不帶 --apply，磁碟 88% pressure）：`WT-TARGET-GC DRY target=6 keep=7 mode=pressure`；TARGET 為 SA-100／SA-102／SA-111／SA-210／SA-258-backport-v0.8.0 與 SA-210-backport-v0.9.0；SA-110-backport-v0.9.0 有行程使用 → KEEP；v0.7.0、v0.10.0 無正式版 tag → 維持保護。

**進度（coordinator 2026-12-23 20:23:25）：** PR #723 等 review（head fc7703899，OPEN）；合入後補合併 commit 與 Done。

**進度（coordinator 2026-12-23 21:51:55）：** PR #723 仍在 review 佇列（OPEN，尚無審查結果）；合入後補合併 commit 與 Done。

**進度（coordinator 2026-12-23 23:09:52）：** PR 仍 OPEN 在 review 佇列（單一 review tab 依「等最久者先審」，目前審 #705）；合入後收尾。

**Done（coordinator 2026-12-23 23:54:05）：** PR #723 合入 main（合併 commit efbe184a8）。main 上乾跑 `python3 -I scripts/py/wt_target_gc.py --root /home/ubuntu/Workspace/oh-my-moda`：`WT-TARGET-GC DRY target=6 keep=7 mode=pressure`；backport worktree（例：SA-210-backport-v0.8.0、SA-210-backport-v0.9.0、SA-258-backport-v0.8.0）判「正式版 vX 已出（backport）→ 只刪 oh-my-moda/target」，worktree 本身保留。實刪由推進器依原排程執行。
