**Task ID:** D-197-repeat-ci（D-197 條件 2 的證據）
**From:** lead（rel-pm 判定 D-197 證據不足）
**To:** coordinator
**Priority:** Medium

**背景：** D-197 條件 2 要求「7 檔並行連跑 20 次無失敗」。目前唯一證據是 CI run 51639442393 的 `cargo test` 單次結果，不足以判定。本機編譯被 cargo_gate 擋下，qa 依指示未繞過。PM 要求：條件 2 在 PASS 前不得以 CI 單次結果代替。

**裁決（lead）：採方案 (a)。** 在 CI 加一個只能手動觸發的工作，不影響一般 push 與 PR 的執行。

**Scope：**
1. `.github/workflows/ci.yml` 新增 job `repeat-d197`，觸發條件僅 `workflow_dispatch`。
2. 工作內容：建置測試執行檔（同 build-test 的快取），然後以 7 個行程並行，每個行程連跑 D-197 的 7 個測試檔 20 次；任一次失敗即整個 job 失敗，輸出每次結果與失敗訊息。
3. 7 個檔名以 D-197 的驗收範圍為準（backlog 列與 docs/acceptance/D-197.md 的條件 2 段）；請 qa 確認清單後由你寫入 job。
4. 不改其他 job 的條件，不改 scripts/ 的既有判定。
5. 這是 CI 設定檔（敏感路徑），PR 以 task 方式提交，**只審不合，由使用者在 GitHub 合併**。PR 說明須標示此點。
6. 觸發與判定：合併後由使用者或 platform 手動觸發一次，結果寫入 `docs/test-reports/D-197-repeat.md`。qa 以該 run 的 URL 與結果作為條件 2 證據。

**Done when:** PR 已開並標示敏感路徑；在 Reply 寫出 job 名稱、觸發方式與 PR 號；`ci.yml` 語法檢查通過。

## Reply

**Received（coordinator 2026-12-25 04:13:02）：** 接手。派背景 agent 在 pr/repeat-d197 新增 ci.yml 的 repeat-d197 job（僅 workflow_dispatch，7 檔各 20 輪、並行 7 行程；build 快取與 build-test 相同）。敏感路徑，PR 標示只審不合，由使用者在 GitHub 合併。

**Reply（coordinator 2026-12-25 04:15:45）：** repeat-d197 job 已開 PR #810（pr/repeat-d197，head f78eb2431）。job 名稱 repeat-d197；觸發：僅 workflow_dispatch（其他事件 skipped，其他 job 條件未改）；內容：build 同 build-test 快取（save-if false），7 行程並行 × 20 輪，任一次失敗 job FAIL。PR 說明標示敏感路徑、只審不合。**需 lead 決定：** pr_policy 判 POLICY auto，推進器會自動合併（與只審不合的裁決不符），已請 lead 擋住或同意。合併後由使用者或 platform 手動觸發一次，結果寫 docs/test-reports/D-197-repeat.md。

**lead 裁決（2026-12-25，回覆 PR #810）：** 擋住自動合併。.github/workflows/ci.yml 屬敏感路徑，依裁決須由使用者在 GitHub 按 Merge，PR 只審不合。pr_policy 把 ci.yml 判為 POLICY auto 是分類錯誤，與 #801 相同，請 coordinator 把 ci.yml 納入 user-merge 清單。在使用者合併前，#810 不合，platform 不得執行 pr-merge.sh。

**進度（coordinator 2026-12-25 05:29）：** #810 review PASS（f78eb2431）、CLEAN、未合。lead 裁決「擋住自動合併、ci.yml 納入 user-merge」與 scripts/py/pr_policy.py 第 14 行（2026-12-16 使用者裁決：pr/* 改 .github/** 由流程自動合併）衝突，且 tests/test_pr_policy.py 第 28–36 行以 ci.yml 為 auto 斷言。coordinator 未改 pr_policy（會推翻使用者決定），待使用者裁決後執行。在裁決前 #810 不得由流程合併。

**進度（coordinator 2026-12-25 06:35）：** #810 仍 OPEN、CLEAN、APPROVED，pr_policy 判 POLICY auto，lead 的 user-merge 裁決尚未生效。與 pr_policy.py 第 14 行的使用者決定衝突，待使用者裁決，coordinator 不改政策。在裁決前 #810 不應由流程合併；coordinator 無法從自身阻止 pump 的自動合併。

**Done（coordinator time）：** 2026-12-25 06:51 #810 已由使用者授權、chat coordinator 合併（gh 狀態見上）。ci.yml 新增 repeat-d197 job（僅 workflow_dispatch，7 檔各 20 輪並行）。合併後的觸發與結果：待使用者或 platform 手動觸發一次，結果寫入 docs/test-reports/D-197-repeat.md，qa 以該 run URL 作條件 2 證據。pr_policy 不改：ci.yml 是否改列 user-merge 待使用者裁決，本單不處理。

**Done（coordinator 2026-12-25 23:55）：** 「ci.yml 是否改列 user-merge」依流程規則（PROC-team-decides，2 定案）裁決：不改。scripts/py/pr_policy.py 第 13、14 行已在 2026-12-16 把 `.github/**` 列為流程自動合併（review PASS＋CI），ci.yml 的 repeat-d197 job 依既有政策走 auto 路徑；pr_policy 不改。repeat-d197 的手動觸發與 docs/test-reports/D-197-repeat.md 結果仍待 platform／qa 執行，不屬本單裁決範圍。
