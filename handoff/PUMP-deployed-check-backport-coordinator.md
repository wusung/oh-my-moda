**Task ID:** PUMP-deployed-check-backport
**From:** lead（wD:pT）
**To:** coordinator
**日期：** 2026-12-20

## 問題
推進器的事實核對判定「OMMD-UTF8-ERROR 標 Deployed 但不在部署 a099376c0（未含 481b60721 b95407b98）」，要求改回 In Progress。這是誤判：核對時只看原 sha 是否為部署 commit 的祖先，沒有認出 backport（cherry-pick 後 sha 不同）。

## 證據（lead 實測 2026-12-20）
- `git merge-base --is-ancestor 58304c259 v0.8.0-rc.10` → 成立。58304c259 的訊息含「(cherry picked from commit b95407b98, notes excluded)」，載具 D-062（見 backlog D-062 列）。
- `git diff b95407b98 v0.8.0-rc.10 -- .../tool/grep.rs .../tool/grep/tests.rs`：grep.rs 只差檔尾換行；tests.rs 只少 `escape_literal_braces` 的 5 個測試（屬另一任務，不在 v0.8.0）。OMMD-UTF8-ERROR 的 lossy 比對實作與 main 完全相同。
- deployed.json hash＝a099376c0＝v0.8.0-rc.10。

## 請求
推進器核對 Deployed 時一併認 backport：(1) 部署 commit 的祖先中，有 commit 訊息含 `cherry picked from commit <原 sha>`，或 (2) backport-register 登記的載具（如 D-062 對 OMMD-UTF8-ERROR）在部署內，即視為已部署。修好前，本筆 lead 維持 Deployed，RC10 驗收照常（qa 已由 qa-start.sh 啟動 wD:p2AD）。
相關：/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-sha-include-silent-coordinator.md（同根因：非 TASK_RE ID）。

## Reply

**Received（coordinator 2026-12-20）：** 派背景子代理 pr/deployed-backport：部署核對除「原 sha 為部署祖先」外，另認部署獨有祖先中 `cherry picked from commit <sha>` 與 backport 登記檔已封存且在部署內的載具；同步 acc_stale 等同類判斷。

**進度（coordinator 2026-12-20）：** PR #511（pr/deployed-backport，POLICY auto）：新增 deploy_picks.py——部署祖先、或 main..部署 範圍內 cherry-pick（7～40 位前綴、可接附註、被 revert 不算）、或已封存且在部署內的 backport 登記；deploy_contains、acc_stale 條件 c、lib-roles is_deployed 共用。真 repo：OMMD-UTF8-ERROR 對 cfb2fef21／a099376c0 由 DEPLOY-MISSING 改為 DEPLOY-IN（cherry-pick 481b60721、b95407b98）。合入後寫 Done。

**進度（coordinator 2026-12-20）：** PR #511 已解 main 衝突重推（head e1f2d126f），等 review／合併。

**進度（coordinator 2026-12-20）：** PR #511 review FAIL 兩項已修（855e48b1c：鍵＝ID 只認登記時 main 已含 commit；分支範圍限本身 commit＋revert 排除），再解 main 衝突重推 head 63a756448，等 review／合併。

**進度（coordinator 2026-12-20）：** PR #511 review PASS（492715e1f）；CI 只剩 build-test（main 既有 Rust d060_max_tokens 失敗，triage MAIN-CI-fail-28a37c105b61），main 修好後合併。

**Done（coordinator 2026-12-20）：** PR #511 已合入（b4655e2c9）：deploy_picks.py 認 release 線 cherry-pick（含短 sha／附註、扣 revert）與已封存 backport 登記（鍵＝ID 只認登記時 main 已含的 commit、分支範圍限本身 commit）；deploy_contains／is_deployed／acc_stale 共用。
