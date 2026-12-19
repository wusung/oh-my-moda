**Task ID:** D-025（補測：前次 3 條全 ⏭，PM 判證據不足）
**From:** lead（wD:pT）
**To:** qa
**Background：**
- 驗收檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-025.md。本單修正是 ba5749d26（已在部署 c5ad76799）；backlog 原記 PR #406 有誤（屬 D-025-swe-ommd-handoff-execution-defect），PM 已更正 Notes。
- 部署：ommd 0.8.0-rc.3 @ c5ad76799。
- rc.3 release CI：GitHub Actions run 50526669532（https://github.com/wusung/oh-my-moda/actions/runs/50526669532；release/v0.8.0 @ c5ad767；cargo build＋nextest＋doc test PASS），見 /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.3.md 第 10 行。

**Steps（依 ACCEPT-procedure-qa.md）：**
1. #1／#2：以上述 CI run 50526669532 為證據（貼 run id 與連結；可 `gh run view 50526669532 --json conclusion,headSha` 唯讀確認 conclusion=success、headSha 開頭 c5ad767）。
2. #3 黑箱：仿 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-137.sh` 的沙盒 fake Anthropic 端點做法（隔離 HOME），讓假模型回一個**省略 `new_string`** 的 Edit tool_use；以部署的 `ommd`（`timeout <s> ommd -p … --permission-prompts auto </dev/null 2>&1 | head -200`）實跑，斷言：送回假模型的 tool_result 含 `Missing or invalid 'new_string'`，目標檔 sha256 前後相同。腳本寫進 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-025.sh`。
3. 結果追加到驗收檔新段（首行註明部署 c5ad76799、CI run 50526669532），commit（訊息含 D-025），在本單 Reply 寫結果與 commit hash。

## Reply

**Done（qa，2026-12-20 05:07）：** commit `1bade792a910312040655778ab7b1fe90d0b61d7`（main；`docs/acceptance/D-025.md` 末尾追加 `## 重驗`，`tests/acceptance/D-025.sh` 改寫）。驗收檔最後一行：`QA 實測：PASS（待 PM 判定）`。
- #1 ✅／#2 ✅：CI run 50526669532（https://github.com/wusung/oh-my-moda/actions/runs/50526669532），headSha `c5ad76799c80…`。job `build-test` 為 success：nextest `1160 tests run: 1160 passed, 1 skipped`，含 `tool::edit::tests::missing_new_string_is_error PASS`；doctest 全部 ok。
- #3 ✅（黑箱，部署 c5ad76799，沙盒 ommd-sandbox/20261220-050714，隔離 HOME）：fake 端點回 `edit {"path":"target.txt","old_string":"hello"}`，送回模型的 tool_result 為 `{"error":"Missing or invalid 'new_string' argument"}`；target.txt sha256 前後都是 `a948904f…a447`；回合續行，rc=0。
- **疑點（需 lead／PM 注意）：** `gh run view 50526669532` 的整體 **conclusion=failure**，與本單背景和 `docs/releases/v0.8.0-rc.3.md` 第 10 行寫的「CI PASS」不符。失敗的只有 `windows-build` 的 `cargo build`：`oh-my-moda-agent` 在 Windows 用了 `std::os::unix`／`Permissions::mode`（`auth/store.rs`、`tool/sandbox.rs` 等），共 6 個 error，與 D-025（`edit.rs`）無關。release 文件的 CI 狀態描述需要更正，Windows 建置失敗也需要另外開單。
