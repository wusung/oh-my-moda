**Task ID:** SA-376
**PR:** #1040 https://github.com/wusung/oh-my-moda/pull/1040
**分支：** SA-376-swe-20262700
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262700
**Head：** fd9108d6edd5c8b2ef87ee4f855f8bf8e173136b
**標題：** 代理選擇與自訂 CA 憑證來源（第 1 批）
**開立：** task_pr.py 2026-12-30 18:59:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-376
分支: SA-376-swe-20262700
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-376-swe-20262700
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-verify-fail.md

## 範圍

REQ-327 第 1 批：代理選擇（FR-327-07～10）、CA 憑證來源（FR-327-03、04）、憑證錯誤提示與 debug log（FR-327-11、12 的 CA 部分）。用戶端憑證（FR-327-05、06）與 `/status`（FR-327-13）屬第 2 批，合入後 SA-376 維持 In Progress。

## 行為變更（寫入 changelog）

- `http` 與 `https` 端點使用同一個代理。`HTTPS_PROXY` 現在也用於 `http://` 端點；`https://` 端點只設 `HTTP_PROXY` 時也會經過代理。
- 本機端點（`localhost`、`127.0.0.1`）設了代理時也會經過代理，要直接連線須列入 `NO_PROXY`。
- 只支援 `http://`、`https://` 代理。`HTTPS_PROXY`、`HTTP_PROXY` 用其他協定時請求失敗，不改為直接連線；`ALL_PROXY` 用其他協定時警告並忽略。

## 改動

- `model/src/tls/proxy_guard.rs`：代理由 ommd 選擇，不依端點協定；`NO_PROXY` 接受逗號與空白。
- `model/src/tls/roots.rs`：信任清單由系統憑證、附帶的 Mozilla 憑證與 `NODE_EXTRA_CA_CERTS` 組成，`CLAUDE_CODE_CERT_STORE` 選擇前兩者。REQ-255 對根憑證的限制不變。
- `model/src/tls/ca_hint.rs`：憑證不受信任時提示 `NODE_EXTRA_CA_CERTS`。
- `cli/src/setup/network_notice.rs`：啟動警告；訊息不含代理變數的值。
- `d116_`、`d267_` 的測試設了假的 `HTTPS_PROXY`，補上 `NO_PROXY=127.0.0.1`。這是上述第一項行為變更的結果。
- 使用說明與開發筆記。

## 測試（GitHub Actions）

以下都在 `30de32a02` 執行，0 失敗。之後的 commit 只改 `docs/usage.md` 與 `docs/notes/swe/SA-376.md`。

| 測試 | 通過 | run |
|---|---|---|
| `oh-my-moda-model --lib` | 153 | 52728753126 |
| `oh-my-moda-cli sa376_` | 22 | 52729054289 |
| `oh-my-moda-model sa261_` | 8 | 52729613242 |
| `oh-my-moda-cli d244_` | 5 | 52730419008 |
| `oh-my-moda-cli d245_` | 17 | 52730970925 |
| `oh-my-moda-cli d145_` | 68 | 52731785408 |
| `oh-my-moda-cli d116_` | 10 | 52732280319 |
| `oh-my-moda-cli d267_` | 27 | 52732783553 |

較早的 head `54b1c548e` 完整 CI 有 8 項失敗，原因是上述測試的假代理設定，已修正。前次 review 指出 `anyhow::Error` 沒有 `.context`，該方法存在，程式也通過編譯，因此沒有修改。

🤖 Generated with [Claude Code](https://claude.com/claude-code)


**已合入：** PR #1040 7f15559abee5c24e5fa90decd8f6c0acb42d266f（pr_merge.py）
