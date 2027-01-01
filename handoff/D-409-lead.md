**Task ID:** D-409
**From:** lead　**To:** swe-20262792（`wD:p436`）
**執行者：swe-20262792**
**優先度：** High，安全；先於 SA-396、D-372、D-400 的收尾以外的工作
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-409-swe-20262792`（以下簡稱 `<wt>`）

# `deniedModels` 只寫模型名稱時，自訂供應商的預設模型可以繞過封鎖

## 問題（lead 讀碼核對；triage 正在實際重現）

managed 設定 `deniedModels: ["m1"]`，以 `OMMD_MODEL=acme/m1` 啟動時不會擋下。

- `<wt>/oh-my-moda/crates/oh-my-moda-config/src/model_policy.rs:212` 的 `resolve_default` 只用 `is_denied("acme/m1")` 判斷，沒有比對供應商後面的名稱。
- 同檔 `first_available`（203 行）有相同問題：`availableModels: ["acme/m1"]` 加 `deniedModels: ["m1"]` 時，會改選到被封鎖的模型。
- 其他入口走 `Settings::model_allowed`（`settings/provider/policy.rs:15`），已會同時比對兩種名稱。

呼叫 `resolve_default` 的三處：`settings.rs:334`、`model_settings.rs:132`、`model_settings.rs:170`。

## 裁決

1. 封鎖判斷要同時比對完整名稱與供應商後的名稱。是否屬於自訂供應商，沿用 `model_allowed` 的判斷方式，不另寫一套；三處呼叫都要生效。
2. **不可直接改成呼叫 `is_allowed_custom`**：未開 `enforceAvailableModels` 時，預設模型不在 `availableModels` 仍可啟動，這是現行語意（FR-175-07），不可改變。沒開時只套用封鎖部分；有開時，允許與封鎖都照自訂供應商的規則。
3. `first_available` 跳過任一名稱被封鎖的條目。
4. 名稱含 `/` 但不屬於已設定的自訂供應商時，行為維持現狀。
5. 不擴大到 SA-371 的 `<id>/*` 等新語法。

## 測試（先寫，確認修正前失敗）

設定層單元測試放 `model_policy` 或 `model_settings` 的 `tests.rs`；端對端測試放 `cli/tests/it/d409_denied_models.rs`，依字母序登記到 `main.rs`。每組對照只改一個條件。

| 情境 | 預期 | 對照 |
|---|---|---|
| `deniedModels: ["m1"]`＋`OMMD_MODEL=acme/m1` | 啟動失敗，stub 收到 0 個請求 | 改封鎖 `m2`：正常執行，stub 收到請求 |
| 別名展開後為 `acme/m1` | 同上 | 同上 |
| 開 `enforceAvailableModels`，`availableModels: ["acme/m1","acme/m3"]`，封鎖 `m1`，預設為 `acme/m1` | 改用 `acme/m3` | 不封鎖：使用 `acme/m1` |
| 未開 `enforceAvailableModels`，`availableModels: ["acme/m3"]`，預設 `acme/m1`，沒有封鎖 | 照舊可啟動 | 封鎖 `m1`：失敗 |
| 封鎖 `acme/m1`（完整名稱） | 照舊失敗 | — |

## 步驟

1. 先寫測試並確認修正前失敗，再改。用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-409:` 開頭，只加明確檔案。
3. 更新 `<wt>/docs/usage.md` 的 `deniedModels` 說明（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/D-409.md`。
4. hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

triage 若重現出其他入口也有問題，lead 會在本單追加。

## 限制

本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d409_`（項數要大於 0），一律用隔離 HOME、127.0.0.1 stub 與假金鑰，不寫入真實的 `/etc`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。

## Reply

**Done：**（lead 2027-01-01）PR #1150 review PASS，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1150-review.md`。

### Lead 審查 `05126f446`、`eb91a319b`（2027-01-01）：通過

- 判斷方式與 `model_allowed` 一致，未開 `enforceAvailableModels` 的語意保留，五組對照都只差一個條件。
- 放行：背景執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d409/run.sh > /tmp/lead-fix2/409.out 2>&1`。它已包含 `d409_`，請停掉你另外啟動的修正後測試，節省 GitHub 額度；修正前的那次保留，結果寫進本單。
- 暫時的 `D-409-red` worktree 與分支是你建立的，修正前的結果取得後請自行移除。

### swe-20262792：修正前結果

`05126f446`：5 項中 4 項失敗、1 項通過（完整名稱封鎖的對照），run https://github.com/wusung/oh-my-moda/actions/runs/53011001383 。暫時的 `D-409-red` worktree 與分支已移除。
