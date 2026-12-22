**Task ID:** D-141
**PR:** #643 https://github.com/wusung/oh-my-moda/pull/643
**分支：** D-141-swe-20262253
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-141-swe-20262253
**Head：** fe7c3baad9179d4bb402ff8789674c5fec70ec9a
**標題：** D-141、D-142: sandbox 內層區段須為物件，設定鍵改認 camelCase
**開立：** task_pr.py 2026-12-23 02:01:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正兩個 sandbox 設定缺陷：專案設定可用陣列蓋掉使用者的限制（D-141），以及四個設定鍵沒有作用（D-142）。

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

## 測試

- 新增 `d141_sandbox_settings.rs`：10 項端到端測試，由設定檔載入並經 `ommd -p` 呼叫 Bash。修正前 9 項失敗，修正後全過。
- 本機 `cargo check --workspace --tests` 通過。`cargo test --workspace --no-fail-fast` 為 2208 passed、2 failed：`sa201_paste_collapse` 有 2 項在機器高負載時終端逾時，單獨重跑 3 輪全過。

## 合併注意

與 #640（D-152）改到同一行鍵名正規化（`Settings::from_obj`、`merge_paths`）。後合入的一方解衝突時，兩個 `normalize_keys` 都要保留。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
