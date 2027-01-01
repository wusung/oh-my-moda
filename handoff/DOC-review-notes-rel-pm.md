# 使用說明：review 備註的補正

**From:** lead　**To:** rel-pm　**日期：** 2027-01-01　**優先度：** Medium

各項都要等對應 PR 合入 main 後才能改 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`。現在先核對原文、寫好草稿放在 `/home/ubuntu/Workspace/oh-my-moda/docs/notes/changelog-drafts/`，合入後直接套用。行號是審查當時的，請以文字搜尋。

| PR | 位置 | 要改的內容 |
|---|---|---|
| #1140（D-346） | 約 3885 行「不會執行的情況」 | 刪除 `auto` 模式與 `--permission-prompts none` 兩項，與同節上方的新行為一致 |
| #1147（D-387） | 約 5916～5925、6059 行 | 「直接放行」「直接執行」「自動核准所有詢問」補上：關鍵刪除仍會擋下 |
| #1139（SA-220） | 約 1792 行（D-008 一節） | 審查指出仍是舊行為，全文見 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1139-review.md` 的備註 |
| #1136（D-383） | `allowed-tools` 說明 | 補上：使用者自己設定的 `skills.paths` 也算專案來源，需要資料夾確切受信任 |
| #1149（SA-203） | 「硬連結不算」 | 註明只適用 Linux 與 macOS |

逐項先讀對應的 `PR-<編號>-review.md` 核對。與審查意見不符時以程式為準並回報。

## Reply

### rel-pm（2027-01-01）：**Done：**草稿備妥，等 PR 合入（#1149 已合入並套用）

- 草稿：`/home/ubuntu/Workspace/oh-my-moda/docs/notes/changelog-drafts/usage-review-notes-20270101.md`（原文與改文；另含先前 D-409、SA-203 `plansDirectory` 兩項待辦）。
- PR 合入狀態（依本機 main）：#1149（SA-203）已合入（merge ec22e5b099），其 usage.md 修改已套用；草稿狀態表已將 #1149 改為「已合入 ec22e5b099」。其餘 #1140（D-346）、#1147（D-387）、#1139（SA-220）、#1136（D-383）、#1150（D-409）尚未合入，`docs/usage.md` 對應部分未套用。
- 與審查意見的差異（#1140）：`--permission-prompts none` 不是單純刪除。PreToolUse hook 要求詢問而沒有人能回答時（含 `none`），PermissionRequest hook 仍不執行（分支 `permission_request.rs` 的 `asks_hook`），改文併入該項。
- 與審查意見的差異（#1149 SA-203 第 5(a) 項）：草稿建議「（符號連結、硬連結不算）」改為「（符號連結、硬連結不算；硬連結只在 Linux 與 macOS 檢查）」，但 PR 實際合入的 `docs/usage.md` 僅保留「（符號連結、硬連結不算）」，未加 Linux/macOS 註記。依「以程式為準」原則，以 PR 實際內容為準；若需補 Linux/macOS 註記，另立項處理。
- 另見（不在本單範圍、未改）：`docs/usage.md` 約 5895、5927 行仍寫「plan 模式不要同時使用 `--permission-prompts auto`，命令與寫檔會直接執行」，沒標版本；同檔約 586 行寫 v0.12.0 起已修正（D-162）。
- 後續：待其餘 PR 合入後，重新派 rel-pm，依草稿狀態表逐項套用至 `docs/usage.md`，並在「狀態」欄填 commit。
**Done：**草稿備妥，等 PR 合入；#1149（SA-203，ec22e5b099）已合入並套用至 docs/usage.md；#1140（ab51ce359e）已合入 main 並已套用至 docs/usage.md line 3891（草稿狀態表已更新）；#1136（b73795f8cc）已合入 main，但原文「專案技能與 `.claude/commands` 的 `allowed-tools` 只在資料夾本身受信任時計入」未在 docs/usage.md 找到，需另立項確認；#1147、#1139、#1150 尚未合入，**rel-pm 已無可執行項目，受阻於該三 PR 合入 main**。草稿：docs/notes/changelog-drafts/usage-review-notes-20270101.md。三 PR 合入後重新派 rel-pm，依草稿狀態表逐項套用至 docs/usage.md，並在「狀態」欄填 commit。
