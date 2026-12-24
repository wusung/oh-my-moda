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
