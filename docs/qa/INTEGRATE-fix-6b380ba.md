# QA 自審 - INTEGRATE-fix-6b380ba

**Task:** INTEGRATE-fix-6b380ba
**審查者:** swe-1059（自審）
**日期:** 2026-12-05

## 對照交接單逐項核對

| # | 驗收條件 | 結果 | 證據 |
|---|----------|------|------|
| 1 | 無憑證環境 `cargo test --workspace` exit 0；`HOME=$(mktemp -d)` 單跑 name_validation → 4 passed | ✅ | 見 docs/test-reports/INTEGRATE-fix-6b380ba.md；clean env exit 0（39 × test result: ok）；HOME 隔離跑 4 passed |
| 2 | 一般環境 `cargo test --workspace` 全綠 | ✅ | exit 0，無 failed（/tmp/ac2.log） |
| 3 | diff 僅含測試檔（及必要的 tests/common 擴充） | ✅ | diff --stat：僅 tests/name_validation.rs +2 行；tests/common/mod.rs 未動 |

## Scope 核對

| Scope 項 | 結果 | 證據 |
|----------|------|------|
| 1. name_validation.rs 改用共享 mock，被測行為不放寬 | ✅ | `ommd()` 加入 `common::with_mock_env(&mut cmd)`（與 from_pr.rs 同型）；128 字元接受＋寫 store 斷言、exit 2 驗證斷言皆未更動 |
| 2. 全庫覆核 `--print`/`--interactive` 測試逐檔判定 | ✅ | 清單如下（逐檔，含不需改者） |
| 3. 不依賴真實網路／127.0.0.1:4000／環境既有憑證 | ✅ | 全數案例經本機 127.0.0.1:0 echo mock 或不到達模型呼叫點；AC1 無憑證環境實跑 exit 0 |

## Scope 2 逐檔判定（rg '"--print"|"--interactive"' crates/oh-my-moda-cli/tests/）

| 檔案 | 判定 | 理由 |
|------|------|------|
| background_mode.rs（3 處） | OK，mock | 全部經 `ommd()` → `with_mock_env` |
| safe_mode.rs（6 處） | OK，mock | 6 個測試皆 `common::with_mock_env` |
| session_id.rs（4 處） | OK，mock | 經 `ommd()` → `with_mock_env` |
| session_no_persistence.rs（6 處） | OK，mock | 經 `ommd()` → `with_mock_env` |
| worktree.rs（6 處） | OK，mock | 經 `omd_in()` → `with_mock_env` |
| from_pr.rs（多處） | OK，mock | 已由 32f77fa 改走 `with_mock_env` |
| boot1_model.rs（3 處） | OK，mock | 自帶 `start_mock_anthropic()`（127.0.0.1:0），含 unreachable-endpoint 案例 |
| name_validation.rs（4 處） | 已修 | 原 3 個 exit-2 案例不到模型呼叫；`name_128_chars_accepted` 原直連真實端點 → 本次改 mock |
| ide_flag.rs（2 處） | OK，不到模型 | `--ide --print` 走 ide.rs 直接 `println!` 路徑（exit-0 detected / no-IDE fallback 兩分支皆不呼叫模型）；無憑證實跑 exit 0 |
| interactive_eof.rs（2 處） | OK，不到模型 | stdin 為 /dev/null 或僅 `/help`＋EOF，`--prompt-suggestions false`，不進模型迴圈；無憑證實跑 exit 0 |

## 流程遵循

- [x] worktree 自 develop 建立、分支 `INTEGRATE-fix-6b380ba-swe-1059`
- [x] 未修改主 working tree；develop 僅 ff 合入
- [x] 未使用 `git clean/reset --hard/stash`；未碰遠端
- [x] commit message 含 Task ID
- [x] 未 prompt 其他 pane；僅回覆 lead（wD:pT）

## 判定

QA PASS。
