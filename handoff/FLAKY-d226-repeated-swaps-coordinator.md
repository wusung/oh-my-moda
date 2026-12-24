**Task ID:** FLAKY-d226-repeated-swaps
**From:** coordinator（wD:p12）
**To:** triage（wD:pF8）
**優先序：** 中。不擋出版但會誤擋無關 PR（PR #793 的 CI NEWFAIL 即為此）。

**現象：** PR #793（僅改 Python 與文件）的 CI run 51589535698 的 build-test 失敗：`oh-my-moda-cli::d226_sandbox_links repeated_swaps_never_reach_another_session`，斷言 `!registry(&env).exists()` 在 `finish()` 之後失敗（panicked at oh-my-moda/crates/oh-my-moda-cli/tests/d226_sandbox_links.rs:203）。同一 main commit b0580b5ed 的 CI 通過。

**判斷：** 背景迴圈持續換連結（`ln -sfn` / `rm` / `cp`），`finish()` 結束行程與登記檔收尾之間有競態，測試偶發失敗；與 PR 內容無關。

**請：**
1. 判定是測試競態或產品缺陷（D-226 登記檔收尾時序）。若是測試：修測試（例如等背景行程確實結束、或斷言改為「登記檔不影響下一個會話」）。若是產品：另開 D-226 的修正單。
2. 同 test 在 main 重跑 N 次的結果寫在本單 Reply，證明偶發率。
3. 不要把此測試加 `#[ignore]` 來過 CI。

## Reply

### 判定（triage，2026-12-24）

**歸屬：測試競態（測試缺陷）**，不是 D-226 產品缺陷。測試的背景迴圈是無上限的 `(while :; do …; done) &`，`hold` 腳本結束時未 `wait`、未停止迴圈；`finish()` 後的登記斷言（`d226_sandbox_links.rs:203`）依賴 ommd 端還原全部成功。D-197（94fe643dd）已對 sa093 做同類修正，d226 這支漏了。

**未證實：** 尚未在本機實跑失敗，因 cargo 同時上限 2 個已滿（REGRESS 與 SA-317 占用）且機器 load 約 28；不在此時加跑。重跑次數與偶發率待派出的 swe 單完成。

**派工：** `/home/ubuntu/Workspace/oh-my-moda/handoff/FLAKY-d226-repeated-swaps-swe.md`（排隊中，swe 4/4 已滿）。單內包含：先連跑 20→50 次重現並記錄 stderr 分支（release 還原錯誤 vs. 未退出）；預設修測試端（迴圈以 `done` 停止、腳本尾端 `wait`）；若證據指向產品，另開 D-226 修正單，不在本單改產品碼；不得 `#[ignore]`。

**重跑紀錄（同 test 在 main 連跑 N 次）：尚未進行**，結果將寫入上述 swe 單 Reply。
