**Task ID:** D-141
**PR:** #643 https://github.com/wusung/oh-my-moda/pull/643
**分支：** D-141-swe-20262253
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-141-swe-20262253
**Head：** 8cb0435bb8291fb3aa7b3a868dc47e0f34abad60
**標題：** D-141、D-142: sandbox 內層區段須為物件，設定鍵改認 camelCase
**開立：** task_pr.py 2026-12-23 08:58:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正兩個 sandbox 設定缺陷：專案設定可用陣列蓋掉使用者的限制（D-141），以及四個設定鍵沒有作用（D-142）。

**Task ID：** D-141（含 D-142）
**分支：** D-141-swe-20262253
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-141-swe-20262253

## 本次更新（8cb0435bb）

前一版（734e724c9）與 main 衝突，這次併入 main 解決，沒有改變本任務的行為。

- **衝突：** D-174（#668）與本任務都替 `read_managed` 加了一個參數，也都在 `merge_candidates` 讀檔後加前處理。兩者都保留：`read_managed(path, safe_mode, warnings)`，managed 路徑沿用 D-174 傳入的 `managed_file`。
- **前處理順序：** `guard.strip`、safe mode 移除、棄用鍵警告、鍵名正規化。safe mode 不移除 `sandbox`，所以本任務的檢查在 safe mode 下同樣有效。
- **測試：** `non_object_sections_fail_closed_in_every_layer` 保留 D-174 加的 safe mode 案例；`hook_on_failure/tests.rs` 改用新簽名。

```
8cb0435bb D-141: 併入 main，解 read_managed 與各層前處理和 D-174 的衝突
734e724c9 D-141: 併入 main，解 settings.rs 與 SA-311 的衝突
fe7c3baad D-141: sandbox 內層區段須為物件，設定鍵改認 camelCase（含 D-142）
```

## 問題與原因

- **D-141**：專案層寫 `"sandbox": {"filesystem": []}` 會讓使用者層的 `denyRead` 消失，沒有警告。serde derive 的 struct 也接受陣列，所以解析成功，合併時陣列再取代整個物件。
- **D-142**：`excludedCommands`、`failIfUnavailable`、`allowUnsandboxedCommands`、`certificateMasking` 沒有指定 camelCase 名稱，寫了也被忽略。`ommd sandbox --enable`／`--disable` 只改區域變數，卻顯示已生效。

## 修正

- `settings/sandbox.rs` 的 `parse()` 先檢查三個內層區段是不是 JSON 物件，不是就走 D-117 既有的 fail-closed 流程。所有設定層與 managed 同一規則。
- `normalize_keys()` 在合併前逐層統一鍵名。只加 serde alias 不夠：不同層混用兩種寫法時，合併後會有重複欄位而解析失敗。

## 行為變更

- `filesystem`、`network`、`certificateMasking` 寫成陣列時，會印警告、忽略該層的 `sandbox`，並拒絕權限相關呼叫，直到設定檔修正。
- 四個 camelCase 鍵開始生效。蛇形寫法仍可用，但每層每鍵在 stderr 警告一次；同層並存時以 camelCase 為準。
- **專案層的 `excludedCommands` 也會開始生效**，可放寬使用者的 sandbox。命中時整段命令（含 `&&` 之後）都不檢查寫入與網路，`denyRead` 仍會檢查。是否限制專案層屬於 SA-317，不在本 PR。
- `sandbox.enabled` 為 `false` 時不再套用 `failIfUnavailable`（FR-073-08）。否則鍵名修好後，這個組合會讓缺少 `bwrap` 的機器無法執行 Bash。
- `ommd sandbox --enable`／`--disable` 改為在 stderr 報錯，結束碼 1，不寫檔案。
- `ommd sandbox` 註明「只檢查命令文字，不是 OS 層隔離」，並把設定檔警告印到 stderr。

## 驗收條件與測試

以下測試都在 `d141_sandbox_settings.rs`（端到端測試，由設定檔載入並經 `ommd` 執行檔）或 `settings/sandbox/tests.rs`：

- 三個內層區段的 `[]` 與多元素陣列，在專案、local、使用者、`--settings`、managed 五種層都被擋下，且 stderr 有警告。
- 四個鍵的兩種寫法都生效；跨層混用時照合併規則生效。
- `--enable`／`--disable` 結束碼 1，不宣稱成功，檔案不變。

併入 main（37a5cd5db）後的本機結果：

- `cargo check --workspace --tests` 通過，module lint 通過。
- 全 workspace 測試 2611 passed、0 failed、4 ignored。分成 `-p oh-my-moda-cli` 與 `--workspace --exclude oh-my-moda-cli` 兩組執行，都加 `--no-fail-fast`。

## 合併注意

#640（D-152）與本 PR 在 `settings.rs`、`layer_merge.rs` 仍有衝突；#644（D-113）也改到這兩個檔。後合入的一方解衝突時，兩邊的前處理都要保留。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #643 0c4d67d6ef69e60bac1a34bb7c09a287cd9e07dc（pr_merge.py）
