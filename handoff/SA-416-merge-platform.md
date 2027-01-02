**Task ID:** SA-416
**PR:** #1209 https://github.com/wusung/oh-my-moda/pull/1209
**分支：** SA-416-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775
**Head：** f31305287506a9895468f002e68d1f17b85bfafc
**標題：** MCP 工具標明須人核准時一律詢問（REQ-402，修正 merge-guard 衝突與 handoff 異動）
**開立：** task_pr.py 2027-01-02 00:16:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-416
**分支:** SA-416-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-416-verify-fail.md
**原 PR:** #1209（同一張 PR 更新，重新 review）

## 目的（REQ-402）
MCP 工具定義的 `_meta["anthropic/requiresUserInteraction"]` 為 true 時，每次呼叫都要由人核准；沒有人可以回答時拒絕。既有 ommd 會照一般規則自動放行，屬部署版現行漏洞。

## 本次修正與原因（merge-guard FAIL 退回，衝突解決後重推）
- `git merge main` 已將 latest main（71b6bc25c9 及之後）合入分支，自動合併，HEAD `f313052875`，無衝突。
- `oh-my-moda/crates/oh-my-moda-cli/tests/fixtures/sa305_mcp_server.py`：解決與 main 的 `STUB_REPLY` / `STUB_MARK_AFTER` 合併衝突，保留 SA-416 測試桩的 `STUB_MARK_AFTER` 與 main 的 `STUB_REPLY` 並存。
- `docs/notes/swe/SA-416.md`：檔尾補 `## 2027-01-01 swe-20263002` 修正筆記（結果／根因／教訓，引用 SA-416-verify-fail.md 原文）。
- task PR 不再異動 handoff/（此前已以 `4cc699bf46` 移除規則 11 自動交接單 `handoff/SA-416-swe-20262775.md`，還回 merge-base）。
- 本機 `quick_test.py check oh-my-moda-cli`：QUICK PASS local f3130528（編譯含測試通過）。
- `quick_test.py test oh-my-moda-cli sa416_`：QUICK PASS，13 項通過（GitHub Actions run 53160058062）。
- `quick_test.py test oh-my-moda-cli d440_`：QUICK PASS，6 項通過（GitHub Actions run 53160468750）。

## git log --oneline main..HEAD
```
f313052875 Merge branch 'main' into SA-416-swe-20262775
7c31ef2914 SA-416: 補 2027-01-01 swe-20263002 修正筆記（main 衝突退回項目、根因、教訓）
d29e492c8b Merge branch 'main' into SA-416-swe-20262775
cbc4c18e71 Merge branch 'main' into SA-416-swe-20262775
4cc699bf46 SA-416: 移除進 PR 的 handoff 交接單，補修正單筆記
01c8ca811c SA-416: 合併 main 並解決衝突（handoff 與 tests/it/main.rs 註冊模組）
1c8991123f SA-416: 回報放行完成，PR #1209 已開，等待審查與 CI
91a636b3fb Merge branch 'TESTLIST-anchors' into SA-416-swe-20262775
d29c4990f5 Merge branch 'main' into SA-416-swe-20262775
94a8281345 Merge branch 'main' into SA-416-swe-20262775
f58f992f9d D-440: 主對話也不提供核准工具
662870fe9e D-440: 補核准工具中途結束的測試
91b5271f84 D-440: 子代理使用核准工具（--permission-prompt-tool）
fdca9998fa SA-416: 失敗紀錄加上子代理收到的工具結果
46d0a8e78a Merge branch 'main' into SA-416-swe-20262775
cc6e12d0f8 SA-416: 子代理測試的假模型讓主對話與子代理走不同腳本
ca1049e55f Merge branch 'main' into SA-416-swe-20262775
031507afbb SA-416: 子代理測試失敗時印出伺服器與模型請求紀錄
086e030dc3 Merge branch 'main' into SA-416-swe-20262775
c9c39c0b49 SA-416: 更新重建連線後的請求順序
326d4dda96 Merge branch 'main' into SA-416-swe-20262775
f57d88988d SA-416: 執行期間加上的標記也擋下未核准的呼叫
c12a237197 SA-416: MCP 工具標明須人核准時一律詢問（判定與詢問）
```

## 驗收條件（REQ-402）
- `cargo-limit.sh check -p oh-my-moda-mcp -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests`：check exit=0
- `module_lint.py`：MODULE-LINT OK
- `quick_test.py test oh-my-moda-cli sa416_`：13 項通過（已 QUICK PASS）
- `quick_test.py test oh-my-moda-cli d440_`：6 項通過（已 QUICK PASS）
- oh-my-moda-mcp 全部 198 項通過；oh-my-moda-config --lib 1344 項通過；oh-my-moda-agent --lib 1743 項通過（由 CI 跑，本機不跑 cargo）
- 每一條「拒絕」都核對 stub 伺服器沒有收到 `tools/call`；每一項都有只差「沒有標記」的對照
- deny 規則、hook deny、plan 模式的拒絕優先維持，不因詢問而變寬

**已合入：** PR #1209 db55f19c1328ea5ae7a72b12630cf4e0fdce041f（pr_merge.py）
