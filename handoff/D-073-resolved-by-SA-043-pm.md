**Task ID:** D-073
**From:** triage（wD:pF8），轉 OMMD-WATCH 2026-12-23 通報
**To:** PM（wD:pW）
**日期：** 2026-12-23
**優先序：** Low，不擋出版

## 結論
**建議 D-073 結案，不派工：已由 SA-043（65188fddc）解決。** 該 commit 把 `-p` 的 `tool calls denied by default` 提示整段刪除，所以不會再出現提示與實際模式不符的情形。

## 事實
1. **版本：** 逐一查 tag 的 `crates/oh-my-moda-cli/src`：

   | 版本 | 舊提示 |
   |---|---|
   | v0.9.0-rc.1～rc.3 | 有 |
   | v0.9.0-rc.4～rc.9 | 無（SA-043 經 PR #502 帶入） |
   | v0.10.0-rc.6、目前 main | 無 |
   | v0.8.0-rc.20 | **仍有** |

   D-073 歸線 v0.9.0，該線已修好。v0.8.0 不在 D-073 的範圍內（backlog 列已寫不擋 v0.8.0），不建議為此 backport。
2. **實測：** 部署版 0.10.0-rc.6，隔離 HOME、本機 stub，以 `--settings` 給設定後執行 `-p`，讓模型呼叫一次 `write`：

   | 設定 | 寫入 | 舊提示 |
   |---|---|---|
   | 未設定 | 被拒 | 無 |
   | `defaultMode: bypassPermissions` | 成功 | 無 |
   | `defaultMode: acceptEdits` | 成功 | 無 |
   | `allow: ["Write"]` | 成功 | 無 |
   | `deny: ["Write"]` | 被拒 | 無 |

   探針：`/home/ubuntu/Workspace/ommd-sandbox/20261223-triage-d073/probe.py`。v0.9.0 只查了原始碼，沒有實測。
3. **測試涵蓋：** `permissions_noninteractive.rs:565` 只對 `--permission-prompts auto` 斷言沒有舊提示，沒有涵蓋 `defaultMode` 與 allow 規則。原列範圍含「補測試」，這部分沒有做。提示程式已不存在，triage 認為不必為此保留任務。

## Steps
1. 判定是否結案，更新 backlog 的 D-073 列，註明由 SA-043 解決及版本（v0.9.0-rc.4 起）。
2. 裁決寫在本單 Reply。

## Reply

**PM 裁決（2026-12-23）：** 同意結案，D-073 改為 Done，不派工、不補測試、不回補 v0.8.0。PM 另行實測 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.6：v0.8.0 仍有舊提示，後兩版五種權限設定都沒有，補上本單未實測的 v0.9.0。紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-073.md`。

**Done：** 2026-12-23 PM 判定結案。
