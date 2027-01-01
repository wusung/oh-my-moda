**Task ID:** SA-416
**PR:** #1209 https://github.com/wusung/oh-my-moda/pull/1209
**分支：** SA-416-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775
**Head：** cbc4c18e71a157eedeebb8172c2d1384d3bd843d
**標題：** SA-416: MCP 工具標明須人核准時一律詢問（REQ-402，修正 merge-guard 衝突與 handoff 異動）
**開立：** task_pr.py 2027-01-01 20:03:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-416
**分支:** SA-416-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-416-swe-20262775
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-416-verify-fail.md
**原 PR:** #1209（同一張 PR 更新，重新 review）

## 目的（REQ-402）
MCP 工具定義的 `_meta["anthropic/requiresUserInteraction"]` 為 true 時，每次呼叫都要由人核准；沒有人可以回答時拒絕。既有 ommd 會照一般規則自動放行，屬部署版現行漏洞。

## 本次修正與原因（merge-guard FAIL 退回）
- `handoff/SA-416-swe-20262775.md`：以 `git checkout a65d154b9c -- handoff/SA-416-swe-20262775.md` 還回 merge-base，移除不該進 task PR 的規則 11 自動交接單；task PR 不再異動 handoff/。
- `docs/notes/swe/SA-416.md`：檔尾補 `## 2027-01-01 swe-20262979` 修正單筆記（結果／根因／教訓）。
- 上述兩項已合為單一 commit `4cc699bf46 SA-416: 移除進 PR 的 handoff 交接單，補修正單筆記`。
- `git merge main` 已將 latest main 合入分支，自動合併、無衝突，HEAD `cbc4c18e71`。
- 本機 `quick_test.py check oh-my-moda-cli`：QUICK PASS local cbc4c18e7（編譯含測試通過）。

## git log --oneline main..HEAD
```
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
- `quick_test.py test oh-my-moda-cli sa416_`：13 項通過
- `quick_test.py test oh-my-moda-cli d440_`：6 項通過
- oh-my-moda-mcp 全部 198 項通過；oh-my-moda-config --lib 1344 項通過；oh-my-moda-agent --lib 1743 項通過
- 每一條「拒絕」都核對 stub 伺服器沒有收到 `tools/call`；每一項都有只差「沒有標記」的對照
- deny 規則、hook deny、plan 模式的拒絕優先維持，不因詢問而變寬
