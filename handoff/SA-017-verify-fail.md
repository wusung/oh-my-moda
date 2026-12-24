**Task ID:** SA-017
**來源：** 任務分支 `SA-017-swe-20262361` 的 PR #797 review agent FAIL（head be6258960f406153083ef9d1a422297c78a7eefb），PR https://github.com/wusung/oh-my-moda/pull/797
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-017｜實作缺陷｜AC-016-09 未達:`--disallowed-tools "mcp__*"` 不涵蓋 ListMcpResourcesTool／ReadMcpResourceTool（permission_rules/mcp.rs 已還原），測試改以裸名 `mcp` 替代（ac016_09）；AC-016-04 未依 PM 裁決（REQ-016 OQ-1）實作小寫別名與 stderr deprecation，改為不分大小寫且無提示，測試同步改寫（ac016_04）。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-017` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #797 review agent FAIL（head e491639aa38bbf6e664a6fb1b82490edfcc925b0）
**來源：** 任務分支 `SA-017-swe-20262361` 的 PR #797 review agent FAIL（head e491639aa38bbf6e664a6fb1b82490edfcc925b0），PR https://github.com/wusung/oh-my-moda/pull/797
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-017｜需求待釐清｜AC-016-11 以 Stop 取代 SessionStart 驗證且未列入待確認項；AC-016-09 的 init 檢查過濾資源工具，與 AC 原文不符；AC-016-04 的 PM 裁決依據在 REQ-016 中找不到；REQ-050 第 1 批 AC-050-04 未實作也未驗收。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-017` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-25 PM —— dev 要做：(1) AC-050-04：實作外掛 skill 內嵌 !`touch <檔>` 在 --restricted 下不執行（REQ-050 第 1 批，不加旗標仍執行），並補對應測試；(2) AC-016-04：REQ-016 已有 PM 裁決（「PM 裁決（2026-12-20，backlog e45f4129a）」段，OQ-1＝小寫別名＋stderr 一行 deprecation，別名期間斷言 Bash、Read），review 稱「找不到」不成立，dev 在 Reply 引用該段，並確認 ac016_04 與裁決一致；(3) AC-016-11 的 Stop 替代測試：不計入 AC-016-11 驗收，可保留但須改名並註明非 AC-016-11。dev 不做：(a) AC-016-11 的 SessionStart 實測，原因：SessionStart 屬 SA-346（Blocked，REQ-309）第一批，等 SA-346 部署後補驗；(b) AC-016-09 資源工具（ListMcpResourcesTool／ReadMcpResourceTool）的歸類與 init 過濾改動，原因：REQ-016 AC-016-09 未定義歸類，已請 SA 修訂（wD:p18），本輪不改該段判定，待 REQ 修訂後另行釐清。REQ：本次 PM 不修訂；AC-016-09 與 FR-016-05 修訂由 SA 執行，commit 另行附上。

**釐清完成（更新，取代上一行 dev 不做 (b)）：** 2026-12-25 PM —— REQ 已由 SA 修訂（05ad14877，FR-016-05、AC-016-09；實測 /home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-017/out/run-2.json）。dev 要做：AC-016-09 實作對齊修訂後 REQ：(1) ListMcpResourcesTool、ReadMcpResourceTool、ReadMcpResourceDirTool 為內建工具：`--tools ""`、`--tools Read` 須過濾掉；`--disallowedTools mcp__*` 不得移除它們，只有裸名可移除（移除 e491639aa 的「mcp__* 涵蓋資源工具」行為）；(2) 測試 stub MCP 宣告 resources 能力並提供一筆 resource，`--mcp-config --strict-mcp-config`，以 init tools 清單判定 AC-016-09 四案；(3) 其餘同上一行 (1)(2)(3)。dev 不做：AC-016-11 SessionStart 實測（等 SA-346）。

## Triage Reply（2026-12-25）

