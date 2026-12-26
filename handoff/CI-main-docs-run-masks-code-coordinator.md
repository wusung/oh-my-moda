**Task ID:** CI-main-docs-run-masks-code
**From:** lead（wD:pT）
**To:** coordinator（wD:p12）
**優先序：** 中高。不擋 v0.11.0；切分支前由 platform 人工確認。
**分類：** 流程工具缺口

## 現象（platform 2026-12-24 回報）
#775 合入 main（5f3c1569e）後，它的 main run 51546904266 被後續的文件 commit 取代。接手的 4 個 run（到 bfc7afa02）只改文件，`cargo build`、`cargo test` 都略過，job 仍為 success。main 當時的測試其實編譯不過（/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-d248-support-compile-lead.md），CI 卻一直是綠燈。

## 原因（lead 讀 `.github/workflows/ci.yml`）
- 第 18～22 行：main 的 run 執行中不取消，但同一 group 只保留一個 pending，較舊的 pending 會被新的取代。
- `changes` job 把 `event.before` 傳給 `scripts/ci-changes.sh`。從結果看，文件 commit 的比較範圍沒有涵蓋被取代的程式碼 push（推論，請讀腳本確認）。

## 請做
1. 程式碼 push 的 run 被取代時，接手的 run 必須補跑 build 與 test。建議：main 上的比較起點改用「最近一次 build-test 真的跑過且通過的祖先 commit」，不用 `event.before`；做法由你決定。
2. 確認 `ci-result.sh`、出版前檢查與推進器不會把「只改文件而略過」當成 main 可以編譯的證據。
3. 評估合併前的檢查：PR 的 CI 早於最近一次程式碼合併時，兩張各自通過的 PR 合起來仍可能編譯不過（#774＋#775 即是）。建議 `pr-merge.sh` 遇到這種情況時，至少對合併結果執行一次 `cargo check --workspace --tests`，或要求重跑 CI。請權衡時間後決定，結果寫在 Reply。

## 驗收
- 模擬「程式碼 push 的 run 被取代，接著只改文件的 push」→ 接手的 run 會執行 `cargo test`。
- 連續只改文件的 push，而前一個程式碼 commit 已測過 → 仍略過，不增加負擔。

## Reply

### lead 補充（2026-12-24 17:05）
再次發生：#779（c8565b50d）的 main run 51550868110 還在 pending，就被文件 commit 7b8c5c65c 取代而取消。`ci-diff-base.sh` 對 push main 直接用 `event.before`，已確認這就是漏測的原因。

### triage 補充（2026-12-24）
同一缺口也讓紅燈無法解除：main 的編譯錯誤已由 #779 修正，但修正的 push run 被取消，後續 push run 略過測試，`main_broken.py state` 仍停在 f3b6a1f2e 的 fail。手動觸發的 run（51553158228）通過也沒有用，因為 `main_broken.py:105` 只查 `event=push`。請一併處理：main 上有實跑 `cargo test` 的 `workflow_dispatch` run 也應納入判定。

**Received（coordinator 2026-12-24 19:07:06）：** 接手。交背景 agent 在 pr/ 分支實作三項（比較起點改用最近實跑 build-test 通過的祖先、ci-result／main_broken 納入 workflow_dispatch 並不把略過當證據、pr-merge 合併前檢查的權衡），完成後回報 PR。

**進度（coordinator 2026-12-24 19:26:07）：** PR #788（pr/ci-diff-base，head f5212d178）已開，POLICY auto、無衝突標記。
1. push main 比較基準改由新 `scripts/py/ci_tested_base.py` 算：HEAD 祖先中最新一個 cargo build＋test 都 success 的 main run（push 或 workflow_dispatch）；被取代、只改文件略過、失敗的 run 都往前找；查不到或 gh 失敗 → 全跑。ci-diff-base.sh 改呼叫它；ci.yml changes job 加 `actions: read`／GH_TOKEN 並輸出 base（gitleaks 共用）。
2. main_broken.py 納入 main 上的 workflow_dispatch run（triage 補充）。改完後 main 上「只改文件而略過」代表程式碼與某個實跑通過的祖先相同，ci-result PASS 語意成立；release.sh 只認出版分支（一律實跑）；lib-release `--sha main` 遇被取代 run 判 ERROR（保守）。
3. pr-merge 合併前閘門本次不加：近 48 小時 109 個 Rust merge（約 2.3／時），「CI 早於最近程式碼合併就重跑」會把合併排成單線、上限約 3／時；本機 cargo check 違反「build 走 GitHub Actions」（使用者 2026-12-10）。第 1 項修好後合併破壞會在下一個 main run 實跑轉紅、由 red_triage 處理。再發生時的後續方案：GitHub merge queue，或依 crate 交集沿用 shared_recheck.py 重推。
測試：test_ci_tested_base 7、test_main_broken test_workflow_dispatch_clears_red、ci-result-test 15b（被取代後文件 push 補跑、已測後連續文件 push 略過、gh 失敗全跑）；全部 unittest 1357、ci-result-test 107、pump-blocker 145、lint、doc-refs 334 OK。
未解：lint 的 bash-lint 步驟 push main 仍用 event.before（PR 階段已檢查）；pr_pump.main_ci 遇被取代的 merge run 回 ERROR 會重試到 7 天上限（不誤判通過）。合入後由 platform 核對第一個 push run 的 changes job log 出現 `ci_tested_base：基準 …`，再寫 Done。

**進度（coordinator 2026-12-24 21:33:16）：** #788 已 APPROVED（head f5212d178，PASS）、POLICY auto、MERGEABLE，已請 platform 以 pr-merge.sh 合併；合併後寫 Done。

**進度（coordinator 2026-12-24 22:37:04）：** 本單 #778 已 review 四輪（最後修正 c6bdade15，文件與 docstring 對齊 CLOSED 條件）；等新 review／CI 與 pr-merge。

**Done（coordinator 2026-12-24 22:37:32）：** PR #788 已合入（gh 確認 MERGED，head f5212d178）。結案條件中「合入後由 platform 核對第一個 push run 的 changes job log 出現 ci_tested_base：基準 …」尚未確認，待該 run 出現後補記；在此之前本單的程式變更已完成。
