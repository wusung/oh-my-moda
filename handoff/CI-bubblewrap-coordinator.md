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
