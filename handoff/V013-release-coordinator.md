**Task ID:** V013-release（ommd v0.1.3 收斂與發版）
**From:** coordinator（wD:p12）
**To:** 紀錄（使用者指示全程由 coordinator 執行，不交其他 agent）
**Background:** 使用者 2026-12-07：「幫忙出一個 v0.1.3」「你幫忙修好，包含流程與現況 再出」「為了出 0.1.3，全都你做到好，並調整好流程/文件/補齊交接 不要交給其他 agent做」。
v0.1.2（35de844，2026-12-06 18:47）之後 develop 一直無法部署：SA-016 合入（37237a7）解衝突時把 crates/ 整個換成舊版，遺失 551 行（SA-200／D-023 工具呈現、權限通知），另有 7 個 CLI 測試失敗被 `cargo test` 的 fail-fast 遮住。

## 結果
- 部署：`DEPLOY PASS 6444bde`，`ommd --version` → `oh-my-moda-cli 0.1.3`，tag `v0.1.3`、`deploy-20261207-0043-6444bde`，已推 GitHub（push-last.log：PUSH OK 4719a3e..25b3a6e）。
- 測試：`cargo test --workspace --no-fail-fast` 555 passed／0 failed（integrate.sh 部署前重跑）。
- 整合報告：oh-my-moda/docs/integration/1000768.md（任務清單已補正）。changelog：docs/changelog.md「v0.1.3」節（1db9439）。
- backlog：SA-013/018/039/049/053/200/203/210 → Deployed（待 qa 驗收、PM 判定）；SA-061 → Redo。

## 程式碼修正（分支 DEVELOP-REGRESS-37237a7-coord，ff 合入 develop 61c9340）
1. 09e88dc revert 37237a7（補回 551 行）
2. e81e876 刪除未編譯的殘留檔 oh-my-moda/main.rs
3. 1a02dd2 no-progress 每次工具呼叫只計一次；移除 SA-200 留下的 4 處 DEBUG 輸出
4. 61c9340 權限不重複詢問；assistant 標記恢復 FR-154-01；ac154_no_color 只檢查顏色碼

## 流程修正（main）
| 項目 | 檔案 | commit |
|---|---|---|
| 合併前檢查（未編譯 .rs／無程式碼／大量刪除） | scripts/merge-guard.sh、lib-roles.sh 批次步驟 2 | 6babee7 |
| verify-fail `**暫停：**` 行停止自動開 dev-N | scripts/swe-fix-start.sh | 1bf7d65 |
| 批次在合入 develop 前測試、失敗者排除 | lib-roles.sh、AGENTS.md | b52acc3 |
| triage Reply 必須附交接單路徑或 `**不需修：**` | TRIAGE-procedure.md、pump.sh | a38f21b |
| integrate／批次測試 `--no-fail-fast`；Task ID 用 `--full-history` | integrate.sh、lib-roles.sh | 58f8258 |
| 路徑防護：擋根目錄 docs/requirements/、oh-my-moda/main.rs | scripts/hooks/path-typo-guard.sh | 58f8258 |
| backlog 還原（c54647d 清空正本 296→0 行） | oh-my-moda/docs/requirements/backlog.md | cd1f200 |
| .gitignore 排除 target-*/（SA-203 分支誤提交 3516 個編譯產物） | .gitignore | 36e214d |
| 回歸報告目錄不存在時先建立（否則同 hash 每輪重跑、誤判「新失敗」） | scripts/regress-acceptance.sh | 本次 |
| AGENTS.md：merge-guard、--no-fail-fast、暫停行、CLI 程式碼與 backlog 正本位置 | AGENTS.md | 本次 |

## 作廢與暫停
- 批次 BATCH-20261207-0031、BATCH-20261207-0033 作廢（handoff/archive/）。
- verify-fail 暫停（刪除 `**暫停：**` 行即恢復，推進器會開 dev-N）：SA-011、SA-062、SA-204（實作在未編譯檔，須在 crates/oh-my-moda-cli/src/main.rs 重做）、SA-200-swe-1121（與 61c9340 在 loop_.rs 衝突）、SA-203（分支含 target-dev/，原目的已由 61c9340 達成，建議作廢）。
- 分支 DEVELOP-REGRESS-37237a7-swe-1134 作廢（swe-1134 建立，未刪除）。
- swe-1131／1134／1135／1136 已停止（不是 coordinator 開的 tab，未關閉）。

## 已知問題（未在 v0.1.3 處理）
- 未指定 `--model` 時預設送 `model=moda`，端點回 HTTP 400（OMMD-PROVIDER）。
- 驗收回歸環境沒有 ommd key；本機 litellm 用 .env TOKEN 查 /v1/models 回 HTTP 400「No connected db」（0.1.2 與 0.1.3 相同）→ D-023 回歸 FAIL 1 屬環境問題（handoff/REGRESS-6444bde-triage.md 已註「不需修」）。

## Reply
**不需修：** 本單為發版紀錄，已完成。
