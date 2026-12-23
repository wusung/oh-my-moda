# 驗收實測 SA-060-swe-ommd-verify-fail（REQ：無（defect），條件取自 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-swe-ommd-verify-fail.md；部署 ommd @ c5ad76799（oh-my-moda-cli 0.8.0-rc.3）；qa 實測 2026-12-20 03:42；腳本 oh-my-moda/tests/acceptance/SA-060-swe-ommd-verify-fail.sh）

沙盒：/home/ubuntu/Workspace/ommd-sandbox/20261220-033917

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | cargo check --workspace 通過 | 未執行（禁止在主 repo 跑 cargo；過程性條件） | 腳本輸出 `SKIP 1 過程性條件，未黑箱`；間接證據：部署 c5ad76799 已成功建置並安裝為 ommd（`--help` 正常輸出，`claude_code_version":"0.8.0-rc.3"`） | ⏭ |
| 2 | 已 commit 所有變更 | `git log --oneline c5ad76799 -S escape_literal_braces -- oh-my-moda/crates/oh-my-moda-agent/src/tool/grep.rs`；`git merge-base --is-ancestor 700b49c59 c5ad76799` | `700b49c59 SA-060-swe-ommd-regex-defect: 修正 ommd 內部 grep 正則表達式錯誤（Ultrareview counted repetition 未閉合）`；`700b49c59 is ancestor of c5ad76799`；`git grep escape_literal_braces c5ad76799` 命中 grep.rs:13、:109 | ⏭ |
| 3 | 已寫 handoff/SA-060-swe-ommd-verify-fail-merge-platform.md | `git cat-file -e c5ad76799:handoff/SA-060-swe-ommd-verify-fail-merge-platform.md`；`git log --diff-filter=A c5ad76799 -- <該檔>` | `in-deploy`；新增於 `fccc4e151 handoff: 自動提交 7 張交接單（pump 規則 11）`；main 亦存在 | ⏭ |
| 4 | ommd 內部 grep 命令不再對 'Ultrareview {' 產生 regex parse error | 腳本在沙盒建 `sa060-acc/ultra.txt`（第 2 行 `struct Ultrareview { id: u32 }`），執行 `ommd -p --output-format stream-json --tools Grep --permission-prompts auto --max-turns 4 "<要求以字面 pattern 'Ultrareview {' Grep 該檔>"`，以 jq 取 pattern 完全等於 `Ultrareview {` 的 grep tool_use 及對應 tool_result | tool_use `{"path":"sa060-acc/ultra.txt","pattern":"Ultrareview {"}`；tool_result `{"matches":["sa060-acc/ultra.txt:2:struct Ultrareview { id: u32 }"]}`、`"is_error":false`；stdout/stderr 均無 `regex parse error`／`unclosed counted repetition`；`PASS 4 …`，腳本 rc=0，耗時約 20 秒 | ✅ |

## 不符合與疑點
- #1～#3（⏭）：屬 swe 過程性條件，不做黑箱。#1 依指示不在主 repo 跑 cargo，未取得 cargo check 原始輸出；#2、#3 以上表 git 查證為據，未引用 swe 報告。
- #2 版本來源疑點：部署 c5ad76799 位於 `release/v0.8.0`，其 grep 修正來自 `700b49c59`（Task ID 標為 SA-060-swe-ommd-regex-defect）；本 ID 的 PR #402 commit `60a739f35`、`4b77f4608` 及 `f4a6aea25` **不是** c5ad76799 的祖先。`git diff c5ad76799 main -- …/tool/grep.rs` 顯示 PR #402 另加的「非 UTF-8／二進位檔略過（search_file）」邏輯未進入本次部署；本次部署的目錄搜尋仍以 `fs::read_to_string(path)?` 讀檔，遇非 UTF-8 檔可能整次失敗。此點對應 Background 中的 `stream did not contain valid UTF-8`，但不在本 ID 驗收條件 1～4 內，未實測，交 PM 判斷是否需追蹤。
- #4：測試以單一檔案路徑實測；模型呼叫的工具名為小寫 `grep`，pattern 未被改寫，屬字面 `Ultrareview {` 直接送入 ommd GrepTool。
- 執行時 stderr 有 `warning: settings 區段無法解析…/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…"`，為環境設定警告，與本條件無關。

QA 實測：PASS（待 PM 判定）

## PM 判定（2026-12-20 10:15:00）
- 核對結果：本單的核心條件 #4（grep 對字面 `Ultrareview {` 不再產生 regex parse error）由 qa 在部署 c5ad76799 黑箱 ✅：tool_result 命中 `ultra.txt:2`，沒有 parse error，證據充分。PM 補核目前部署 rc.6：修正 commit `700b49c59` 是 c01e74c31 的祖先，c01e74c31 的 `tool/grep.rs:13`、`:109` 仍有 `escape_literal_braces`，rc.3 的實測適用 rc.6；`acc_stale` 為 fresh。
- #1～#3 ⏭ 都是 swe 過程性條件（cargo check、已 commit、已寫合併單），不是功能未實作：部署版能成功建置執行；qa 以 git 查證修正 commit 與合併單都存在，可以接受。
- qa 疑點：PR #402 另加的「非 UTF-8 檔略過」邏輯沒有進入部署，而且設計與 Claude Code 不一致，已在 OMMD-UTF8-ERROR 判 FAIL → Redo（84a8cd3d1）一併處理，不在本單範圍。
ACCEPTANCE PASS

## PM 判定（2026-12-23，v0.9.0-rc.9，b192613bb）

- 依據：rc.9 回歸報告 `oh-my-moda/docs/bootstrap/regress-b192613bb.md`（執行檔 sha256 開頭 0e633a9f2dca，與部署檔相同），核心條件 #4（字面 `Ultrareview {` 不再產生 regex 錯誤）PASS。
- #1～#3 SKIP 是當初實作過程的條件（編譯、提交、合併單），不是產品行為，沿用前次認定，不影響判定。

ACCEPTANCE PASS
