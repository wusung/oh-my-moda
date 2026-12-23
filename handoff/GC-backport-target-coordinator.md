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
