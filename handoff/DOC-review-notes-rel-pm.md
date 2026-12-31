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