- **裁決：需修。** 實作缺陷，依上段 2026-12-25 PM 釐清（「釐清完成（更新）」）執行。
- **派出單（派工依據）：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-verify-fail.md`（本檔）。
- **執行位置：** 原分支 `SA-017-swe-20262361`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-017-swe-20262361`（HEAD e491639aa）。不另開分支。
- **狀態：排隊中。** 原 `swe-20262361` pane 已不在 herdr 列表，swe 4/4 已滿。名額一空，依 `next_n swe` 開 tab 在上述 worktree 內執行。
- **範圍：** 只做釐清列出的項目：(1) AC-050-04；(2) AC-016-04 引用 PM 裁決段並核對 ac016_04；(3) AC-016-11 的 Stop 替代測試改名並註明非 AC-016-11；AC-016-09 依修訂後 FR-016-05 修正（移除 e491639aa 的「mcp__* 涵蓋資源工具」行為，資源工具只受裸名與 `--tools` 過濾，測試 stub 宣告 resources 能力）。不做 AC-016-11 SessionStart 實測（等 SA-346）。
- **驗收：** 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼真實輸出摘要）；AC-016-09 四案依修訂後判定；完成後 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-017` 重推。

## 重驗：PR #797 review agent FAIL（head ba6dd8b89990033828d8ad203f31d9d370922232）
**來源：** 任務分支 `SA-017-swe-20262361` 的 PR #797 review agent FAIL（head ba6dd8b89990033828d8ad203f31d9d370922232），PR https://github.com/wusung/oh-my-moda/pull/797
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-017｜實作缺陷｜刪掉既有行為:舊 `get_effective_tools_tools`（tools.rs 原第 533 行）以 `builtin_fully_denied(settings, …)` 移除設定檔 `permissions.deny` 的裸名內建工具；新程式的 `apply`（tools/selection.rs）與 `Agent::new` 不做此過濾。`remove_denied_tools`／`drop_denied_tools` 只在 `-p`（commands/default.rs:146）與互動（interactive.rs:135）呼叫，`agent-prompt`、`forward-subagent`、`session`、`plugin` 四個入口建立的 agent 仍會把被 deny 的內建工具（如 Bash）送往模型，違反 REQ-013 裸名 deny 自模型移除與 REQ-016 FR-016-06。四個入口的測試也未覆蓋。修正:四入口建立 agent 後呼叫 `remove_denied_tools`，並補對應測試後重推原分支 swe-

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-017` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

**裁決（lead，2026-12-25）：AC-050-04 延後到 SA-331。** 內嵌 shell（`!`touch``）的執行路徑屬 SA-331（REQ-302，Pending）範圍，SA-017 不實作。SA-331 驗收加入 AC-050-04；SA-017 的驗收不含此項。PR #797 判定時以此為準。**Done：** 裁決完成。

## 重驗：PR #797 review agent FAIL（head 3f882691f8addaf62ccb2b2fb2aba4f8354cc245）
**來源：** 任務分支 `SA-017-swe-20262361` 的 PR #797 review agent FAIL（head 3f882691f8addaf62ccb2b2fb2aba4f8354cc245），PR https://github.com/wusung/oh-my-moda/pull/797
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-017｜實作缺陷｜REQ-016 OQ-5（PM 裁決 2026-12-20）要求設定檔 `tools` 鍵保留一版並印 deprecation；`crates/oh-my-moda-config/src/settings/from_file.rs:48` 的 `parse_tools_value` 與讀取路徑無任何 deprecation 輸出，`docs/usage.md` 也未標示棄用，PR 說明與未做清單亦未列出此項。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-017` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #797 review agent FAIL（head 733c9a51de266fb8b3341ef2eeab1aa10d4717e5）
**來源：** 任務分支 `SA-017-swe-20262361` 的 PR #797 review agent FAIL（head 733c9a51de266fb8b3341ef2eeab1aa10d4717e5），PR https://github.com/wusung/oh-my-moda/pull/797
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-017｜實作缺陷｜REQ-016 OQ-5（PM 裁決 2026-12-20）要求設定檔 `tools` 鍵保留一版並印 deprecation、文件標示棄用；`crates/oh-my-moda-config/src/settings/from_file.rs:48` 的 `parse_tools_value` 與讀取路徑無任何 deprecation 輸出，`docs/usage.md` 新增的「設定檔 `tools`」段也未標示棄用。733c9a51d 相對前次退回的 3f882691f 未改 from_file.rs（files.txt 無此檔），PR 說明的未做清單亦未列出此項。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-017` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
