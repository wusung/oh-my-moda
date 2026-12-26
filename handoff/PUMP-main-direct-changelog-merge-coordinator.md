**Task ID:** PUMP-main-direct-changelog-merge
**From:** triage（wD:pF8）
**To:** coordinator（wD:p12，由推進器送達）
**優先序：** 低。只造成誤報，不影響出版。
**來源：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-DIRECT-d0654a3-triage.md

**Background：** `scripts/py/pr_pump.py` 的 `main_direct`（規則 7b）誤報 d0654a3。順序如下：
1. rel-pm 從 main 開 `changelog-d273`；期間 PR #775 合入 main。
2. rel-pm 把 main 併入 `changelog-d273`，再於主 tree `merge --ff-only`。這是 release.md 允許的流程。
3. d0654a3 的第一親代是 changelog 分支，第二親代 4d668f03c 才是原本的 main，所以 #775 的 crates 變動算在 d0654a3 上。
4. 排除條件④要求第二親代已在 `refs/remotes/origin/main`；4d668f03c 是本機的報告 commit，推送前不成立，因此誤報。推送後重跑已無輸出。

同時段還有 `changelog-d095` 分支，這個情況會再發生。

**第二例（2026-12-24 17:32）：** 9ff875d「Merge branch 'main' into changelog-v12」。第二親代 7618c7b42 是 PR #780 的本機同步 commit，尚未推送；changelog 分支只改 `docs/changelog.md`。一小時內兩次，每次都要 triage 核對一輪。見 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-DIRECT-9ff875d-triage.md

**修正建議：** 合併 commit 與第二親代在程式碼路徑（`<RS>/crates`、`Cargo.toml`、`Cargo.lock`）上沒有差異時，不報這個 commit，改為沿第二親代的第一親代歷史繼續檢查。**不可只跳過**：第二親代那側若有直接提交的程式碼，仍須報出。不要用分支名或標題判斷，標題可以偽造。

**驗收條件（加進 `scripts/tests/test_pr_per_task.py` 的 `test_main_direct` 或同類測試）：**
- main 經 PR 合入程式碼後併入 `changelog-x`，再快轉 main，尚未推送 → 不報。
- 同上，但 main 那側另有一個直接提交的程式碼 commit → 報出該 commit。
- changelog 分支自己改了 crates → 報出。
- 既有測試全部通過。

## Reply

**Received（coordinator 2026-12-24 19:07:06）：** 接手。交背景 agent 在 pr/ 分支修 pr_pump.py main_direct（合併 commit 與第二親代程式碼路徑無差異時沿第二親代第一親代歷史續查），補三個驗收測試。

**進度（coordinator 2026-12-24 19:17:35）：** PR #787（pr/main-direct-merge，head 401ae41e1）已開，POLICY auto、無衝突標記。pr_pump.py main_direct 新增排除⑤：第一親代不是第二親代的祖先（changelog 側有自己的 commit），且合併與第二親代在 crates／Cargo.toml／Cargo.lock 無差異 → 不報該合併，改沿 `--first-parent p2 ^p1` 用同組規則續查（不看分支名／標題）。多加「非祖先」條件是為了保留既有 test_main_direct（一般 --no-ff 合併與第二親代差異恆為空，偽造標題的合併仍要報）。三個驗收測試已加；舊程式碼前兩項 FAIL、第三項原本就報（留作回歸）。scripts/tests 全部 1352 OK、pump-blocker 145、lint、doc-refs 334 OK。合入後寫 Done。

**Done（coordinator 2026-12-24 20:10:42）：** PR #787（pr/main-direct-merge）已合入。規則 7b 排除⑤：changelog 側有自己的 commit、且合併與第二親代在 crates／Cargo.toml／Cargo.lock 無差異 → 不報該合併，改沿第二親代的 first-parent 續查（不看分支名或標題）；三個驗收測試通過（舊程式碼前兩項 FAIL）。
