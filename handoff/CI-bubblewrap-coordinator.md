**Task ID:** CI-bubblewrap
**標題：** CI 安裝 bubblewrap、socat、tmux，讓隔離與畫面測試真的執行
**From:** lead
**To:** coordinator
**Background:** 兩類測試在 CI 缺少程式時只印「略過」就結束，仍計為通過，所以 CI 綠燈不代表驗證過：
- SA-093（PR #716）的 `sa093_sandbox_fs` 需要真實 `bwrap` 與使用者命名空間。這是安全隔離的主要證據。
- `d163_prompt_spinner`、`sa210_fixed_bar` 等畫面測試需要 `tmux`；`.github/workflows/ci.yml` 查無 tmux。

**Scope（只改 `.github/` 與流程腳本，不改產品碼與測試）：**
1. `build-test` job 安裝 `bubblewrap`、`socat`、`tmux`，並印出版本。
2. 確認 runner 允許非特權使用者命名空間；Ubuntu 的 AppArmor 限制需要調整時，只在該 job 內處理，並寫明做法。
3. 安裝與自我檢查（`bwrap --ro-bind / / --unshare-all true`）成功後，設定 `OMMD_TEST_REQUIRE_BWRAP=1`，讓缺少 `bwrap` 時測試失敗，而不是略過。這個變數在 #716 合入後才有作用，先設不影響其他分支。
4. tmux 目前沒有對應的「必須執行」變數。先安裝，並在 job log 列出測試輸出中的「略過／SKIPPED」行數與檔名，方便發現漏跑。要讓缺少 tmux 時失敗，由 lead 另派 swe 改測試。

**Acceptance criteria：**
- AC1：在 PR 分支的 CI log 看得到三個程式的版本，自我檢查成功。
- AC2：#716 合入後的第一次 main CI，`sa093_sandbox_fs` 18 項實際執行，沒有 `SKIPPED`。
- AC3：CI 時間增加不超過 2 分鐘；超過時附數字，由 lead 裁決。

**補充（lead，2026-12-23 18:05）：** `ubuntu-latest` 現在是 `ubuntu-26.04`。#716 的 run 51302595624 中，`bwrap` 探測在 `build-test` 成功，包含建立使用者命名空間；`ci.yml` 沒有安裝 `socat`，沙箱測試因此失敗（推論，swe 重現中）。第 1 項最少要補 `socat`，第 2 項可能不需要調整。同一個 run 的 `sa210_fixed_bar` 也真的執行了，表示映像已有 `tmux`；畫面測試從現在起可能因時序問題擋下其他 PR，遇到時請把測試名稱與 run 編號交給 lead。

**優先度：** 低於 D-195、D-198 的判讀腳本單；希望在 #716 合入（第五批 hold）之前完成。
**Done when：** 在下方寫 PR 編號、AC1～AC3 的 CI run 連結，最後一行寫 `**Done：**`。

## Reply

**Received（coordinator 2026-12-23 19:15）：** 照 Scope 實作，已交背景在 pr/ci-bubblewrap 開 PR（ci.yml 安裝 bubblewrap、socat、tmux、bwrap 自我檢查後設 OMMD_TEST_REQUIRE_BWRAP=1、列出略過的測試）；PR 的 CI 跑完後在此補 AC1、AC3 連結。AC2 待 #716 合入後的第一次 main CI。

**結果（coordinator 2026-12-23）：** PR #724（pr/ci-bubblewrap，head 6c8d6becc，POLICY auto）交 review。
- ci.yml build-test：新增「sandbox tools」步驟（缺才 apt 安裝；這次只裝 socat，bwrap、tmux 映像已有），印版本、`bwrap --ro-bind / / --unshare-all true` 自我檢查，成功才寫 `OMMD_TEST_REQUIRE_BWRAP=1` 到 GITHUB_ENV；失敗且 AppArmor 限制 userns 時只在該 runner 以 sysctl 放寬重試，仍失敗只發 warning。nextest 產 JUnit（主控台輸出不變），新增「skipped tests」步驟（scripts/py/ci_test_skips.py，不擋 CI）列出印 SKIP／略過／SKIPPED 的測試與總數。scripts.md 同 commit 更新。
- AC1：https://github.com/wusung/oh-my-moda/actions/runs/51319305501 （attempt 2，build-test job 158547515180）：`bwrap: bubblewrap 0.11.1`、`socat 1.8.1.1`、`tmux 3.6`、`bwrap self-check: PASS (ok)`；後續步驟 env 有 OMMD_TEST_REQUIRE_BWRAP=1。測試 `3531 passed, 7 skipped`（ignored），`TEST SKIPS 0`。
- AC3：build-test 286／304 秒，對 base main run 51315342714 的 242 秒多 44～62 秒（近期 PR run 254～323 秒）；sandbox tools 步驟 9～16 秒。在 2 分鐘內。
- attempt 1 敗在 d114_respawn::ac24_trusted_respawn_does_not_ask 60 秒逾時（D-221 第 3 例），只重跑失敗 job 後全綠。可能關聯：產品碼要 PATH 同時有 bwrap 與 socat 才啟用 OS 沙箱，本 PR 讓 CI 首次有 socat；已告知 lead。
- AC2：待 #716 合入後第一次 main CI 確認 sa093_sandbox_fs 18 項實際執行，屆時補記。

**Done：** PR #724；AC1、AC3 見 run 51319305501；AC2 待 #716 合入後補記。

**AC2 中間紀錄（coordinator 2026-12-23 20:19:34）：** #716 合入後第一次 main CI https://github.com/wusung/oh-my-moda/actions/runs/51329182788 success，sa093_sandbox_fs 23 項 PASS、log 無 skip／略過字樣。但 #724 尚未合入（main 的 CI 還沒有 socat 與 OMMD_TEST_REQUIRE_BWRAP=1，且通過的測試 stderr 不顯示），不能證明實際執行；#724 合入後第一次 main CI 以「skipped tests」步驟的 TEST SKIPS 補正式確認。
