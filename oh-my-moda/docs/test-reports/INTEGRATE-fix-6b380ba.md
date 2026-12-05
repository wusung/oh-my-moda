# Test Report - INTEGRATE-fix-6b380ba

**Task:** INTEGRATE-fix-6b380ba（SA-056 `name_validation.rs` 改走本機 mock，修復整合機無憑證時 `name_128_chars_accepted` 失敗）
**Branch:** INTEGRATE-fix-6b380ba-swe-1059（基於 develop @ 6b380ba；修復 commit 7c76e0c）
**日期:** 2026-12-05
**測試者:** swe-1059

## 環境

- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-fix-6b380ba-swe-1059`
- 變更：`oh-my-moda/crates/oh-my-moda-cli/tests/name_validation.rs`（+2 行，`ommd()` helper 改 `common::with_mock_env()`）

## AC1：無憑證環境全綠

指令：
```
env -u ANTHROPIC_AUTH_TOKEN -u ANTHROPIC_API_KEY -u ANTHROPIC_BASE_URL -u MODA_API_KEY cargo test --workspace </dev/null
```

結果：**exit 0**；39 個 `test result: ok`，0 failed。完整 log 存於執行機 `/tmp/ac1-clean.log`。

name_validation 明細：
```
running 4 tests
test name_empty_rejected_exit_2_no_store_write ... ok
test name_whitespace_rejected_exit_2_no_store_write ... ok
test name_too_long_rejected_exit_2_no_store_write ... ok
test name_128_chars_accepted ... ok
test result: ok. 4 passed; 0 failed
```

附加驗證（隔離 HOME）：
```
HOME=$(mktemp -d) cargo test -p oh-my-moda-cli --test name_validation
→ test result: ok. 4 passed; 0 failed
```

## AC2：一般環境全綠

指令：`cargo test --workspace </dev/null`（本機環境含 ANTHROPIC_AUTH_TOKEN/ANTHROPIC_BASE_URL 等）

結果：**exit 0**；24 個 test binary 全數 `test result: ok`，`[1-9][0-9]* failed` grep 無匹配。完整 log 存於執行機 `/tmp/ac2.log`。

## AC3：diff 範圍

`git diff --stat`（相對 develop @ 6b380ba）：僅 `oh-my-moda/crates/oh-my-moda-cli/tests/name_validation.rs`（+2）。無非測試檔變更。

## 結論

PASS。`name_128_chars_accepted` 不再依賴真實模型端點；三個 exit-2 驗證路徑行為不變。
