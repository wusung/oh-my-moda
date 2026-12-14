# D-015 合併單：bash 工具 timeout 可由 `OMD_BASH_TIMEOUT_SECS` 覆寫

- **Task ID**：D-015
- **分支**：`D-015-bash-timeout`
- **Worktree**：`/home/ubuntu/Workspace/oh-my-moda-wt/D-015-bash-timeout`（cargo 根目錄：`/home/ubuntu/Workspace/oh-my-moda-wt/D-015-bash-timeout/oh-my-moda`）
- **Commit**：`b0d3100` D-015: bash 工具 timeout 可由 OMD_BASH_TIMEOUT_SECS 覆寫（預設 30s 不變）
- **日期**：2026-12-05
- **執行者**：swe-1080
- **依據**：backlog D-015（defect / High）；PM 裁決 2026-12-05（修法 (a)：可配置 timeout、預設 30s 不變、不接受純文件化）

## cargo check 最後 5 行（真實輸出）

```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
```

`cargo check --workspace` 與 `cargo check --workspace --tests` 皆通過；僅既有 warning，無 error，無新增 warning。`cargo check` 未產生任何 diff（`git status` 僅 `crates/oh-my-moda-agent/src/tool/bash.rs` 一檔）。

## cargo test -p oh-my-moda-agent（真實輸出尾部）

```
test result: ok. 70 passed; 0 failed; 0 ignored; 0 measured; ... finished in 1.01s
test result: ok. 28 passed; 0 failed; ...
（其餘 9 個 test binary 全部 ok；doc-tests 0 passed）
```

- 新增測試 `tool::bash::tests::bash_timeout_env_resolution_and_enforcement`：**ok（1.00s）**。
- ⚠️ 首次全量跑時 `skills::tests::execute_script_skill_passes_args` 偶發失敗（`Text file busy (os error 26)`，spawn script 的 ETXTBSY 競態），重跑即全綠；與本次改動無關（本次未動 skills.rs）。已如實回報，供 Lead 判斷是否另案追蹤該 flaky test。

## git log --oneline develop..HEAD

```
b0d3100 D-015: bash 工具 timeout 可由 OMD_BASH_TIMEOUT_SECS 覆寫（預設 30s 不變）
```

## 改動清單與原因

| 檔案 | 變更 | 原因 |
|------|------|------|
| `crates/oh-my-moda-agent/src/tool/bash.rs` | (1) 新增 `DEFAULT_BASH_TIMEOUT_SECS: u64 = 30` 與私有函式 `bash_timeout_secs()`：讀 `OMD_BASH_TIMEOUT_SECS`；未設／解析失敗／`0` → 30；`>=1` 直接採用（無上限）；無效或 0 時向 stderr 印單行無機密無 ANSI 警告（換行字元以空格取代以保證單行）。(2) `invoke()` 改用 `tokio::process::Command` + `kill_on_drop(true)`，`Duration::from_secs(bash_timeout_secs())` 取代固定 30。(3) doc comment 更新：預設 30s 仍為 NFL-001.01；`OMD_BASH_TIMEOUT_SECS` 僅供冷建置等長時命令覆寫，預設不變。(4) 新增 `#[cfg(test)]` 測試（env 解析 five cases＋`sleep 2` 在 1s timeout 下被中斷） | D-015 需求；並修復「timeout 實際不會生效」的既有缺陷（見下方重要發現） |

不 commit 任何 `.env`、機密或 `Cargo.lock` 變更；改動僅上述一檔。

## ⚠️ 重要發現（超出 handoff 字面範圍，需 Lead 知悉）

**原實作的 30s timeout 從未生效。** 原碼 `timeout(Duration::from_secs(30), async { Command::new("sh")...output() })` 中，`std::process::Command::output()` 是**同步阻塞**呼叫；async block 第一次 poll 就會阻塞到命令結束才返回，`timeout` 沒有任何機會觸發。實測（本次修復前）：`OMD_BASH_TIMEOUT_SECS=1` 時 `sleep 2` 仍完整跑完並回傳 `Ok(status 0)`。

D-014/D-015 背景所述「冷建置約 60s 必被 30s 殺」與實際程式行為不符——若無其他外層機制（如 agent loop 的 wall-clock 限制），原 timeout 對所有命令均不生效。

因此本次除環境變數外，**必須**一併改用 `tokio::process::Command`（tokio "full" feature 已啟用）+ `kill_on_drop(true)`，timeout 才會真正觸發；否則 handoff 驗收條件「`OMD_BASH_TIMEOUT_SECS=1` 時 `sleep 2` 在約 1s 被 timeout」無法達成。語意變更：timeout 觸發時直接子行程（`sh`）會被 kill；同 process group 的 grandchildren 仍不被殺（與原註解宣稱的行為一致）。預設 30s 數值不變，但「預設 30s 會真正 kill 命令」屬行為變更，請 Lead 裁決是否需同步更新 NFL-001.01 相關文件（本任務依 handoff「不改規格文件」未動）。

## 驗收條件逐條

- ✅ `cargo check --workspace` 通過（僅既有 warning）
- ✅ `cargo check --workspace --tests` 通過（僅既有 warning）
- ✅ `cargo test -p oh-my-moda-agent` 新增測試全綠；既有測試全綠（一次 flaky ETXTBSY 已重跑確認，與本改動無關）
- ✅ 未設 `OMD_BASH_TIMEOUT_SECS` 時回退 30（單元測試 `bash_timeout_env_resolution_and_enforcement` 驗證 unset → 30）
- ✅ 未 commit `.env`／機密；`Cargo.lock` 無變更（`git status` 僅 bash.rs）
- ⚠️ 預設行為「數值」不變（30s），但 timeout 機制由「形同虛設」變為「真正生效」——見上節，需 Lead 裁決

## 未做（依 handoff 範圍）

- 不改 NFL-001.01 規格文件；不新增 settings 鍵（環境變數 only）；不動 permission gate；不動 webfetch 等其他 timeout；不 merge、不 push、不刪 worktree／分支。

## 請 platform / Lead 批次整合時注意

1. 合入後 `OMD_BASH_TIMEOUT_SECS` 即生效；正式環境預設不變（30s 且現在真正會 kill）。
2. 若 NFL-001.01 語意（「30s 逾時 kill」）與原實作（不 kill）有出入，文件側需 Lead 裁決是否補記。
3. `skills::tests::execute_script_skill_passes_args` 有 ETXTBSY 偶發失敗，建議另立 defect 追蹤。

## 後續

- 不 merge、不 push、不刪 worktree／分支；交由 Lead／platform 批次整合。
- 已回報 Lead（wD:pT）。
