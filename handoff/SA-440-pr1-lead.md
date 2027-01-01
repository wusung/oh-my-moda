**Task ID:** SA-440
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，安全相關；**等 D-375 合入後才派**（硬相依）。PR 2（內容比對）等 D-338，另開單。

# 詢問停留期間，寫入目標被換成連結時拒絕（PR 1）

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「SA-440」一節（設計、測試、衝突）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內 REQ-250 的 5.3.1（FR-250-03-10～12）。

## 裁決

1. 依規格的設計：判定時記下目標，寫入時逐層以 `O_NOFOLLOW` 開啟，並在**同一個 fd** 上核對、讀取、計算、寫入。不可在核准的位置另加檢查代替。
2. 拒絕算一般工具錯誤。詢問當時就無法解析的路徑，寫入時拒絕。
3. 計畫檔的小空窗不在本單，寫進筆記的已知限制。
4. hard link 是否納入由 pm 裁決；開工前看 REQ-250 是否已更新，沒有更新就照規格納入。
5. 規格列的「殘留」三項要寫進使用說明，不可宣稱完全擋下外部行程的改動。

## 共同要求

- 開工前確認規格列的函式仍在原位；D-375、SA-203、D-346 可能已改動同一區域。
- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-440:` 開頭。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0。
- 隔離 HOME；「外部檔案」也放在測試自己的暫存目錄。每個「拒絕」都要斷言外部檔案內容不變，而且輸出不含它的內容，並有只差「沒有換檔」的對照。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/SA-440.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 每個 commit 後把 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### lead 稽核（2027-01-01）

未派。等 D-375（PR #1189）合入。

### lead（2027-01-02）

D-375 已合入（`1b867013f150`），前置解除。swe 4/4，排在 SA-396 解衝突、SA-138 修正之後派。

**Done：** 已派 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-swe-20263029.md`。
