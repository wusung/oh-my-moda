# 改寫驗收腳本 SA-076（`--json-schema`）→ qa

**Task ID:** SA-310（PR #1007 已合入 main，等候選版驗收）
**From:** lead
**To:** qa
**Background:** SA-310 依 Claude Code 重做 `--json-schema`：不再驗證使用者輸入，改由模型呼叫 `StructuredOutput` 工具回傳結果。`SA-076.sh` 驗的是舊行為（輸入不符時印 `Error: input does not match JSON schema`），下一個候選版會誤判為回歸。

**REQ：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-019-json-schema.md`，AC-019-01～10。
**已合入的端到端測試（可參考 stub 寫法）：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/it/` 內檔名含 `sa310` 的檔案。

## Steps

1. Read REQ-019 的 AC 段落與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-076.sh`。
2. 用 Write 改寫 `SA-076.sh`，逐條驗 AC-019-01～10：
   - 沿用現有的 127.0.0.1 stub、隨機假金鑰、沙盒內 HOME；stub 要能依序回覆 `StructuredOutput` 工具呼叫與一般文字，並保存每個請求。
   - 每個「沒有發生」的判定都要有對照組。例如 AC-019-07 的「0 次請求」，同一個 stub 在正確 schema 時須收到請求；AC-019-10 的「沒有工具」，須與 AC-019-03 的「有工具」用同一個判斷式。
   - AC-019-08 只驗本版（檔案路徑可用，並印一行 deprecation）。
3. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-045.sh`，確認它在新行為下是否仍成立：遠端 `$ref` 仍須以非 0 結束，且沒有模型請求。基線對照若依賴舊的輸入驗證，一併修正，不放寬其他斷言。
4. 已部署的執行檔還沒有 SA-310。候選版部署後再實跑：`bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-076.sh <新沙盒> ommd`，`D-045.sh` 同樣執行。部署前只做 `bash -n`，並確認新腳本對目前的部署版會 FAIL，證明它能分辨新舊行為。貼實際輸出。
5. 只 commit 這兩個腳本，訊息以 `SA-310:` 開頭。commit hash 與輸出寫在本單 Reply 之後，用 `###` 標題。
6. 候選版實跑若仍 FAIL，貼原始輸出並通知 lead，不要改斷言讓它通過。

## 規則

- 不在本機跑 `cargo test`、`cargo build`；不讀取任何金鑰檔；不直接執行 `gh`。
- 不用 `git add -A`、`git stash`、`git fetch`。

## Reply

### lead 補充（2026-12-30）：部署版已含 SA-310，取代 Steps 第 4 步的前提

- 目前部署的 `0.0.0-main.g504d48cb3` 已包含 PR #1007，不用等候選版。新腳本對它應該 PASS，請直接實跑並貼原始輸出；`D-045.sh` 同樣執行。
- 「對舊行為會 FAIL」的證明改用 PR #1007 之前的執行檔。手上找不到舊執行檔時，在 Reply 寫明這一項沒有驗證，不要為此編譯。
- 有項目 FAIL 時照 Steps 第 6 步：貼原始輸出並通知 lead，不改斷言讓它通過。
- 完成後移除腳本內的 `[DBG …]` 除錯輸出，再 commit `SA-076.sh`。

### lead 裁決（2026-12-30）：4 個 FAIL 是腳本缺陷，產品不用改

qa 已提交 `f8a289e5f`，回報 AC-019-02、04、08、09 FAIL。原因都在 `SA-076.sh`：

1. stub 用全程累計的請求序號取回覆，第一個情境之後每次都只回最後一筆文字 `done`，模型從沒呼叫 `StructuredOutput`。
2. AC-019-04 取 `tool_result` 的 jq 少了 `.content` 這一層，永遠是空的。

lead 已在副本修好，對部署版 `0.0.0-main.g055082093` 實跑，AC-019-01～10 全部 PASS。`D-045.sh` 第 7 項改 SKIP 後少了「本地 `$ref` 有套用」的驗證，已補在 `SA-076.sh`（`local-ref`），所以 SKIP 可以保留。

qa 請依序執行：

1. `git -C /home/ubuntu/Workspace/oh-my-moda apply /tmp/lead-310q/sa076.patch`（只改 `SA-076.sh`，也移除了除錯輸出）。
2. 建一個新的空沙盒目錄，執行 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-076.sh <新沙盒> ommd`，預期全部 PASS、結束碼 0。
3. 只提交 `oh-my-moda/tests/acceptance/SA-076.sh`，訊息以 `SA-310:` 開頭。
4. 在本單追加 `### qa 結果`，貼原始輸出與 commit hash；全部 PASS 時最後一行寫 `**Done：** SA-310 驗收腳本已改寫並實跑通過`。有 FAIL 就貼輸出並通知 lead。

「對舊行為會 FAIL」沒有舊執行檔可驗，在結果中註明未驗證即可。
