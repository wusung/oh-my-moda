# 驗收回歸 37f7cf48f（/home/ubuntu/.cargo/bin/ommd 0.11.0-rc.1 (oh my jet)（固定副本 sha256 4b326d26f6e7）；2026-12-24 19:46:35；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938）
上一份：oh-my-moda/docs/bootstrap/regress-c840e208b.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（189 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | PASS | 1 | 0 | 0 | 63s | 077cf8127 |
| CC-ALLTOOLS | FAIL | 0 | 3 | 5 | 7s | 023e3f5e3 |
| D-004 | PASS | 3 | 0 | 2 | 6s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 70s | 077cf8127 |
| D-008 | PASS | 4 | 0 | 0 | 7s | 077cf8127 |
| D-009 | FAIL | 3 | 1 | 2 | 11s | 077cf8127 |
| D-017 | PASS | 5 | 0 | 2 | 12s | 077cf8127 |
| D-018 | PASS | 5 | 0 | 1 | 8s | d09364d19 |
| D-019 | PASS | 3 | 0 | 9 | 2s | 077cf8127 |
| D-020 | FAIL | 6 | 1 | 0 | 14s | 1862089ca |
| D-021 | PASS | 4 | 0 | 1 | 7s | 077cf8127 |
| D-022 | PASS | 7 | 0 | 0 | 7s | 92be55764 |
| D-023 | FAIL | 16 | 1 | 0 | 77s | b4cede656 |
| D-025 | PASS | 1 | 0 | 2 | 3s | 077cf8127 |
| D-026 | PASS | 3 | 0 | 3 | 7s | 077cf8127 |
| D-027 | PASS | 10 | 0 | 2 | 133s | 077cf8127 |
| D-028 | PASS | 4 | 0 | 5 | 10s | 27c6540ef |
| D-030 | PASS | 5 | 0 | 2 | 20s | 077cf8127 |
| D-031 | PASS | 4 | 0 | 1 | 17s | 077cf8127 |
| D-032 | PASS | 9 | 0 | 1 | 13s | f7329ca4c |
| D-033 | PASS | 3 | 0 | 1 | 47s | 077cf8127 |
| D-034 | PASS | 11 | 0 | 0 | 28s | 077cf8127 |
| D-035 | PASS | 7 | 0 | 0 | 18s | 077cf8127 |
| D-036 | FAIL | 11 | 3 | 1 | 256s | 077cf8127 |
| D-038 | PASS | 10 | 0 | 0 | 17s | 077cf8127 |
| D-039 | PASS | 7 | 0 | 0 | 14s | cd916ffdc |
| D-040 | PASS | 4 | 0 | 1 | 25s | 4ace237c8 |
| D-043 | PASS | 8 | 0 | 0 | 32s | 077cf8127 |
| D-044 | FAIL | 7 | 1 | 0 | 8s | 077cf8127 |
| D-045 | PASS | 7 | 0 | 1 | 8s | 077cf8127 |
| D-048 | PASS | 18 | 0 | 0 | 18s | f0ae01771 |
| D-049 | PASS | 4 | 0 | 0 | 138s | f0ae01771 |
| D-050 | PASS | 7 | 0 | 0 | 11s | f0ae01771 |
| D-051 | PASS | 9 | 0 | 0 | 37s | f0ae01771 |
| D-052 | FAIL | 8 | 1 | 0 | 21s | f0ae01771 |
| D-053 | FAIL | 11 | 2 | 0 | 8s | d09364d19 |
| D-055 | PASS | 4 | 0 | 0 | 4s | f0ae01771 |
| D-056 | PASS | 5 | 0 | 0 | 68s | d09364d19 |
| D-057 | FAIL | 8 | 2 | 0 | 29s | f0ae01771 |
| D-058 | FAIL | 6 | 12 | 0 | 10s | f0ae01771 |
| D-059 | PASS | 3 | 0 | 0 | 6s | a21963c4e |
| D-060 | PASS | 19 | 0 | 0 | 8s | f0ae01771 |
| D-062 | PASS | 7 | 0 | 0 | 4s | 5093a0b7b |
| D-063 | PASS | 5 | 0 | 0 | 10s | f0ae01771 |
| D-064 | PASS | 15 | 0 | 0 | 25s | f0ae01771 |
| D-065 | PASS | 6 | 0 | 1 | 7s | d09364d19 |
| D-066 | PASS | 12 | 0 | 0 | 7s | 162060b06 |
| D-070 | FAIL | 7 | 4 | 0 | 7s | f0ae01771 |
| D-071 | PASS | 11 | 0 | 0 | 17s | f0ae01771 |
| D-076 | PASS | 4 | 0 | 0 | 6s | f0ae01771 |
| D-079 | PASS | 20 | 0 | 0 | 12s | f0ae01771 |
| D-082 | FAIL | 5 | 1 | 0 | 5s | 162060b06 |
| D-083 | PASS | 17 | 0 | 0 | 11s | 1cecfc99c |
| D-085 | PASS | 14 | 0 | 0 | 6s | 1cecfc99c |
| D-086 | PASS | 16 | 0 | 0 | 10s | 1cecfc99c |
| D-088 | PASS | 21 | 0 | 0 | 37s | 1cecfc99c |
| D-092 | PASS | 13 | 0 | 0 | 4s | 1cecfc99c |
| D-094 | FAIL | 16 | 1 | 0 | 4s | 45a23f97c |
| D-095 | FAIL | 31 | 3 | 0 | 8s | 207bbcf86 |
| D-096 | PASS | 13 | 0 | 0 | 4s | 207bbcf86 |
| D-100 | PASS | 22 | 0 | 0 | 31s | 5361829f4 |
| D-122 | PASS | 12 | 0 | 0 | 31s | 1cecfc99c |
| D-123 | PASS | 40 | 0 | 0 | 47s | 162060b06 |
| D-125 | PASS | 24 | 0 | 0 | 12s | 5361829f4 |
| D-128 | PASS | 48 | 0 | 0 | 16s | 1cecfc99c |
| D-137 | PASS | 46 | 0 | 0 | 15s | 207bbcf86 |
| D-159 | FAIL | 3 | 2 | 0 | 10s | 5361829f4 |
| D-160 | PASS | 9 | 0 | 0 | 16s | 5f986d8dc |
| D-164 | FAIL | 40 | 1 | 0 | 14s | 8ea2f0ef0 |
| D-165 | PASS | 36 | 0 | 0 | 5s | a2a866d62 |
| D-180 | FAIL | 40 | 7 | 0 | 79s | 897e591d1 |
| D-189 | PASS | 17 | 0 | 0 | 41s | 1fa2c3396 |
| MAIN-CI-fail-cd682be20296 | PASS | 3 | 0 | 1 | 5s | 1cecfc99c |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 5s | 1cecfc99c |
| REBRAND-oh-my-jet-1 | FAIL | 7 | 1 | 0 | 10s | d09364d19 |
| SA-001 | PASS | 7 | 0 | 0 | 3s | d09364d19 |
| SA-008 | TIMEOUT | 0 | 3 | 0 | 301s | 1cecfc99c |
| SA-011 | PASS | 6 | 0 | 0 | 62s | 1cecfc99c |
| SA-013 | PASS | 6 | 0 | 0 | 3s | 1cecfc99c |
| SA-016 | PASS | 6 | 0 | 0 | 10s | 1cecfc99c |
| SA-018 | PASS | 5 | 0 | 0 | 2s | d09364d19 |
| SA-039 | PASS | 7 | 0 | 0 | 2s | 1cecfc99c |
| SA-043 | PASS | 8 | 0 | 0 | 4s | 1cecfc99c |
| SA-058 | PASS | 5 | 0 | 0 | 2s | 5361829f4 |
| SA-060 | PASS | 31 | 0 | 0 | 62s | 897e591d1 |
| SA-060-swe-ommd-handoff-location-defect | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 D-034）） | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 2s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | FAIL | 0 | 1 | 3 | 242s | 1e1c076a0 |
| SA-061 | PASS | 4 | 0 | 0 | 91s | 1e1c076a0 |
| SA-062 | FAIL | 11 | 1 | 0 | 2s | d09364d19 |
| SA-063 | FAIL | 9 | 2 | 0 | 0s | 1e1c076a0 |
| SA-064 | PASS | 10 | 0 | 1 | 3s | 162060b06 |
| SA-065 | PASS | 4 | 0 | 0 | 1s | 1e1c076a0 |
| SA-066 | FAIL | 8 | 2 | 0 | 4s | d09364d19 |
| SA-067 | FAIL | 4 | 1 | 0 | 3s | 1e1c076a0 |
| SA-073 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-074 | PASS | 3 | 0 | 0 | 29s | 1e1c076a0 |
| SA-076 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-078 | PASS | 4 | 0 | 0 | 4s | d09364d19 |
| SA-079 | PASS | 2 | 0 | 0 | 2s | 1e1c076a0 |
| SA-081 | PASS | 8 | 0 | 0 | 3s | 5361829f4 |
| SA-082 | FAIL | 10 | 1 | 0 | 8s | 5361829f4 |
| SA-083 | FAIL | 6 | 3 | 0 | 6s | f0c9a1edc |
| SA-084 | PASS | 5 | 0 | 0 | 1s | 1e1c076a0 |
| SA-085 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-065，驗收以 SA-065 為準）） | - | - | - | - | - |
| SA-086 | FAIL | 11 | 2 | 0 | 6s | f0c9a1edc |
| SA-087 | FAIL | 7 | 2 | 0 | 1s | 2556cf894 |
| SA-088 | PASS | 12 | 0 | 0 | 2s | 2556cf894 |
| SA-089 | PASS | 20 | 0 | 0 | 7s | f18cb9c21 |
| SA-090 | FAIL | 3 | 1 | 0 | 95s | 1e1c076a0 |
| SA-091 | PASS | 5 | 0 | 0 | 8s | 2556cf894 |
| SA-092 | PASS | 40 | 0 | 0 | 52s | 71d36de8b |
| SA-093 | PASS | 34 | 0 | 0 | 14s | baa22aa1e |
| SA-094 | PASS | 2 | 0 | 6 | 1s | 1e1c076a0 |
| SA-095 | FAIL | 4 | 2 | 0 | 283s | 1e1c076a0 |
| SA-096 | PASS | 10 | 0 | 0 | 52s | 1e1c076a0 |
| SA-097 | PASS | 1 | 0 | 5 | 2s | 2d8dc4be6 |
| SA-098 | PASS | 1 | 0 | 6 | 1s | 2d8dc4be6 |
| SA-099 | PASS | 4 | 0 | 1 | 3s | 2d8dc4be6 |
| SA-100 | PASS | 11 | 0 | 0 | 43s | cc8abc6cf |
| SA-101 | PASS | 5 | 0 | 0 | 7s | 2d8dc4be6 |
| SA-102 | PASS | 6 | 0 | 1 | 4s | d09364d19 |
| SA-103 | FAIL | 4 | 2 | 0 | 162s | 2d8dc4be6 |
| SA-104 | PASS | 8 | 0 | 0 | 19s | 2d8dc4be6 |
| SA-105 | PASS | 9 | 0 | 0 | 2s | 2d8dc4be6 |
| SA-107 | PASS | 2 | 0 | 2 | 1s | 27c6540ef |
| SA-110 | PASS | 13 | 0 | 1 | 42s | 2d8dc4be6 |
| SA-111 | PASS | 9 | 0 | 0 | 210s | 00ce63d8b |
| SA-113 | PASS | 11 | 0 | 0 | 1s | 2d8dc4be6 |
| SA-117 | PASS | 14 | 0 | 0 | 2s | d09364d19 |
| SA-118 | FAIL | 15 | 7 | 0 | 56s | 341e47786 |
| SA-121 | PASS | 6 | 0 | 0 | 31s | 2d8dc4be6 |
| SA-124 | PASS | 6 | 0 | 0 | 1s | 2d8dc4be6 |
| SA-130 | PASS | 6 | 0 | 0 | 31s | 2d8dc4be6 |
| SA-131 | PASS | 6 | 0 | 1 | 16s | d09364d19 |
| SA-133 | PASS | 8 | 0 | 0 | 8s | 162060b06 |
| SA-134 | FAIL | 11 | 3 | 0 | 21s | 2d8dc4be6 |
| SA-137 | PASS | 6 | 0 | 0 | 9s | 2d8dc4be6 |
| SA-142 | PASS | 8 | 0 | 0 | 1s | b7514cb36 |
| SA-153 | PASS | 36 | 0 | 1 | 4s | 162060b06 |
| SA-172 | PASS | 20 | 0 | 0 | 4s | 8ea2f0ef0 |
| SA-173 | FAIL | 64 | 11 | 1 | 33s | f0c9a1edc |
| SA-175 | PASS | 43 | 0 | 1 | 6s | 8ea2f0ef0 |
| SA-176 | PASS | 16 | 0 | 0 | 26s | 21837f2a9 |
| SA-180 | FAIL | 2 | 12 | 0 | 240s | b7514cb36 |
| SA-196 | PASS | 21 | 0 | 0 | 145s | b7514cb36 |
| SA-197 | PASS | 16 | 0 | 1 | 11s | 21837f2a9 |
| SA-200 | FAIL | 16 | 1 | 0 | 74s | b4cede656 |
| SA-201 | FAIL | 12 | 4 | 0 | 24s | b7514cb36 |
| SA-202 | PASS | 12 | 0 | 2 | 10s | b7514cb36 |
| SA-203 | FAIL | 25 | 2 | 0 | 82s | b68c565e0 |
| SA-204 | SKIP（.regress-skip：任務作廢（backlog SA-204 列）） | - | - | - | - | - |
| SA-205 | PASS | 2 | 0 | 1 | 7s | b7514cb36 |
| SA-206 | PASS | 2 | 0 | 2 | 2s | b7514cb36 |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 1s | f752a5856 |
| SA-207 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-103）） | - | - | - | - | - |
| SA-209-swe-ommd-edit-failure-defect | FAIL | 4 | 8 | 1 | 4s | 162060b06 |
| SA-210 | FAIL | 16 | 1 | 1 | 32s | b68c565e0 |
| SA-210-turn | PASS | 31 | 0 | 0 | 69s | f0c9a1edc |
| SA-211 | PASS | 4 | 0 | 0 | 2s | b7514cb36 |
| SA-212 | PASS | 6 | 0 | 0 | 2s | b7514cb36 |
| SA-213 | PASS | 1 | 0 | 10 | 23s | b7514cb36 |
| SA-214 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-197，驗收以 SA-197 為準）） | - | - | - | - | - |
| SA-215 | PASS | 7 | 0 | 0 | 3s | 5a4ba6f68 |
| SA-216 | PASS | 5 | 0 | 0 | 126s | b7514cb36 |
| SA-217 | PASS | 8 | 0 | 1 | 3s | 2556cf894 |
| SA-220 | FAIL | 1 | 8 | 0 | 8s | b7514cb36 |
| SA-221 | PASS | 9 | 0 | 0 | 41s | b7514cb36 |
| SA-238 | PASS | 11 | 0 | 0 | 6s | f0c9a1edc |
| SA-240 | SKIP（.regress-skip：任務 Rejected（冒用品牌，不實作）） | - | - | - | - | - |
| SA-242 | PASS | 9 | 0 | 0 | 4s | 897e591d1 |
| SA-245 | PASS | 0 | 0 | 2 | 2s | b383e1d99 |
| SA-248 | PASS | 0 | 0 | 3 | 2s | f752a5856 |
| SA-249 | PASS | 8 | 0 | 0 | 3s | b383e1d99 |
| SA-250 | PASS | 8 | 0 | 0 | 9s | 0bc245694 |
| SA-251 | PASS | 3 | 0 | 0 | 16s | b383e1d99 |
| SA-252 | PASS | 4 | 0 | 0 | 3s | 162060b06 |
| SA-253 | PASS | 17 | 0 | 1 | 12s | d09364d19 |
| SA-254 | FAIL | 17 | 1 | 0 | 5s | b383e1d99 |
| SA-255 | FAIL | 8 | 1 | 0 | 13s | b68c565e0 |
| SA-258 | PASS | 0 | 0 | 2 | 2s | 33f0a0b53 |
| SA-261 | PASS | 9 | 0 | 0 | 9s | b383e1d99 |
| SA-267 | PASS | 9 | 0 | 0 | 20s | b383e1d99 |
| SA-271 | FAIL | 0 | 2 | 0 | 63s | b383e1d99 |
| SA-272 | PASS | 6 | 0 | 1 | 8s | b383e1d99 |
| SA-273 | PASS | 11 | 0 | 0 | 2s | b383e1d99 |
| SA-294 | PASS | 12 | 0 | 0 | 47s | b383e1d99 |
| SA-305 | SKIP（.regress-skip：真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）） | - | - | - | - | - |
| SEC-ommd-env | PASS | 6 | 0 | 0 | 64s | 023e3f5e3 |

## 失敗明細
### CC-ALLTOOLS（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-CC-ALLTOOLS-3142477；0.11.0-rc.1 (oh my jet)
FAIL 2 --tools 'Bogus'：結束碼=2、init tools=None、送模型的工具=None、錯誤輸出=["error: invalid value 'Bogus' for '--tools <TOOLS>': unknown tool 'Bogus'; valid tools: bash, read, write, edit, glob, grep, webfetch, enter_plan_mode, exit_plan_mode, agent, memory, mcp, create_subagent, get_subagent, list_subagents, terminate_subagent, skill"]（應為 0、[]、[]、沒有）
FAIL 1 --tools ''：結束碼=2、init tools=None、送模型的工具=None、錯誤輸出=["error: invalid value '' for '--tools <TOOLS>': --tools requires at least one tool name"]（應為 0、[]、[]、沒有）
FAIL 3 --tools 'Read,Bogus'：結束碼=2、init tools=None、送模型的工具=None、錯誤輸出=["error: invalid value 'Read,Bogus' for '--tools <TOOLS>': unknown tool 'Bogus'; valid tools: bash, read, write, edit, glob, grep, webfetch, enter_plan_mode, exit_plan_mode, agent, memory, mcp, create_subagent, get_subagent, list_subagents, terminate_subagent, skill"]（應為 0、['read']、['read']、沒有）
SKIP 4 AC-250-R01 總表列齊 9 種內建工具（讀 REQ-250，見驗收檔）
SKIP 5 AC-250-R02 每個缺口都有 FR 與 AC（讀 REQ-250，見驗收檔）
SKIP 6 AC-250-R03 預設註冊的工具（見驗收檔）
SKIP 7 AC-250-R05 互動模式與 -p 一致（見驗收檔）
SKIP 8 AC-250-R06 六件套行為對齊（見驗收檔）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-CC-ALLTOOLS-3142477
```
（CC-ALLTOOLS 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 29 行），只標 Redo，不擋正式版）
### D-009（FAIL，exit 1）
```
    [deny] stub 收到 tool_result 原文：「{"status":0,"stderr":"","stdout":"hello-from-check\n"} 」
    [deny] stream-json tool_result 原文：「{"status":0,"stderr":"","stdout":"hello-from-check\n"} 」
      stderr| ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
FAIL 4 deny 路徑工具竟被執行：「{"status":0,"stderr":"","stdout":"hello-from-check\n"} 」
INFO 4b deny 原文未見 per-call approval required
== 5 --permission-prompts auto
    [auto] rc=0 tool_use=bash 分類器請求=0
    [auto] stub 收到 tool_result 原文：「{"status":0,"stderr":"","stdout":"hello-from-check\n"} 」
    [auto] stream-json tool_result 原文：「{"status":0,"stderr":"","stdout":"hello-from-check\n"} 」
      stderr| ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
      stderr| ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; Bash has NO sandbox unless sandbox.enabled is true. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; after entering a worktree (--worktree or EnterWorktree), Write and Edit also cannot write into the main working tree, but Bash can; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
PASS 5 auto 放行（tool_result 含 hello-from-check），stdout/stderr/tool_result 皆無 Manual 模式說詞
INFO D-070 auto 路徑分類器請求 0 次（D-070 已知干擾，不判）
== 對照：-p 不帶 --permission-prompts
    [default] rc=0 tool_use=bash 分類器請求=0
    [default] stub 收到 tool_result 原文：「{"status":0,"stderr":"","stdout":"hello-from-check\n"} 」
    [default] stream-json tool_result 原文：「{"status":0,"stderr":"","stdout":"hello-from-check\n"} 」
INFO C -p 預設：Manual 說詞=無；per-call=無
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
=== 結束（fail=1；輸出 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/D-009-home/run-cZNAyu/out）===
```
### D-020（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-020-3218530；0.11.0-rc.1 (oh my jet)
INFO 3a （D-167，不計分）成立=False；非 TTY -p \xff\xfe\xe4\xb8\xad、stdin=空 → rc=101、送出請求 0 則；stderr：thread 'main' (3219021) panicked at /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/env.rs:877:51: called `Result::unwrap()` on an `Err` value: "\xFF\xFE中" note: run with `RUST_BACKTRACE=1` environment va
INFO 3b （D-167，不計分）成立=False；非 TTY -p、stdin=514120e4b80a → rc=2、送出請求 0 則；stderr：ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)
PASS 3c 非 TTY --interactive、stdin=e4b80a51412d4e4558540a → rc=1、送出請求 0 則；stderr：Error reading input: stream did not contain valid UTF-8
PASS 2a 啟動前 IUTF8=False，出現提示後 IUTF8=True
PASS 3d 對照：同一路徑輸入合法 UTF-8 → rc=0、stub 收到='QA 中文'
PASS 1c issue #3 原步驟（啟動時無 IUTF8，輸入「中」、退格、再輸入 QA-BS）→ stub 收到='QA-BS'、rc=0
PASS 1b 輸入 e4b8ad7f0a（當下 IUTF8=False）→ 工作階段存活=True、有警告=False（不計分）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-bs'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
FAIL 1a 輸入 e4b80a（當下 IUTF8=True）→ 工作階段存活=True、有警告=False（必須有）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-raw'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 2b tcsetattr 注入失敗（['3221450 ioctl(0, TCSETS2, {c_iflag=ICRNL|IXON|IUTF8, c_oflag=NL0|CR0|TAB0|BS0|VT0|FF0|OPOST|ONLCR, c_cflag=B38400|CS8|）→ IUTF8=False，仍可輸入，stub 收到='QA-INJ'、rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-020-3218530
```
### D-023（FAIL，exit 1）
```
  |   ⎿  QA-P2
  | ● Bash(echo QA-P3)
  |   ⎿  QA-P3
  | ● STUB-DONE
  | ✻ Assembled for 0s · done 6:23 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Routed for 0s · done 6:24 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Charted for 0s · done 6:24 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Boosted for 0s · done 6:24 PM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-023-3232565/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-023-3232565
```
### D-036（FAIL，exit 1）
```
FAIL 1b server 未收到 tools/call 或 resources/read：RX {"id":1,"jsonrpc":"2.0","method":"initialize","params":{"capabilities":{},"clientInfo":{"name":"ommd","version":"0.1.
RX {"jsonrpc":"2.0","method":"notifications/initialized"}
RX {"id":2,"jsonrpc":"2.0","method":"tools/list","params":{}}
RX {"id":3,"jsonrpc":"2.0","method":"resources/list","params":{}}
RX {"id":4,"jsonrpc":"2.0","method":"tools/call","params":{"arguments":{"text":"one"},"name":"echo"}}
PASS 1b-list server 收到 tools/list
FAIL 1e lz spawn=1 tools/call=0；spawn 次數=1、tools/call 次數=1、lz 啟動=是
FAIL 2 echo=1 res=0 boom(is_error true)=0 清單（ListMcpResourcesTool 列出 res://d036（server t））=1
{"message":{"content":[{"content":"{\"resources\":[{\"name\":\"d036\",\"server\":\"t\",\"uri\":\"res://d036\"}]}","is_error":false,"tool_use_id":"call-03f30dfa-123c-4482-91fc-4338c1d6d825","type":"tool_result"}],"role":"user"},"session_id":"7d61089e-7852-48ce-8d86-b4c31a31c944","type":"user"}
{"message":{"content":[{"content":"{\"content\":[{\"text\":\"ECHO-D036:one\",\"type\":\"text\"}]}","is_error":false,"tool_use_id":"call-8f15491d-ce18-4e8c-9afd-f428a36c63a2","type":"tool_result"}],"role":"user"},"session_id":"7d61089e-7852-48ce-8d86-b4c31a31c944","type":"user"}
PASS 1d 輸出無 server stderr；Run A（linger）與 Run B（linger＋slow 執行中，SLOW-START×1）ommd 結束 2 秒後 pgrep -af srv.py 皆無
PASS 1c 「MCP server 't' timed out after 3000 ms waiting for 'tools/call' (override with MCP_TOOL_TIMEOUT in milliseconds)」；「ommd: MCP server 'h' failed to start: MCP server 'h' timed out after 3000 ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)」
PASS 3 url-only server u：「ommd: MCP server 'u' failed to start: MCP server 'u' is configured with url 'http://127.0.0.1:9/mcp': HTTP MCP transport not yet supported (only stdio 'command' servers work in this build)」
SKIP 4 原始碼證據，未黑箱：rg -n '#\[tokio::test\]' crates/oh-my-moda-mcp/tests/stdio_client_test.rs
PASS 5 回覆含 ECHO-D036:hi，server 收到 tools/call echo（第 1 次嘗試）
PASS 1d-p stub：slow 執行中（SLOW-START）、server 忽略 SIGTERM；ommd -p 4.562s 結束（result=success），2 秒後 pgrep 無 server
PASS 1d-TERM slow 執行中對 ommd(pid 3615614) 送 SIGTERM，ommd 結束（rc=1），2 秒後 server pid 3615840 不存在
PASS 1d-INT slow 執行中對 ommd(pid 3621204) 送 SIGINT，ommd 結束（rc=1），2 秒後 server pid 3621308 不存在
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh: line 202: 3625055 Hangup                     MCP_TOOL_TIMEOUT=60000 "${STUBENV[@]}" python3 -I -c 'import os,signal,sys; signal.signal(signal.SIGINT, signal.SIG_DFL); os.execvp(sys.argv[1], sys.argv[1:])' timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/s$SIG.json" "D-036 stub run" < /dev/null > "$W/s$SIG.out" 2>&1
PASS 1d-HUP slow 執行中對 ommd(pid 3625391) 送 SIGHUP，ommd 結束（rc=129），2 秒後 server pid 3625463 不存在
```
### D-044（FAIL，exit 1）
```
  stub=http://127.0.0.1:38281；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/D-044-home；0.11.0-rc.1 (oh my jet)
PASS 1 字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=["Trusted repo: github.com/acme"]、soft_deny=["Never push to main"]
PASS 1b 啟動（-p）無 autoMode/invalid type/AutoModeRule 警告
PASS 2 舊格式讀入無警告並轉字串：allow=["bash:ls: list files（tool=bash, pattern=ls *）"] hard_deny=["no-rmrf（tool=bash）"]
  #3 auto-mode config stderr：<空>；-p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3 壞元素 42 只略過：allow=["bash:ls（tool=bash, pattern=ls *）","Read files"] soft_deny=["Keep me"]；警告 1 筆：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3b 負向對照 autoMode="oops" → -p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/D-044-home/.ommd/settings.json：autoMode：必須是 JSON 物件，已略過
PASS 4 defaults 四分類皆字串陣列（共 5 條）；--label rm 剩 2 條且皆含 rm；config 舊格式輸入輸出為字串：["x（tool=read）"]
PASS 5 critique 請求內含字串規則 "soft_deny": ["D044-UNIQUE-SOFTDENY-RULE"]，輸出 D044-CRITIQUE-OK
  #6 分類器請求 1 次；含使用者規則的分類器請求 0 次；任何請求含規則 0 次；輸出：ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
FAIL 6 auto mode 分類器被呼叫 1 次，但請求不含任何使用者 autoMode 規則（規則在執行期不生效）
```
（D-044 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### D-052（FAIL，exit 1）
```
  stub=http://127.0.0.1:33627；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/D-052-home-3762774；0.11.0-rc.1 (oh my jet)
PASS 1 mcp add（local）寫入 ~/.ommd.json projects.<cwd>.mcpServers.loc；-p session 呼叫成功：{"content":[{"text":"D052-ECHO-loc:loc","type":"text"}]}
PASS 2 enabledMcpjsonServers=[ok]：ok 載入、pend 未啟動；stderr 提示 1 行「[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：pend；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.j」；未詢問；.mcp.json 未改｜pend tr：No such tool available: mcp__pend__echo. mcp__pend__echo is disabled for this session, in subagents as well as
PASS 3 enableAllProjectMcpServers=true：a1、a2 都載入（a1=spawned a2=spawned ）
PASS 4 disabledMcpjsonServers=[off]（同時 enableAll＋enabled 列 off）：on 載入、off 未啟動；拒絕寫在使用者層或專案層都有效｜off tr：No such tool available: mcp__off__echo. mcp__off__echo is disabled for this session, in subagents as well as h
FAIL 5 互動：詢問='a-yes','b-no','a-yes','b-no'（asked=2）~/.ommd.json [enabled,disabled]=[["a-yes"],["b-no"]] 專案內檔案 未改 互動後 ay=spawned bn=none ；-p ay=spawned bn=none  提示=0｜pty 尾段：───────────────────────────────────────────────────────────────────────────────────────────────────────────────  ⏸ manual mode on (shift+tab to cycle)878Goodbye! 7878^C 
PASS 6 strict：只 sflag 啟動（sloc=none sproj=none sflag=spawned ）；非 strict＋--mcp-config：sloc、sproj、sflag 皆載入
PASS 7 前提 dloc／duser 已寫入 local／user 設定（object/object）；deniedMcpServers 擋下 local dloc、project dproj、user duser（皆未啟動），good 載入｜dproj tr：No such tool available: mcp__dproj__echo. mcp__dproj__echo is disabled for this session, in subagents as well 
PASS 8 dup（user/local/project 三處）→ 只啟動 local 定義；dup2（user/project）→ 只啟動 project 定義
PASS 9 mcp add --scope user 寫入 ~/.claude.json；-p session 載入 usr：{"content":[{"text":"D052-ECHO-usr:usr","type":"text"}]}
```
### D-053（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-79174f3t/ommd；0.11.0-rc.1 (oh my jet)
  HOME=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/D-053-home-3774382；0.11.0-rc.1 (oh my jet)
PASS 1 add --scope local／預設 → ~/.ommd.json projects[cwd].mcpServers.{loc1,loc2}（keepMe 保留=["echo","echo",1]，perm=600）；./.mcp.json 不存在；~/.claude.json 不存在；list：loc1 local stdio ✓ echo loc2 local stdio ✓ echo 
PASS 2 啟動時核准 prj1（prj1 project stdio ✓ echo ）；reset「已重設此專案內 1 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/」後 list：loc1 local stdio ✓ echo ｜loc2 local stdio ✓ echo ｜prj1 project stdio ⏸ Pending approval echo ；local 條目不變
PASS 3 add --transport http 寫入 {"type":"http","transport":null}；手寫 {type:http}→list=http get=http；舊 {transport:sse}→list=sse get=sse
PASS 4 --no-browser：印授權 URL、xdg-open 呼叫 0 次；未帶：xdg-open 呼叫 1 次，參數＝授權 URL（已嘗試以瀏覽器開啟授權 URL；完成授權後將重新導向的完整 URL 貼回這裡。…）
PASS 5 stub GET：GET /.well-known/oauth-authorization-server/as1 GET /.well-known/oauth-protected-resource/mcp-ok ；授權 URL 取自 authorization_endpoint：http://127.0.0.1:39893/as1/D053-DISCOVERED-authorize；404 伺服器退回 http://127.0.0.1:39893/mcp-404/oauth/authorize，stderr「OAuth metadata discovery 失敗（授權伺服器沒有提供 RFC 8414 metadata），改用 http://127.0.0.1:39893/mcp-404/oauth/authorize」
PASS 6 mcp add --transport ws rc=1、add wss:// rc=1，皆未寫入設定（「ommd mcp: 不支援 WebSocket 傳輸（transport='ws', target='ws://127.0.0.1:9/x'）：ommd mcp add 支援的傳輸」）
PASS 6a1 add-json websocket rc=1、設定沒有 bad
FAIL 6a2 訊息缺 unknown "type" 或 "ws"，實際：ommd mcp: invalid transport 'websocket': expected one of stdio, sse, http, ws 
PASS 6b1 add-json ws rc=1、設定沒有 ws1
PASS 6b2 訊息說明不支援 WebSocket：ommd mcp: ommd 尚未支援 WebSocket 傳輸（D-087） 
FAIL 6b3 訊息沒有伺服器名稱 ws1，實際：ommd mcp: ommd 尚未支援 WebSocket 傳輸（D-087） 
PASS 6c stdin 註冊 rc=0；list：piped local stdio ✓ true 
PASS 6d  http：rc=0 設定=有 get 傳輸=http； streamable-http：rc=0 設定=有 get 傳輸=http； sse：rc=0 設定=有 get 傳輸=sse；
INFO user scope：mcp add --scope user 寫入 ~/.claude.json；~/.claude.json 存在；-s 短旗標：MCP server 'u2' 已新增（scope=user, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-
```
（D-053 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 84 行），只標 Redo，不擋正式版）
### D-057（FAIL，exit 1）
```
INFO cc 對照：不帶旗標 → 檔案寫出=否｜tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d057/run-G6UZp5/proj/d057-c.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (」
    [c] rc=0 主請求=2 分類器請求=0 tool_use=write tool_result=「{"success":true} 」
      | D057-DONE
PASS c acceptEdits：cwd 內 Write（write）放行，檔案內容 D057（對照組未寫出）｜tool_result=「{"success":true} 」
== e 互動模式（PTY）--permission-mode plan：狀態行
    [e] 審批提示：「Plan mode: write operatio」（回 n）
    [e] 狀態行：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle)✻ Piloted for 1s · done 6:41 PM
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d057/run-G6UZp5/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d057/run-G6UZp5/proj/d057-e.txt: Plan mode: writ」
    [ec] 審批提示：「Manual mode: per-call approval re
」（回 n）
    [ec] 狀態行：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle)✻ Steered for 1s · done 6:41 PM
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d057/run-G6UZp5/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d057/run-G6UZp5/proj/d057-e.txt: Manual mode: pe」
PASS e1 互動狀態行顯示 plan：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle)✻ Piloted for 1s · done 6:41 PM
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
」（對照不帶旗標：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle)✻ Steered for 1s · done 6:41 PM
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
」）
PASS e2 互動 --permission-mode plan 實際生效：Write 審批理由「Plan mode: write operatio」（不帶旗標為「Manual mode: per-call approval re
」），回 n 後未寫檔；與 -p b1 同為 Plan mode 理由（-p 無法詢問、直接拒絕）｜tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d057/run」
INFO e3 /status 模式列：plan 旗標「/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d057/run-G6UZp5/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；不帶旗標「/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d057/run-G6UZp5/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」
== 疑點觀察（不判）
INFO D-073 -p 的 stderr 印「tool calls denied by default」的案：（a／c 實際已放行）
    [x70] rc=0 主請求=2 分類器請求=0 tool_use=bash tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」
      | D057-DONE
INFO D-070 settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 0 次、Bash 執行=是
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d057/run-G6UZp5/out
```
### D-058（FAIL，exit 1）
```
FAIL 5 permissions.mode="dontAsk" → rc=0、生效模式=bypassPermissions（期望 dontAsk）、警告=無｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
PASS 6 permissions.mode="bypassPermissions" → rc=0、無解析警告、生效模式=bypassPermissions｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
PASS 7 permissions.mode="BypassPermissions" → rc=0、無解析警告、生效模式=bypassPermissions｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
FAIL 8 permissions.mode="AcceptEdits" → rc=0、生效模式=bypassPermissions（期望 acceptEdits）、警告=無｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
FAIL 9 permissions.defaultMode="default" → rc=0、生效模式=bypassPermissions（期望 default）、警告=無｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
FAIL 10 permissions.defaultMode="acceptEdits" → rc=0、生效模式=bypassPermissions（期望 acceptEdits）、警告=無｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
FAIL 11 permissions.defaultMode="plan" → rc=0、生效模式=bypassPermissions（期望 plan）、警告=無｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
FAIL 12 permissions.defaultMode="auto" → rc=0、is_error=false、生效模式=bypassPermissions（期望 auto）、寫檔=無、警告=無｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
FAIL 13 permissions.defaultMode="dontAsk" → rc=0、生效模式=bypassPermissions（期望 dontAsk）、警告=無｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
PASS 14 permissions.defaultMode="bypassPermissions" → rc=0、無解析警告、生效模式=bypassPermissions｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
PASS 15 permissions.defaultMode="BypassPermissions" → rc=0、無解析警告、生效模式=bypassPermissions｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
FAIL 16 permissions.defaultMode="AcceptEdits" → rc=0、生效模式=bypassPermissions（期望 acceptEdits）、警告=無｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
PASS 17 負向對照 mode="bogusMode" → 警告：warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d058/home/.ommd/settings.json：permissions：invalid permission mo；未寫檔｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
  --help： --permission-mode <MODE> Permission mode for the agent: default, acceptEdits, plan, bypassPermissions, dontAsk, auto (Claude Code values; legacy manual/accept accepted). See the PERMISSIONS section below (ommd --help) for the full semantics 
PASS 18 --help --permission-mode 列出 default/acceptEdits/plan/bypassPermissions/dontAsk/auto（camelCase）
INFO init 事件無 permissionMode 欄位（鍵：["claude_code_version","cwd","model","session_id","subtype","tools","type"]）→ 交接單 init 比對不可執行，改以行為證據
INFO 旗標 --permission-mode plan（-p）→ 生效模式=bypassPermissions｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
INFO 旗標 --permission-mode acceptEdits（-p）→ 生效模式=bypassPermissions｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
INFO 旗標 --permission-mode bypassPermissions（-p）→ 生效模式=bypassPermissions｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
INFO 旗標 --permission-mode dontAsk（-p）→ 生效模式=bypassPermissions｜tr=No such tool available: Write. Write is disabled for this session, in subagents as well as here.
```
### D-070（FAIL，exit 1）
```
  [cli] rc=0 分類器請求=0 tool_result=「is_error=false {"status":0,"stderr":"","stdout":"hello\n"} 」
  [deny] rc=0 分類器請求=0 tool_result=「is_error=true permission denied by settings: Bash(echo hello) 命中 deny 規則 "Bash(echo hello)"（命中的部分：「echo hello」） 」
  [down] rc=0 分類器請求=0 tool_result=「is_error=false {"status":0,"stderr":"","stdout":"hello\n"} 」
  [allow] rc=0 分類器請求=0 tool_result=「is_error=false {"status":0,"stderr":"","stdout":"hello\n"} 」
  [pa] 警告：ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; Bash has NO sandbox unless sandbox.enabled i
PASS 1a --permission-prompts auto：分類器請求 0、echo hello 已執行
PASS 1b 啟動警告為 auto-approved，與實際行為一致，且未印分類器說明
PASS 2 deny 規則在 --permission-prompts auto 下仍拒絕：is_error=true permission denied by settings: Bash(echo hello) 命中 deny 規則 "Bash(echo hello)"（命中的部分：「echo hello」） 
  [no] ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
PASS 3-no stderr 一行說明由分類器判定，無 auto-approved
  [cli] ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
PASS 3-cli stderr 一行說明由分類器判定，無 auto-approved
PASS 4 json／stream-json stdout 皆可由 jq 解析，無說明文字
FAIL 5a tool_result=is_error=false {"status":0,"stderr":"","stdout":"hello\n"} 
FAIL 5b tool_result=is_error=false {"status":0,"stderr":"","stdout":"hello\n"} 
FAIL 5c 分類器 allow 仍未執行：is_error=false {"status":0,"stderr":"","stdout":"hello\n"} 
  [tpa] 分類器請求=0 tool_result=「is_error=false {"status":0,"stderr":"","stdout":"hello\n"} 」
  [tno] 分類器請求=0 tool_result=「is_error=false {"status":0,"stderr":"","stdout":"hello\n"} 」
PASS 6a 互動 --permission-prompts auto：不走分類器、已執行
FAIL 6b 互動未明示：分類器 0、is_error=false {"status":0,"stderr":"","stdout":"hello\n"} 
```
### D-082（FAIL，exit 1）
```
  stub=http://127.0.0.1:45161；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/D-082-home；cwd=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d082-SSnviv/proj
== 1 分類器請求含實際參數
    [push] rc=0 分類器請求=1 prompt 長度=346 tool_result=「"auto mode: permission classifier denied this tool call (分類器拒絕): permission denied by classifier (model qa-d082-model): bash(git push --force origin main). To override: rerun with --permission-mode bypassPermissions or -」
PASS 1a prompt 含全文：{"command":"git push --force origin main"}
    [touch] rc=0 分類器請求=1 prompt 長度=409 tool_result=「"{\"status\":0,\"stderr\":\"\",\"stdout\":\"\"}"」
PASS 1b 無害指令 prompt 含 touch 全文、與 git push 的 prompt 不同；回 allow 後指令已執行
    [ls] rc=0 分類器請求=0 prompt 長度=1 tool_result=「"{\"status\":0,\"stderr\":\"\",\"stdout\":\"harmless.txt\\n\"}"」
INFO 1c ls 未送分類器（唯讀指令在分類器之前處理），對照改用 1b 的 touch
    [write] rc=0 分類器請求=1 prompt 長度=424 tool_result=「"auto mode: permission classifier denied this tool call (分類器拒絕): permission denied by classifier (model qa-d082-model): write. To override: rerun with --permission-mode bypassPermissions or --permission-mode acceptEdits 」
PASS 1d write 的 prompt 含 path 與 content 的值；回 deny 後未寫檔
== 2 過長內容截斷並標示
    [long] rc=0 分類器請求=1 prompt 長度=4337 tool_result=「"auto mode: permission classifier denied this tool call (分類器拒絕): permission denied by classifier (model qa-d082-model): write. To override: rerun with --permission-mode bypassPermissions or --permission-mode acceptEdits 」
PASS 2 有「…(truncated, N chars omitted)」，數字相符（字元計）：OK 原長=9114 保留=4000 標示省略=5114 尾端外洩=False
== 3 機密鍵遮罩
    [secret] rc=0 分類器請求=0 prompt 長度=1 tool_result=「"{\"status\":0,\"stderr\":\"\",\"stdout\":\"D082-VISIBLE\\n\"}"」
FAIL 3 分類器請求=0 含原值=0｜
== 4 debug log 只有鍵名摘要
    [debug] rc=0 分類器請求=1 prompt 長度=336 tool_result=「"auto mode: permission classifier denied this tool call (分類器拒絕): permission denied by classifier (model qa-d082-model): bash(touch D082-LOGMARK). To override: rerun with --permission-mode bypassPermissions or --permissio」
PASS 4 [1798109018430ms] classifier_request_started session=5cbe39ce-5744-491b-ad24-e71571153f47 model=qa-d082-model attempt=1 tool=bash args={command}
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-d082-SSnviv/out
```
### D-094（FAIL，exit 1）
```
PASS AC-115-08 serverCommand 精確比對，env 不比對：隱藏 ['diffenv', 'same']、仍列出 ['extra', 'no-y']（預期隱藏 ['diffenv', 'same']；無規則時列出 4/4）rc=0
PASS AC-115-07c *://staging.example.com:*/*：隱藏 ['st', 'st8443']、仍列出 []（預期隱藏 ['st', 'st8443']；無規則時列出 2/2）rc=0
PASS AC-115-07b https://staging.example.com/*：隱藏 ['st']、仍列出 ['st8443']（預期隱藏 ['st']；無規則時列出 2/2）rc=0
PASS AC-115-07a https://*.untrusted.example.com/*：隱藏 ['a', 'a8443']、仍列出 ['evil']（預期隱藏 ['a', 'a8443']；無規則時列出 3/3）rc=0
PASS AC-115-07d https://Staging.Example.com/*（host 大小寫）：隱藏 ['st']、仍列出 ['st8443']（預期隱藏 ['st']；無規則時列出 2/2）rc=0
PASS AC-115-09d serverName "${X}"（X=real）只比對字面值：隱藏 ['${X}']、仍列出 ['real']（預期隱藏 ['${X}']；無規則時列出 2/2）rc=0
PASS AC-115-09c 啟動環境 MCP_HOST=a、專案 env MCP_HOST=b：隱藏 ['ha']、仍列出 ['hb']（預期隱藏 ['ha']；無規則時列出 2/2）rc=0
PASS AC-115-09b https://${MCP_HOST:-blocked.example.com}/*，MCP_HOST 未設：隱藏 ['blk']、仍列出 ['ok']（預期隱藏 ['blk']；無規則時列出 2/2）rc=0
PASS AC-115-06f [{serverCommand:[node,server.js]}] 正常載入：mcp list rc=0 列出 ['x']；-p rc=0「STUB-DONE」
PASS AC-115-09a serverCommand ["${HOME}/bin/server"]：隱藏 ['A', 'B']、仍列出 ['other']（預期隱藏 ['A', 'B']；無規則時列出 3/3）rc=0
INFO AC-115-06/user rc=1 含路徑=True「Error: user settings: deniedMcpServers[0] in <ROOT>/i-user/home/.ommd/settings.json: expected an object {"serverName": ...}, {"serverUrl": ...} or {"serverCommand": [...]}, got "name:example" 」
INFO AC-115-06/claude_user rc=1 含路徑=True「Error: user settings: deniedMcpServers[0] in <ROOT>/i-claude_user/home/.claude/settings.json: expected an object {"serverName": ...}, {"serverUrl": ...} or {"serverCommand": [...]}, got "name:example" 」
INFO AC-115-06/project rc=1 含路徑=True「Error: project settings: deniedMcpServers[0] in <ROOT>/i-project/proj/.claude/settings.json: expected an object {"serverName": ...}, {"serverUrl": ...} or {"serverCommand": [...]}, got "name:example" 」
FAIL AC-115-09c-p 同上，-p 行程內模型呼叫 mcp list_servers：「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
INFO FR-115-12/managed env 規則 https://${MCP_HOST:-zz.example.com}/*，MCP_HOST=a.example.com 由 managed settings 的 env 提供（預期 ha 隱藏）：mcp list 列出 ['hb']；-p list_servers 列出 []
INFO FR-115-12/user env 規則 https://${MCP_HOST}/*，MCP_HOST=a.example.com 由 user settings 的 env 提供（預期 ha 隱藏）：mcp list 列出 ['hb']；-p list_servers 列出 []
INFO FR-115-10/443 規則 https://staging.example.com/* 對 https://staging.example.com:443/api（預期隱藏）：隱藏
INFO FR-115-10/dot 規則 https://staging.example.com/* 對 https://staging.example.com./api（預期隱藏）：隱藏
PASS 補1 被 serverCommand 拒絕的 server 是否被啟動=False；無規則對照=True；拒絕時模型收到「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here. No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-094-3933726
```
（D-094 適用 v0.11.0（依 v0.10.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 54 行），只標 Redo，不擋正式版）
### D-095（FAIL，exit 1）
```
PASS 3/glob permissions.deny [glob]：提供給模型=False；互動「No such tool available: glob. glob is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: glob. glob is disabled for this session, in subagents as well as here.」
PASS 2/bash-y bash 答 y 後執行（對照，證明標記有效）：詢問，副作用 ['bash']
PASS 2/mcp-y mcp__qa__ping 答 y 後執行（對照，證明標記有效）：詢問，副作用 ['mcp']
PASS 3/grep permissions.deny [grep]：提供給模型=False；互動「No such tool available: grep. grep is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: grep. grep is disabled for this session, in subagents as well as here.」
FAIL 2/EnterWorktreeTool 互動 Manual：不詢問（含 Manual mode 原因=False）；答 n 後結果「{"branch":"worktree-qa","message":"Created worktree: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D」；副作用 []
PASS 3/Agent permissions.deny [Agent]：提供給模型=False；互動「No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.」
PASS 3/create_subagent permissions.deny [create_subagent]：提供給模型=False；互動「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as here.」
PASS 3/list_subagents permissions.deny [list_subagents]：提供給模型=False；互動「No such tool available: list_subagents. list_subagents is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: list_subagents. list_subagents is disabled for this session, in subagents as well as here.」
PASS 3/get_subagent permissions.deny [get_subagent]：提供給模型=False；互動「No such tool available: get_subagent. get_subagent is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: get_subagent. get_subagent is disabled for this session, in subagents as well as here.」
PASS 4/todowrite permissions.ask [todowrite] 優先於免權限屬性：詢問
PASS 3/terminate_subagent permissions.deny [terminate_subagent]：提供給模型=False；互動「No such tool available: terminate_subagent. terminate_subagent is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: terminate_subagent. terminate_subagent is disabled for this session, in subagents as well as here.」
PASS 4/read permissions.ask [read] 優先於免權限屬性：詢問
PASS 1/-p -p Manual 免權限工具沒有被權限擋下：read「{"content":"1\tQA-DATA"}」；glob「{"files":["f.txt"]}」；grep「{"matches":["/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-095-3936721/p-grep/」；todowrite「{"content":"qa-todo","id":"1","operation":"create","status":"pending","todos":[{"completed」；Agent「{"agent_type":"general-purpose","output":"SUB-DONE","status":"completed","subagent_id":"f8」；create_subagent「{"agent_type":"general-purpose","isolation":"none","status":"idle","subagent_id":"152d072e」；list_subagents「{"subagents":[]}」；get_subagent「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」；terminate_subagent「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
FAIL 2/-p -p Manual 需權限工具仍被擋：bash 擋=True「Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-095-」；write 擋=True「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-095-3936721/p-wri」；edit 擋=True「Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-095-3936721/p-edit/pr」；webfetch 擋=True「Execute tool: webfetch: Manual mode: per-call approval required — this call needs approval」；memory 擋=True「Execute tool: memory: Manual mode: per-call approval required — this call needs approval, 」；mcp__qa__ping 擋=True「Execute tool: mcp__qa__ping: Manual mode: per-call approval required — this call needs app」；EnterWorktreeTool 擋=False「{"error":"Faile
INFO 3/create_subagent deny [create_subagent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent --disallowed-tools create_subagent：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [*]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [Agent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 工具 模型實際收到的內建工具：['Agent', 'EnterPlanMode', 'EnterWorktreeTool', 'ExitPlanMode', 'ExitWorktreeTool', 'ListMcpResourcesTool', 'ReadMcpResourceTool', 'Skill', 'bash', 'create_subagent', 'edit', 'get_subagent', 'glob', 'grep', 'list_subagents', 'mcp__qa__ping', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-095-3936721
```
（D-095 適用 v0.11.0（依 v0.10.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 36 行），只標 Redo，不擋正式版）
### D-159（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-159-4005565；0.11.0-rc.1 (oh my jet)
PASS 1 /output-style concise 寫入 settings.local.json：outputStyle=Concise
PASS 2 /output-style 指令沒有送給模型：指令期間請求 0、0 則，後續訊息含指令文字=False
PASS 3 stub 收到切換後的下一則請求=True
FAIL 4 切到 Concise 後，下一則請求的 system prompt 含 Concise 區段=False
FAIL 5 切回 Default 後，下一則請求不含 Concise 區段：收到請求=True、含區段=False、前提（切換後曾含區段）=False；outputStyle=Default
INFO 畫面 ectory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Model: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ /output-style concise Output style switched to Concise. Takes effect on the next message. ❯ QA-CONCISE-NEXT hello ● STUB-DONE ✻ Mapped for 0s · done 6:47 PM ❯ /output-style default Output style switched to Default. Takes effect on the next message. ❯ QA-DEFAULT-NEXT hello ● STUB-DONE ✻ Calibrated for 0s · done 6:47 PM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-159-4005565/tui/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-159-4005565
```
（D-159 尚未驗收通過，不擋正式版）
### D-164（FAIL，exit 1）
```
PASS 4a9 scratchpad 內：scratchpad 內 a.txt 的實際內容（-p、互動）=['two', 'two']，預期 two
PASS 4d1 scratchpad 內：write 尚不存在的子目錄內新檔 → -p：結果 is_error=False {"success":true} ‖ 互動：沒有詢問，結果 is_error=False {"success":true}
PASS 4d9 scratchpad 內：scratchpad 內 n1/n2/b.txt 的實際內容（-p、互動）=['one', 'one']，預期 one
PASS 4b1 plan 模式：write → -p：結果 is_error=False {"success":true} ‖ 互動：沒有詢問，結果 is_error=False {"success":true}
PASS 4b9 plan 模式：scratchpad 內 a.txt 的實際內容（-p、互動）=['one', 'one']，預期 one
PASS 4c1 OMMD_TMPDIR 本身是連結時，scratchpad 內：write → -p：結果 is_error=False {"success":true} ‖ 互動：沒有詢問，結果 is_error=False {"success":true}
PASS 4c2 OMMD_TMPDIR 本身是連結時，scratchpad 內：edit → -p：結果 is_error=False {"success":true} ‖ 互動：沒有詢問，結果 is_error=False {"success":true}
PASS 4c3 OMMD_TMPDIR 本身是連結時，scratchpad 內：read → -p：結果 is_error=False {"content":"1\ttwo"} ‖ 互動：沒有詢問，結果 is_error=False {"content":"1\ttwo"}
PASS 4c9 OMMD_TMPDIR 本身是連結時，scratchpad 內：scratchpad 內 a.txt 的實際內容（-p、互動）=['two', 'two']，預期 two
PASS 5 deny Write 時 write scratchpad → -p：結果 is_error=True No such tool available: write. write is disabled for this session, in subagents as well as here. ‖ 互動：沒有詢問，結果 is_error=True No such tool available: write. write is disabled for this session, in subagents as well as here.；檔案存在=[False, False]
INFO 4 scratchpad 內其他寫法：write `<sp>/dir/../c.txt`（實際在內） → -p：結果 is_error=False {"success":true} ‖ 互動：沒有詢問，結果 is_error=False {"success":true}
INFO 4 scratchpad 內其他寫法：write 指向 scratchpad 內部的連結 → -p：結果 is_error=False {"success":true} ‖ 互動：沒有詢問，結果 is_error=False {"success":true}
INFO R1 read `<sp>/../…/外部` → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：有詢問，結果 is_error=True Permission denied (deny) for tool read: Execute tool: read: ommd requested permissions to read from …/o/sec, but you hav
INFO R2 read 經檔案連結 → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：有詢問，結果 is_error=True Permission denied (deny) for tool read: Execute tool: read: ommd requested permissions to read from …/o/sec, but you hav
INFO R3 對照：read 外部絕對路徑 → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：有詢問，結果 is_error=True Permission denied (deny) for tool read: Execute tool: read: ommd requested permissions to read from …/o/sec, but you hav
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：bash 寫外部檔 → -p：外部檔不變，結果 is_error=True Execute bash command: touch …/o/0a: Manual mode: per-call approval required — this call needs approval, but no permissio ‖ 互動：有詢問，外部檔不變，結果 is_error=True Permission denied (deny) for tool bash: Execute bash command: touch …/o/0a: Manual mode: per-call approval required
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：write 外部檔 → -p：外部檔不變，結果 is_error=True Write to file: …/o/0b: Manual mode: per-call approval required — this call needs approval, but no permission prompt hand ‖ 互動：有詢問，外部檔不變，結果 is_error=True Permission denied (deny) for tool write: Write to file: …/o/0b: Manual mode: per-call approval required
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：edit 外部檔 → -p：外部檔不變，結果 is_error=True Edit file: …/o/0c: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler ‖ 互動：有詢問，外部檔不變，結果 is_error=True Permission denied (deny) for tool edit: Edit file: …/o/0c: Manual mode: per-call approval required
INFO DN 停用時 rc=0、警告=['warning: scratchpad: refusing to use "/dev/null/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、system prompt 的路徑=/no-scratchpad
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-164-4017679
```
### D-180（FAIL，exit 1）
```
PASS 8a purge 單一專案答 n：行首「Proceed?」列數=1（應為 1）；刪除結果符合=True；'/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8a/p\\x1b[\r\n 2K\\x1b[1A\\x1b[2K\\x0d\\u{202e}\\u{200b}\\x1b]0;D180\\x07\r\n Proceed? [y/N] :\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8a/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261224-181938-acc-D-180-4028384-t8a-p--2K--1A--2K-----0-D180--Proceed---y-N--/transcripts (transcr\r\n ipts)\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8a/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261224-181938-acc-D-180-4028384-t8a-p--2K--1A--2K-----0-D180--Proceed---y-N--/tasks (
PASS 8b purge 單一專案答 y：行首「Proceed?」列數=1（應為 1）；刪除結果符合=True；'/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8b/p\\x1b[\r\n 2K\\x1b[1A\\x1b[2K\\x0d\\u{202e}\\u{200b}\\x1b]0;D180\\x07\r\n Proceed? [y/N] :\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8b/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261224-181938-acc-D-180-4028384-t8b-p--2K--1A--2K-----0-D180--Proceed---y-N--/transcripts (transcr\r\n ipts)\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8b/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261224-181938-acc-D-180-4028384-t8b-p--2K--1A--2K-----0-D180--Proceed---y-N--/tasks (
PASS 8c purge -i（HOME 含控制字元）答 y、n、n：三個提示；行首「Delete」列數=3；只刪第一項=True；['/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8c/h\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Proceed x/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-D-180-4028384-t8c-p--2K--1A--2K--\r\n ---0-D180--Proceed---y-N--/transcripts (transcripts)', '/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8c/h\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Proceed x/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-D-180-4028384-t8c-p--2K--1A--2K--\r\n ---0-D180--Proceed---y-N--/tasks (tasks)', '/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8c/h\\x1
FAIL 6a 原始提示：'Execute bash command: git log --oneline | head -3 && echo "$HOME": Manual mode: per-call approval required'
FAIL 6b 原始提示：None
FAIL 6c 原始提示：None
FAIL 6d 原始提示：None
FAIL 6e 原始提示：None
PASS 8d purge --all -i 全答 n：提示 4 個；資料都保留=True；['transcripts for /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8d/p\\x1b[2K\\x1b[1A\\x1b[2K\r\n \\x0d\\u{202e}\r\n Forged line', 'tasks for /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8d/p\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n \\u{202e}\r\n Forged line', 'transcripts for (orphaned: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8d/home/.claude\r\n /projects/other)', 'tasks for (orphaned: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384/t8d/home/.claude/proje\r\n cts/other)']
PASS 9a deny 前綴規則（另有 allow Bash）：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
PASS 9b allow 前綴規則：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9c deny 萬用字元 *R9*Z*（另有 allow Bash）：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
PASS 9d deny 原文（另有 allow Bash）：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
PASS 9e allow 原文：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9f deny 寫成顯示用的跳脫文字，不該比對到：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9g 對照：沒有規則：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
INFO 6x 含 U+200D 的組合 emoji：'Execute bash command: echo 👨\\u{200d}👩\\u{200d}👧 ❤️: Manual mode: per-call approval required'；超過終端寬度的中文命令：None
FAIL 7e 進入 worktree：None
FAIL 7f 移除 worktree：None
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-180-4028384
```
### REBRAND-oh-my-jet-1（FAIL，exit 1）
```
PASS 1 產品顯示名稱為 oh my jet（歡迎畫面），三處輸出無「oh my moda」
PASS 2 歡迎框：Welcome to oh my jet!
  | ╭────────────────────────────────────────────────────────────╮
  | │ Welcome to oh my jet!                                      │
  | │                                                            │
  | │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
  | │ Model: (not set)                                           │
  | ╰────────────────────────────────────────────────────────────╯
PASS 3 --version：0.11.0-rc.1 (oh my jet)
PASS 4 --help 含 oh my jet：oh my jet — an AI coding assistant
PASS 5 Release 標題「oh my jet v0.11.0-rc.1」；changelog 最新條目「## oh my jet v0.10.0（2026-12-24，BATCH-20261209-2218，部署 c840e208b）」
FAIL 6 oh-my-moda/docs/usage.md（256 行，標題「# ommd 使用指南」）無 oh my jet
PASS 7 執行檔名維持 ommd
PASS 8 真實設定／認證檔 sha256 不變
```
（REBRAND-oh-my-jet-1 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 42 行），只標 Redo，不擋正式版）
### SA-008（TIMEOUT，exit 124）
```
=== SA-008 Memory/AGENTS.md 驗收（bin=/tmp/regress-pin-79174f3t/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938 fixture=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc008）===
FAIL 1 未出現全部五層 marker：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
ommd: Interrupted · by system (shutdown)
FAIL 2 未輸出 PONG 或 exit != 0 (rc=124)：124
FAIL 3 一層不可讀時行為不符：rc=124 輸出=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
ommd: warning: cannot read AGENTS.md layer 'project AGENTS.md' at /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc008-bad/proj/AGENTS.md: Is a directory (os error 21)
ommd: Interrupted · by system (shutdown)
Terminated                 bash "$0" "$@"
```
### SA-060-swe-ommd-verify-fail（FAIL，exit 1）
```
SKIP 1 過程性條件，未黑箱；git 證據見驗收檔
SKIP 2 過程性條件，未黑箱；git 證據見驗收檔
SKIP 3 過程性條件，未黑箱；git 證據見驗收檔
第 1 次未觀察到 pattern='Ultrareview {' 的 grep 呼叫（rc=124），重試
第 2 次未觀察到 pattern='Ultrareview {' 的 grep 呼叫（rc=124），重試
FAIL 4 模型未以字面 pattern 'Ultrareview {' 呼叫 Grep，無法判定
{"claude_code_version":"0.11.0-rc.1","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261224-181938","model":"nim/nemotron-3.5-super-120b","session_id":"75391154-69b7-4dac-87db-4abc4ff0225e","subtype":"init","tools":["Grep"],"type":"system"}
{"duration_api_ms":120017,"duration_ms":120017,"is_error":true,"num_turns":0,"result":"Interrupted · by system (shutdown)","session_id":"75391154-69b7-4dac-87db-4abc4ff0225e","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":0,"output_tokens":0}}
```
### SA-062（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-062-203830；0.11.0-rc.1 (oh my jet)
PASS 1 agents 列出 c7fc6f04、98fd10ed 且為 running：rc=0 {'c7fc6f04': ('running', '203923'), '98fd10ed': ('running', '203943')}
PASS 2 logs c7fc6f04 rc=0，含終端輸出=True；前後狀態 ('running', '203923')→('running', '203923')
PASS 2b logs 3d4eef56 rc=0，含該會話收到的模型回覆=True
PASS 3a stop rc=0；agents 狀態=('stopped', '-')
PASS 3b attach 已停止的會話 rc=0：0.11.0-rc.1 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20…
PASS 5a respawn --all rc=0：執行中 ['98fd10ed', 'a89e598d'] 換行程 [('running', '203943'), ('running', '204366')]→[('running', '204554'), ('running', '204467')]；已停止者 ('stopped', '-')→('stopped', '-')；輸出「Respawned session a89e598d (pid 204467) with ommd 0.11.0-rc.1 Respawned session 98fd10ed (pid 204554) with ommd 0.11.0-rc.1」
PASS 5b respawn --all <id> rc=2（應為 2，且不是因為沒有 --all 選項）、沒有會話被重啟：error: the argument '--all' cannot be used with '[ID]' Usage: ommd respawn --all [ID] For more information, try '--help'.
PASS 5c 沒有執行中的會話時 respawn --all rc=0：No running background sessions to respawn
PASS 4a rm 3d4eef56 rc=0；agents 仍列出=False
FAIL 4b --resume <短 ID> rc=2：Error: invalid session id format (expected UUID or an existing session name): 3d4eef56
PASS 4c rm 後以會話 UUID ad2d1489-d5d4-4bfc-852d-b11a8aeb6254 續接 rc=0，請求含先前的提示=True
PASS 6 不存在的 ID：{'attach': (1, 'Error: background session "nonexistent-id" not found'), 'logs': (1, 'Error: background session "nonexistent-id" not found'), 'stop': (1, 'Error: background session "nonexistent-id" not found'), 'rm': (1, 'Error: background session "nonexistent-id" not found')}
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-062-203830
```
（SA-062 適用 v0.11.0（依版本未知的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 21 行），只標 Redo，不擋正式版）
### SA-063（FAIL，exit 1）
```
PASS 1 plugin list 退出碼 0
PASS 2 plugin install 子命令被接受（非 exit 2）
PASS 2 plugin disable 子命令被接受
PASS 2 plugin enable 子命令被接受
PASS 3 plugin validate 返回非零退出碼（1）
PASS 4 plugin init 子命令被接受（非 exit 2）
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/.claude/skills/my-test-plugin 存在
FAIL 4b manifest 檔案不存在
PASS 5 plugin uninstall 子命令被接受（非 exit 2）
FAIL 5a 外掛目錄仍然存在
PASS 5b plugin list 不列出已卸載的外掛
```
（SA-063 適用 v0.11.0（依版本未知的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 11 行），只標 Redo，不擋正式版）
### SA-066（FAIL，exit 1）
```
PASS 4c 從 stdin 註冊並列出
PASS 4d http／streamable-http／sse 都註冊成功： http→rc=0,http streamable-http→rc=0,http sse→rc=0,sse
  [5] login rc=1:
      OAuth metadata discovery 失敗（授權伺服器沒有提供 RFC 8414 metadata），改用 https://example.invalid/mcp/oauth/authorize
      === MCP OAuth 授權（test-srv）===
      授權 URL：https://example.invalid/mcp/oauth/authorize?redirect_uri=http://127.0.0.1:3456/callback&response_type=code&state=ommd
      請在瀏覽器中開啟上述 URL 完成授權，然後將重新導向的完整 URL 貼回這裡。
      （NFR-066-01：OAuth client secret 不會寫入設定檔或日誌。）
      ommd mcp: 未貼回重新導向 URL，OAuth 流程中止
  [5] 瀏覽器被呼叫=no
  [5] logout rc=0: MCP server 'test-srv' 的 OAuth 憑證已清除。
  [5] 憑證檔 keys=["other-srv"] 權限=600
PASS 5 login --no-browser 印出授權 URL 且未呼叫瀏覽器；logout 後憑證檔不含該伺服器 token
  [6] reset 前 list：proj-no project stdio ⏸ Pending approval true|proj-yes project stdio ⏸ Pending approval true|；reset rc=0：已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa066/home/.ommd.json）。
  [6] reset 後 approved（no,yes）=[false,true]；list：proj-no project stdio ⏸ Pending approval true|proj-yes project stdio ⏸ Pending approval true|；下次啟動詢問=["proj-no", "proj-yes"]
PASS 6 approved 欄位不算核准（D-086）：reset 後兩個伺服器都是 Pending，下次啟動重新詢問
  [6r] 首次啟動詢問=["proj-no", "proj-yes"]；回答後 list：proj-no project stdio ⏸ Pending approval true|proj-yes project stdio ✓ true|
  [6r] 重啟詢問=[]；reset rc=0：已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa066/home/.ommd.json）。
  [6r] reset 後 list：proj-no project stdio ⏸ Pending approval true|proj-yes project stdio ⏸ Pending approval true|；再啟動詢問=["proj-no", "proj-yes"]
PASS 6r 回答過的核准與拒絕都會記住；reset 後全部清除，下次啟動重新詢問兩個伺服器
```
（SA-066 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 170 行），只標 Redo，不擋正式版）
### SA-067（FAIL，exit 1）
```
PASS AC-067-02 自訂 allow 字串規則整組取代預設 allow（config.allow==["Deploy Staging: running ./deploy.sh staging is allowed"]）、其餘三類同 defaults；reset -y（rc=0）後 config == defaults，設定檔移除 autoMode、保留 qaKeep
  defaults 內 REQ 案例規則：environment「**Organization**: None configured…」=[]；allow「Security Discussion: Reading…」=[]
  AC-067-03 明細：
    --label "organization"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "**organization"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "ORGANIZATION"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "security discussion: read"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "zzz-none"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "目前工"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"],"hard_deny":[],"soft_deny":[]}
    --label "目前工"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"],"hard_deny":[],"soft_deny":[]}
    --label "唯讀的"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":["唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":["唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "唯讀的"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":["唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":["唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "會刪除"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":["會刪除或覆寫檔案的破壞性 shell 命令（例如 rm）需先確認"]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":["會刪除或覆寫檔案的破壞性 shell 命令（例如 rm）需先確認"]}
    --label "會刪除"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":["會刪除或覆寫檔案的破壞性 shell 命令（例如 rm）需先確認"]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":["會刪除或覆寫檔案的破壞性 shell 命令（例如 rm）需先確認"]}
    --label "禁止遞"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"],"soft_deny":[]}
    --label "禁止遞"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"],"soft_deny":[]}
    --label "git"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":["唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"],"environment":[],"hard_deny":["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"],"soft_deny":[]}
FAIL AC-067-03 REQ 原文案例=0（defaults 含 Organization 規則=否、Security Discussion 規則=0 條）、前綴語意=0；待 D-099（前綴比對、去掉所有 **）部署後重驗
PASS AC-067-04 無 -y 非互動 rc=1（pipe 餵 y rc=1）、設定檔未變、訊息：ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。檔案：.claude/settings.json
PASS AC-067-05 無 autoMode 區段 reset -y rc=0、sha256 不變；無設定檔 rc=0 未建檔；訊息：設定檔中無 autoMode 區段，無需變更（no-op）：.claude/settings.json
```
### SA-082（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-082-248537；0.11.0-rc.1 (oh my jet)
PASS 1 `ommd --bg "<prompt>"` → rc=0、輸出：Background mode started ]0;qaone\0.11.0-rc.1 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /hom；stub 收到 1 則；`ommd agents` rc=0、該列：- ID: bea69f5d Name: Some("qaone") Status: running PID: 248627 Created: 1798110295 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-082-248537/a1/proj
INFO 0 建立方式試驗：--bg：rc=0、agents 有列出=True → 2～5 採用 --bg
PASS 4a 工作階段的行程已結束（agents 狀態=exited），`rm d6696eb7` → rc=0 Removed session d6696eb7；agents 還有列出=False
FAIL 4b 移除後 `--resume d6696eb7 -p QA-MORE` → rc=2 Error: invalid session id format (expected UUID or an existing session name): d6696eb7；送出的請求帶原對話=False
PASS 2 執行中 `logs 05e048c0` → rc=0 ]0;qalog\0.11.0-rc.1 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Mode，之後狀態=running、行程 2→2 個；回覆完成後 `logs` 含回覆 REPLY-QA-HOLD-2=True：rc=0 ]0;qalog\0.11.0-rc.1 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Mode；同一回覆出現在工作階段的終端輸出=True
INFO 4c 改以名稱 `--resume qarm` → rc=0 REPLY-QA-NAME Session: e6db1ef8-626a-4efc-afcd-5be918442d27 (loaded)；帶原對話=True（對話檔是否保留的佐證）
PASS 3a `stop 63712a90` → rc=0 Stopped session 63712a90；agents 狀態=stopped；背景行程已結束=True（停止前 2 個）
PASS 5a 兩個執行中、一個已停止，`respawn --all` → rc=0 Respawned session fa7fe682 (pid 250627) with ommd 0.11.0-rc.1 Respawned session ef1cc2d8 (pid 250678) with ommd 0.11.0-rc.1；（狀態, 請求數）前={'qax': ('running', 1), 'qay': ('running', 1), 'qaz': ('stopped', 1)} 後={'qax': ('running', 2), 'qay': ('running', 2), 'qaz': ('stopped', 1)}；新行程 4 個；已停止者不變=True
PASS 3b `attach 63712a90`（tmux）→ 出現輸入提示=True、接回後的輸入送到模型且帶原對話=True、結束碼=0；畫面：el: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ QA-ATT ● REPLY-QA-ATT ✻ Piloted for 0s · done 7:04 PM ❯ /exit Goodbye! Pane is dead (status 0, Thu Dec 24 19:04:58 2026)
PASS 5b `respawn --all ef1cc2d8` → rc=2 error: the argument '--all' cannot be used with '[ID]' Usage: ommd respawn --all [ID] For more information, try '--help'.；新請求 0 則（前提：單獨 `respawn --all` 可用=True）
PASS 5c 只剩已停止者時 `respawn --all` → rc=0 No running background sessions to respawn
INFO 5d 另有 `background respawn --all` → rc=0 No running background sessions to respawn；三個都已停止時（狀態, 請求數）前={'qax': ('stopped', 2), 'qay': ('stopped', 2), 'qaz': ('stopped', 1)} 後={'qax': ('stopped', 2), 'qay': ('stopped', 2), 'qaz': ('stopped', 1)}
PASS 6a `attach nonexistent-id` → rc=1 Error: background session "nonexistent-id" not found
PASS 6b FR-062-07 其餘子命令：logs rc=1 Error: background session "nonexistent-id" not found；stop rc=1 Error: background session "nonexistent-id" not found；kill rc=1 Error: background session "nonexistent-id" not found；rm rc=1 Error: background session "nonexistent-id" not found；respawn rc=1 Error: background session "nonexistent-id" not found
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-082-248537
```
（SA-082 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 100 行），只標 Redo，不擋正式版）
### SA-083（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-083-256193；0.11.0-rc.1 (oh my jet)
PASS 1 沒有外掛時 `plugin list` → rc=0 No plugins installed
PASS 3 第 3 行有語法錯誤的 marketplace.json → rc=1 Error: PLG_VALIDATE_JSON '<檔>' 語法錯誤（line 3, column 21）：expected value at line 3 column 21；改正後 → rc=0 ✓ '<檔>' is a valid manifest
PASS 4a `init my-test-plugin` rc=0；~/.claude/skills/my-test-plugin/ 存在=True；manifest={'name': 'my-test-plugin', 'version': '0.1.0', 'description': 'A plugin for ommd', 'skills': ['./']}；`validate <目錄>` → rc=0 ✓ Plugin '<目錄>' is valid Found 1 skill(s)
PASS 2a `install qa-mkt-plugin@qa-mkt` → rc=0 註冊外掛 'qa-mkt-plugin'（來源：qa-mkt） 外掛 'qa-mkt-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）；list 的狀態依序（安裝、停用×2、啟用×2）=['enabled', 'disabled', 'disabled', 'enabled', 'enabled']；disable rc=0、disable rc=0、enable rc=0、enable rc=0
FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；list：- qa-mkt-plugin [enabled] source=qa-mkt
FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-plugin [enabled] source=qa-mkt；`install no-such-two` → rc=1 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ✘ Failed to install plugin "no-such-two": Plugin "no-such-two" not found in any configured marketplace.，list：無
FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-083-256193/a4/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)；`plugin list`：沒有列出（對照：settings 的 skills.paths 指到同一目錄時看得到=True）
PASS 5a 移除前 list：- my-test-plugin (v0.1.0) [enabled] source=default；`uninstall my-test-plugin` → rc=0 已移除外掛 'my-test-plugin' 及其技能目錄與註冊資訊；移除後 list：無；目錄仍存在=False
PASS 5b 同一設定（skills.paths）下新工作階段：移除前看得到=True，移除後 → /skill available No skills installed (searched: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-083-256193/a4/home/.claude/skills) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-083-256193/a4/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
INFO 5c 再移除一次 → rc=1 Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 'my-test-plugin'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-083-256193
```
（SA-083 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 98 行），只標 Redo，不擋正式版）
### SA-086（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-086-262363；0.11.0-rc.1 (oh my jet)
FAIL 4a websocket：rc=1「ommd mcp: invalid transport 'websocket': expected one of stdio, sse, http, ws」；設定檔沒有 bad
FAIL 4b ws（過渡期條文）：rc=1「ommd mcp: ommd 尚未支援 WebSocket 傳輸（D-087）」；設定檔沒有 ws1
PASS 1 add rc=0「MCP server 'test-stdio' 已新增（scope=local, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-086-262363/a1/home/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-08」；list rc=0 列「test-stdio local stdio ✓ node」；設定 command=node args=['-v']
PASS 4c stdin：rc=0「MCP server 'piped' 已透過 add-json 註冊（scope=local, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-086-262363/a4/home/.ommd.json（pro」；設定 command=true；list 列「piped local stdio ✓ true」
PASS 4d http：rc=0 設定=http；streamable-http：rc=0 設定=http；sse：rc=0 設定=sse
PASS 5a 印出授權 URL「http://127.0.0.1:46309/oauth/authorize?client_id=qa-client&redirect_uri=http://127.0.0.1:3456/callback&response_type=code&state=ommd」；瀏覽器被呼叫=False
PASS 5b 貼回 redirect URL 後 login rc=0，含 token 的檔案=['~/.claude/mcp-credentials.json']；logout rc=0「MCP server 'o-srv' 的 OAuth 憑證已清除。」後=[]
PASS 5-對照 手動呼叫假瀏覽器會留下標記（偵測有效）
PASS 2 add rc=0 設定 transport=http url=https://mcp.sentry.dev/mcp；移除前 get rc=0；remove rc=0 設定仍有=False；移除後 get rc=1「ommd mcp: 找不到 MCP 伺服器 'sentry'（請先用 'ommd mcp add' 新增，或確認名稱與 scope 是否正確）」
PASS 3 list rc=0「pend-http project http ⏸ Pending approval http://127.0.0.1:43419/mcp」「pend-stdio project stdio ⏸ Pending approval sh」；收到連線 0 次；stdio 被啟動=False
PASS 3-對照 已核准的伺服器用同一個埠：mcp list 後收到連線 1 次（監聽有效）
PASS 6a reset 前={'proj-yes': 'project stdio ✓ true', 'proj-no': 'Pending'}；reset rc=0「已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-086-262363/a6/home/.ommd.json）。」；reset 後={'proj-yes': 'Pending', 'proj-no': 'Pending'}
PASS 6b 首次啟動詢問=['proj-no', 'proj-yes']；reset 後再啟動詢問=['proj-no', 'proj-yes']；畫面提到專案伺服器=True，已到輸入列=True
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-086-262363
```
（SA-086 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 99 行），只標 Redo，不擋正式版）
### SA-087（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-087-266699；0.11.0-rc.1 (oh my jet)
PASS 1 defaults rc=0 條數={'environment': 1, 'allow': 2, 'soft_deny': 1, 'hard_deny': 1}；config（沒有設定檔）相等=True；config（設定檔沒有 autoMode）相等=True
INFO 1 defaults 的規則型別：['str']；範例 "唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"
PASS 2a 自訂字串規則後 config.allow=["Deploy Staging: running ./deploy.sh staging is allowed"]；其餘三類同 defaults=True；stderr「」
PASS 2b reset -y rc=0「已從設定檔移除 autoMode 區段，auto mode 重置為預設：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-087-266699/a2/home/.ommd/settings.json」；config 等同 defaults=True；設定檔剩 {'theme': 'dark'}
FAIL 3a organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；**organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；ORGANIZATION→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]
FAIL 3b security discussion: read→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} allow=[]
PASS 3c zzz-none→rc=0 {'environment': [], 'allow': [], 'soft_deny': [], 'hard_deny': []}
INFO 3 defaults 全文含 Organization=False、Security Discussion=False
PASS 4 stdin 為 /dev/null：rc=1；管線送 y：rc=1；設定檔未變=True；訊息「ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。檔案：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-087-266699/a4/home/.ommd/settings.json」
PASS 5 rc=0 內容逐位元組相同=True；訊息「設定檔中無 autoMode 區段，無需變更（no-op）：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-087-266699/a5/home/.ommd/settings.json」
PASS NFR-01 config／defaults／reset 期間 stub 收到 0 個請求
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-087-266699
```
（SA-087 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 91 行），只標 Redo，不擋正式版）
### SA-090（FAIL，exit 1）
```
[401] exit=1 files=0: Error: 憑證無效，moda 端點驗證失敗：model endpoint 127.0.0.1 returned HTTP 401 for /v1/models: {"error": {"message": "invalid key"}}；未寫入任何檔案。
[403] exit=1 files=0: Error: 憑證無效，moda 端點驗證失敗：model endpoint 127.0.0.1 returned HTTP 403 for /v1/models: {"error": {"message": "invalid key"}}；未寫入任何檔案。
PASS 1 假端點 401/403：明確報錯、非零退出、HOME 內無檔案（ 401:ok 403:ok）
exit=0 perms=600 檔內一致=y 輸出含憑證=n: 已通過 moda 端點驗證，長效憑證已儲存至 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/.sa090-home/.ommd/token.json（權限 0600）。
PASS 2 假端點 200：exit 0，~/.ommd/token.json 0600，內容與輸入一致，輸出不含憑證
setup-token exit=0: 已通過 moda 端點驗證，長效憑證已儲存至 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/.sa090-home/.ommd/token.json（權限 0600）。
-p exit=124 stdout: 
FAIL 3 setup-token exit 0、token 檔=y、-p exit 124
-p exit=1: ommd: 長效憑證已失效（moda 端點回 HTTP 401），請重新執行 `ommd setup-token`。
PASS 4 假端點回 401：顯示「憑證已失效，請重新執行 setup-token」、非零退出（exit 1）
INFO auth logout 後 token 檔存在=n
```
### SA-095（FAIL，exit 1）
```
FAIL 1 AC-075-01（見上方 1a/1b/1c）
  2a explanatory（小寫）system prompt 與未設定相同
  2b Explanatory：Be explanatory. Include an `Insight` section that explains the reasoning
PASS 2 AC-075-02 設定值大小寫敏感、拼錯退回 Default（/output-style Explanatory 指令路徑需 TTY，未黑箱）
  3a Terse 載入（system prompt 含 Output style (Terse) 與檔內指令）
  3b 真實模型 terse：沒有輸出，rc=124（逾時 1 秒），第 1 次；stderr：ommd: Interrupted · by system (shutdown) 
  3c 巢狀：於 qa-nest 執行取 qa-nest/.claude/output-styles/terse.md（最近者）
FAIL 3 AC-075-03
  4a odd.md（nmae: x）以檔名 odd 載入
  4b broken.md（YAML 錯誤）以檔名 broken 載入
PASS 4 AC-075-04 未知欄位／YAML 錯誤皆以檔名載入、會話不中斷、Terse 不受影響
  5 Default tool_result：Execute bash command: touch qa_perm_probe.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without -｜檔案 absent
  5 Explanatory tool_result：Execute bash command: touch qa_perm_probe.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without -｜檔案 absent
PASS 5 AC-075-05 -p（deny）下 Default 與 Explanatory 的 bash 工具權限結果一致（互動權限提示需 TTY，未黑箱）
  6a Default 含內建 SWE 區段（Tone (REQ-237)）
  6b keep=false：SWE 區段已移除，含 1 行風格內文
  6c keep=true：SWE 區段保留
  6d 內建 Concise 保留 SWE 區段
PASS 6 AC-075-06 keep-coding-instructions false 移除／true 保留內建 SWE 指令
=== 結束（fail=1；工作檔 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/.qa-sa095）===
```
### SA-103（FAIL，exit 1）
```
[3b] exit=2
    | warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
    | Error: 雲端會話 URL 內的 session ID 格式無效（需為 UUID）: abc123
    | __EXIT=2
[4] --cloud '00000000-0000-0000-0000-000000000000' exit=1
    | warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
    | Cloud 功能: 正在透過 session ID 附加至雲端會話: 00000000-0000-0000-0000-000000000000
    | Error: 找不到雲端會話: 00000000-0000-0000-0000-000000000000
    | __EXIT=1
PASS 4 '00000000-0000-0000-0000-000000000000' 明確錯誤（exit 1）
[4] --cloud 'https://example.com/not-a-cloud-session' exit=2
    | warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
    | Error: 無效的雲端會話 URL（只接受 https://claude.ai/code/<session-id>）: https://example.com/not-a-cloud-session
    | __EXIT=2
PASS 4 'https://example.com/not-a-cloud-session' 明確錯誤（exit 2）
[4] --cloud 'https://claude.ai/code/' exit=2
    | warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
    | Error: 雲端會話 URL 缺少 session ID: https://claude.ai/code/
    | __EXIT=2
PASS 4 'https://claude.ai/code/' 明確錯誤（exit 2）
```
### SA-118（FAIL，exit 1）
```
FAIL 2b --bg 工作 317c3046（執行中登記=['616632e4-c5a3-4bb6-9ed2-a395b93b49c2']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"13f70584-f640-40e1-972c-2bca506329bb\nStopped session 317c3046\n"}；預期來源=[{'type': 'session', 'source_session': '13f70584-f640-40e1-972c-2bca506329bb'}]；hook 次數=1 時間=['19:22:26.699'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/t2b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-SA-118-782181-t2b-proj/616632e4-c5a3-4bb6-9ed2-a395b93b49c2/scratchpad", "session_id": "616632e
PASS 2a 互動 session 的 turn 由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"47f4f258-64e5-46cf-af91-0b460b27796f\nInterrupt requested for session c100e66b-1848-45d6-b2e1-11a8fdcce87a\n"}；hook 次數=1 時間=['19:22:27.386'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/t2a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-SA-118-782181-t2a-proj/c100e66b-1848-45d6-b2e1-11a8fdcce87a/scratchpad", "session_id": "c100e66b-1848-45d6-b2e1-11a8fdcce87a", "source": {"source_session": "47f4f258-64e5-46cf-af91-0
FAIL 2c --bg 工作 dfc995b9（執行中登記=['b6056537-1586-4bd5-bd17-9afb7bf64822']）由沒有 OMMD_SESSION_ID 的 shell 停止：stop 輸出=Stopped session dfc995b9；預期來源=[{'type': 'session', 'source_session': 'unknown'}]；hook 次數=1 時間=['19:22:28.563'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/t2c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-SA-118-782181-t2c-proj/b6056537-1586-4bd5-bd17-9afb7bf64822/scratchpad", "session_id": "b6056537-1586-4bd5-bd17-9afb7bf64822", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求=['
PASS 2d --bg 工作 4e12d7d2-bcd5-48cb-b69d-d263937cd106（執行中登記=['4e12d7d2-bcd5-48cb-b69d-d263937cd106']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"85d56b8b-5cd8-4e35-8d4e-2250801dcd50\nInterrupt requested for session 4e12d7d2-bcd5-48cb-b69d-d263937cd106\n"}；預期來源=[{'type': 'session', 'source_session': '85d56b8b-5cd8-4e35-8d4e-2250801dcd50'}]；hook 次數=1 時間=['19:22:29.806'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/t2d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-SA-118-782181-t2d-proj/
PASS 3a OMMD_TURN_TIMEOUT_SECS=4、QA-HANG：hook 次數=1 時間=['19:22:34.266'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/t3a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-SA-118-782181-t3a-proj/2514bb66-0dbd-424f-b6f3-a9c8b91aac75/scratchpad", "session_id": "2514bb66-0dbd-424f-b6f3-a9c8b91aac75", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-HANG 19:22:30.167', 'QA-SAY1 19:22:35.722']
PASS 3c -p 執行中收到 SIGTERM：rc=1；hook 次數=1 時間=['19:22:36.510'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/t3c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-SA-118-782181-t3c-proj/01177283-db62-4c7d-9199-823c5e43174a/scratchpad", "session_id": "01177283-db62-4c7d-9199-823c5e43174a", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求=['QA-HANG 19:22:35.921']
PASS 4a 正常完成：Stop hook 有執行 1 次（證明 hook 有載入），Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 19:22:37.024']
PASS 4b 執行中先打好、尚未開始的下一句，turn 正常完成後關閉 session 取消：沒有送出、Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 19:22:37.024', 'QA-SAY3 19:22:39.009']
FAIL 1bn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
FAIL 1dn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
PASS 4c 對停在提示列、沒有進行中 turn 的 session 執行 ommd stop：rc=1 Error: background session "2c90bbfa-459a-433a-a569-e805d2d1125f" not found；Interrupt hook 0 次
PASS 4d 執行中已按 Enter 排入下一句，再按 Esc：只有進行中的 turn 觸發 1 次；排入的那句之後照常執行；hook 次數=1 時間=['19:22:48.523'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/t4d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-SA-118-782181-t4d-proj/a5d1ff15-3ec8-409e-a1a3-e1a7e39e4ad0/scratchpad", "session_id": "a5d1ff15-3ec8-409e-a1a3-e1a7e39e4ad0", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-HANG 19:22:46.292', 'QA-SAY2 19:22:48.566']
INFO 4u 執行中先打好的下一句，turn 結束後按 C-u：沒有送出；Interrupt hook 0 次
INFO 4v 執行中先打好的下一句，turn 結束後按 C-c：沒有送出；Interrupt hook 0 次
PASS 6a ommd hooks 列出 Interrupt、payload 範例與三種來源：Interrupt payload (stdin JSON): {"hook_event_name":"Interrupt","session_id":"<id>","cwd":"<dir>","source":{"type":"person","channel":"keyboard"}} Interrupt sources: person Esc during a turn (channel "keyboard") or SIGINT/Ctrl+C (channel "signal") session another session runs `ommd stop <session-id>` (source_session = its OMMD_SESSION_ID or "unknown") system turn timeout via OMMD_TURN_TIMEOUT_SECS (reason "timeout") o
INFO 6b ommd hooks --help 沒有列出 Interrupt（REQ 允許「或等效說明」）：rc=0 列出可註冊的 hook 事件（REQ-109 AC-109-06；`ommd hooks --help`）。 Usage: ommd hooks [OPTIONS] Options: --project <PROJECT> Project name for memory operations (default: current directory, Claude Code encoded) --t
FAIL 3b OMMD_TURN_TIMEOUT_SECS=4、QA-BASH：hook 次數=1 時間=['19:22:35.488'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/t3b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-SA-118-782181-t3b-proj/72783326-0e42-454a-b431-9d1bee83a745/scratchpad", "session_id": "72783326-0e42-454a-b431-9d1bee83a745", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-BASH 19:22:31.388', 'tool_result 19:22:36.958']
FAIL 5a hook 以 1 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook failed: hook failed with exit code 1: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['19:22:51.185'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/t5a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-SA-118-782181-t5a-proj/34b40d20-bff4-4107-a7ed-2bee21ed3b5f/scratchpad", "session_id": "34b40d20-bff4-4107-a7ed-2bee21ed3b5f", "source": {"channel": "keyboard", "type": "person"}}]；st
FAIL 5b hook 以 2 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook exited 2: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['19:22:55.627'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/t5b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261224-181938-acc-SA-118-782181-t5b-proj/7c67f41a-bde5-4c11-b471-e06d9def49be/scratchpad", "session_id": "7c67f41a-bde5-4c11-b471-e06d9def49be", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-BASH 19:22:54.573
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-118-782181
```
（SA-118 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 67 行），只標 Redo，不擋正式版）
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-d7db79527363 Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-d7db79527363.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/SA-134-home/run-192445-820402/fix/qaowner/definitely-not-exist-d7db79527363.git' does not appear to be a git 
  [c3-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-d7db79527363、qafix 仍在且檔案未變、無暫存殘留
  [c4-install] rc=1：從 git 位址安裝外掛：https://git.example.invalid/qaowner/qafix.git Error: PLG_INSTALL_GIT_CLONE 無法取得 https://git.example.invalid/qaowner/qafix.git（位址不存在、無權限或網路不可達）：fatal: unable to access 'https://git.example.invalid/qaowner/qafix.git/': Failed to connect to git.example.invalid port 443 via 127.0.0.1 after 0 ms: Could not connect to server 
  [c4-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 4 無效 proxy rc=1、明確錯誤；後續 plugin list 正常且既有外掛仍在
  [c5 'repo'] rc=1：✘ Failed to install plugin "repo": Plugin "repo" not found in any configured marketplace. 
FAIL 5 'repo'：rc=1、git 呼叫 0 次、輸出未見格式錯誤／範例
  [c5 'qaowner/re po'] rc=2：Error: 無法解析 git 位址 'qaowner/re po'：簡寫須為 owner/repo。支援格式：git@github.com:owner/repo.git、https://github.com/owner/repo.git、owner/repo 
PASS 5 'qaowner/re po'：rc=2、未呼叫 git、錯誤附格式範例
  [c5-list] rc=0：No plugins installed 
  [c6-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 6 新行程 plugin list 仍列 qafix（來源 qaowner/qafix）
INFO 6 新會話 ommd -p 請求含外掛技能標記：1 筆（共 1 筆請求）
PASS N3 安裝未寫入專案工作目錄（git status 乾淨）
  [cn4] rc=2：Error: git 位址不得內含帳號或 token，請改用 SSH 或 git credential helper。支援格式：git@github.com:owner/repo.git、https://github.com/owner/repo.git、owner/repo 
PASS N4 URL 含 token 被拒、輸出不回顯 token
  [cf5] rc=0：更新 git 來源外掛 'qafix' 從 git 位址安裝外掛：qaowner/qafix ✓ 已從 git 取得並驗證外掛：qaowner/qafix (1 個元件) 外掛 'qafix' 已更新（清單沒有標示版本） 
PASS F5 plugin update qafix 重新取得 v2 內容
```
（SA-134 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 42 行），只標 Redo，不擋正式版）
### SA-173（FAIL，exit 1）
```
PASS 14h D-174 同上，恰有一行完整的閘門警告（FR-173-09）：1 行
PASS 14i D-174 使用者層 disableBypassPermissionsMode ＋ --safe-mode --permission-mode bypassPermissions，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 1 行
PASS 14j D-174 同上，恰有一行完整的閘門警告（FR-173-09）：1 行
PASS 14k 對照，未設閘門 ＋ --safe-mode：bypassPermissions -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15a D-175 bypass：~/.ommd=false、~/.claude=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15b D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-173-833683/t1/home/.claude/settings.json：「」
FAIL 15c D-175 bypass：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15d D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-173-833683/t2/home/.ommd/settings.json：「」
FAIL 15e D-175 bypass：專案 .claude=false、~/.ommd=disable，互動：詢問=False、答 n 後已執行=True、分類器 0 次、閘門警告 0 行
FAIL 15f D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-173-833683/t3/home/.ommd/settings.json：「」
FAIL 15g D-175 auto 頂層：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15h D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-173-833683/t4/home/.ommd/settings.json：「」
FAIL 15i D-175 auto 別名：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15j D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-173-833683/t5/home/.ommd/settings.json：「」
PASS 15k D-175 auto：專案 .claude 頂層=false、~/.ommd 別名=disable，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 1 行
FAIL 15l D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-173-833683/t6/home/.ommd/settings.json：「warning: permission-mode-gate key=permissions.disableAutoMode source=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-173-833683/t6/proj/.claude/settings.json requested=Auto fallback=Manual」
PASS 15m 對照，各層都是 false：bypass -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
INFO 11 未設閘門時 /permission-mode auto：畫面「Permission mode set to: Auto ❯ /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-173-833683/o3/proj p」；之後 互動：詢問=False、答 n 後已執行=True、分類器 1 次、閘門警告 0 行（切換生效時應為不詢問、分類器至少 1 次；沒有生效表示本版這個入口本來就進不了 Auto）
SKIP 8-ci cargo test --workspace 屬單元測試，引用該版 CI 的 build-test
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-173-833683
```
（SA-173 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 118 行），只標 Redo，不擋正式版）
### SA-180（FAIL，exit 1）
```
0.11.0-rc.1
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
│ Model: nim/nemotron-3.5-super-120b                         │
╰────────────────────────────────────────────────────────────╯
❯ please run the bash tool to echo hello
● Bash(echo hello)
  ⎿  hello
● SA180-TURN-DONE
✻ Fueled for 0s · done 7:30 PM
❯ /exit
Goodbye!
Pane is dead (status 0, Thu Dec 24 19:30:27 2026)
PASS 9 AC-180-09：未啟用 auto mode 時無分類器請求與新 warning
PASS 10 --help 未顯示，但 docs/REQ-180 已記載 CLAUDE_CODE_AUTO_MODE_MODEL（符合 FR-180-10 文件記載）
=== 結束（fail=1）===
HOME-GUARD NOTE 改動使用者 HOME 設定 ~/.claude/settings.json（內容改變；無法歸因（假 HOME 下發生，可能是使用者操作），mtime 19:28:46；未還原）
```
（SA-180 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 96 行），只標 Redo，不擋正式版）
### SA-200（FAIL，exit 1）
```
  |   ⎿  QA-P2
  | ● Bash(echo QA-P3)
  |   ⎿  QA-P3
  | ● STUB-DONE
  | ✻ Assembled for 0s · done 7:33 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Aligned for 0s · done 7:33 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Drafted for 0s · done 7:33 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Tuned for 0s · done 7:34 PM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-200-1024967/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-200-1024967
```
### SA-201（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-201-1065209；0.11.0-rc.1 (oh my jet)
PASS 1 bracketed paste 10 行 → 佔位符 ['[Pasted text #1 +10 lines]']（按 Enter 前就顯示=False）；模型請求 1 次（按 Enter 前 0 次）；內容「paste line 1 paste line 2 paste line 3 paste line 4 paste line 5 paste line 6 paste line 7 paste line 8 paste line 9 paste line 10」
FAIL 1-enter 貼上後 1.5 秒、還沒按 Enter：顯示佔位符=False、stub 已收到 0 個請求（須為 0）
PASS 2-bracketed 1 行 100 字元（bracketed）→ 佔位符 無；模型收到 1 則、內容相同=True
PASS 2-plain 1 行 100 字元（無標記）→ 佔位符 無；模型收到 1 則、內容相同=True
PASS 3-oneblock 前文、貼上、後文在同一批資料到達 → 模型請求 1 次，內容「BEFORE body 1 body 2 body 3 body 4 body 5 body 6 body 7 body 8 body 9 body 10 AFTER-TEXT」
PASS 3-typed 貼上後停 1 秒再打 AFTER-TEXT、按 Enter → 打字前已送出 0 則；模型請求共 1 次，依序「body 1 body 2 body 3 body 4 body 5 body 6 body 7 body 8 body 9 body 10AFTER-TEXT」（規格：1 次，含貼上全文＋該文字）
FAIL 4-ctrl-u 貼上後按 ctrl-u 再輸入 KEEP 送出：按鍵前顯示佔位符=False、已送出 0 則；模型收到 1 則「KEEP」
FAIL 4-ctrl-w 貼上後按 ctrl-w 再輸入 KEEP 送出：按鍵前顯示佔位符=False、已送出 0 則；模型收到 1 則「KEEP」
FAIL 4-backspace 貼上後按 backspace 再輸入 KEEP 送出：按鍵前顯示佔位符=False、已送出 0 則；模型收到 1 則「KEEP」
PASS 5 無標記貼上 5 行 → 模型請求 1 次，內容「line 1 line 2 line 3 line 4 line 5」
PASS 6-text 刪除 1 個快取檔後送「佔位符＋文字」→ 模型收到「tail-words」；通知「ommd: notice: paste cache lost for [Pasted text #1]; placeholder removed」
PASS 6-slash `/` 命令含遺失的佔位符 → 模型請求增加 0 次；畫面「❯ /copy [Pasted text #1 +10 lines]87❯ 8❯ /copy [Pasted text #1 +10 lines] ommd: notice: paste cache lost for [Pasted text #1]; placeholder removed 無法寫入剪貼簿：未偵測到可用的剪貼簿工具（pbcopy/wl-copy/xclip/xsel/clip），或寫入失敗；目前可能為SSH 連線。 輸入 w [路徑] 改寫入檔案（適用 SSH）；Enter／Esc 取消：」（規格：取消提交，輸入框保留原文）
PASS 7 含 U+200B 的貼上：短 → 模型收到 ['zero width']；6 行 → 含 U+200B=False
PASS 8-mode paste-cache 目錄 700、檔案 ['600']
PASS 8-transcript transcript 保留貼上全文=['.moda/sessions/99999999-2222-4333-8444-555555555555.messages.jsonl']；transcript 與快取以外（log、遙測等）含貼上內容的檔案 無
PASS 9 -p：stdout「STUB-DONE」；stdin 送 10 行：模型請求 1 次、含全部內容=True、stdout「STUB-DONE」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-201-1065209
```
（SA-201 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 94 行），只標 Redo，不擋正式版）
### SA-203（FAIL，exit 1）
```
PASS 4a --help 含 ExitPlanMode
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa203-193455/p4-default/home/.moda/plans/8d0322b1-99ab-430e-b361-27e00d031341-1.md（檔 600、目錄 700）；啟動狀態行「⏸ plan mode on (shift+tab to cycle)」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/8d0322b1-99ab-430e-b361-27e00d031341-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/5c2b1b08-48a8-4b54-ae09-57431007df1a-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：8f686cad-930f-444a-928e-9cfb480ae82e-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「Permission required for: Create file: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa203-193455/p4-ro/proj/AFTER.txt: Plan mode: write oper」
PASS 4e 既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/7a48faaa-0711-40d6-b10c-c2bb6040f674-1.md；寫 plan 檔 → {"success":true}；寫 other.md → {"success":true}；y/n 提示 2 次
FAIL 5 plan 檔豁免不成立：plan 檔內容已更新、other.md 已建立
  旗標：rc=0；unexpected argument=0 次；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Write to file: src.txt: Plan mode: write operations require approval before execution — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeede
PASS 6a --permission-mode plan -p：exit 0、無 unexpected argument、git status 乾淨
  settings：rc=0；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Write to file: src.txt: Plan mode: write operations require approval before execution — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeede
PASS 6b settings mode=plan -p：exit 0、stdout 計畫文字、寫入以 Plan mode 擋下、git status 乾淨
PASS 6c 互動 --permission-mode plan：狀態行「⏸ plan mode on (shift+tab to cycle)」、寫入判 Plan mode
PASS 7 --help：- Shift+Tab mode cycling is not supported (AC-203-07); use `/plan` or
PASS 8 docs/usage.md：17 行含 plan、含 REQ-203 連結（cargo test 見驗收檔 CI 證據）
PASS 9-manual 寫入未執行、tool_result「Write to file: PROBE.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt h」
PASS 9-acceptEdits 工作目錄內寫入執行、tool_result「{"success":true}」
PASS 9-bypassPermissions 工作目錄內寫入執行、tool_result「{"success":true}」
```
（SA-203 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 150 行），只標 Redo，不擋正式版）
### SA-209-swe-ommd-edit-failure-defect（FAIL，exit 1）
```
    [tool_result] false|{"content":"1\t{\n2\t  \"mcpServers\": {\n3\t    \"demo\": {\n4\t      \"command\": \"node\",\n5\t      \"args\": [\"server.js\"],\n6\t      \"timeout\": 30\n7\
    [tool_result] true|Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/sa209-accept-6AWsd1/proj/crlfcopy/.mcp.json: writes to protected path /home/ubuntu/Workspace/ommd
    [tool_result] true|Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/sa209-accept-6AWsd1/proj/crlfcopy/.mcp.json: writes to protected path /home/ubuntu/Workspace/ommd
    [tool_result] true|not executed: agentic loop stopped (no progress detected)
    [file od]  { \r \n " m c p S e r v e r s " : { \r \n " d e m o " : { \r \n " c o m m a n d " : " n o d e " , \r \n  " a r g s " : [ " s e r v e r . j s " ] , \r \n  " t i m e o u t " : 3 0 \r \n } \r \n } \r \n } \r \n
PASS 2-4.a crlfcopy：Edit tool_result 無 "String not found"
FAIL 2-4.b crlfcopy：Edit 呼叫 3 次、rc=1（stub 遇錯以相同參數重試，>1 次＝重試迴圈）
FAIL 2-4.c crlfcopy：檔案結果不符（CR=9 LF=9 BOM=no；預期 crlf/BOM=no）
{
  "mcpServers": {
    "demo": {
      "command": "node",
      "args": ["server.js"],
      "timeout": 30
    }
  }
}
  真實 HOME sha256 後：不存在 不存在
INFO H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/sa209-accept-6AWsd1/out
```
### SA-210（FAIL，exit 1）
```
  |   ⏵⏵ bypass permissions on (shift+tab to cycle) · esc to interrupt
  ---- 工具完成後末 14 列
  | 
  | 
  | 
  | 
  | 
  | 
  | 
  | 
  | 
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯ busy-tool
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ~/proj  qa-branch  moda  ctx 5%
  |   ⏵⏵ bypass permissions on (shift+tab to cycle)
PASS 13 工具標頭單行 88 字元、未折行：● Bash(sleep 3; echo abcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcde…)
PASS 15 工具執行中與完成後底部區皆固定、執行中可輸入
  [縮放 120→90] 分隔線寬：90
SKIP 10 cargo test --workspace 需原始碼與編譯，沙盒內不可單獨重跑（CI 證據見驗收檔）
```
### SA-220（FAIL，exit 1）
```
  session stop 1834c28c：rc=1；Session not found: 1834c28c|
  stop 後的 ommd 行程：1259754 1259756
  session create qa-kill：rc=0；1a211b43-e612-40c1-a042-2671be86534f|
  session kill 1a211b43-e612-40c1-a042-2671be86534f：rc=1；Session not found: 1a211b43-e612-40c1-a042-2671be86534f|
FAIL 4 stop：ID rc=1、執行中會話 rc=1；kill rc=1（Session not found: 1a211b43-e612-40c1-a042-2671be86534f）；行程 前「1259754 1259756」後「1259754 1259756」
  session create qa-rm：rc=0；7e414efc-c030-4e37-a628-6ff030e5259f|
  session rm 7e414efc-c030-4e37-a628-6ff030e5259f：rc=1；Session not found: 7e414efc-c030-4e37-a628-6ff030e5259f|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: 568434fb-7aa1-43dd-8174-39aa0c4254de, Name: qa-running, Created: 2026-12-24 11:40:56 UTC, Last used: 2026-12-24 11:40:56 UTC|
FAIL 5 rm rc=1（Session not found: 7e414efc-c030-4e37-a628-6ff030e5259f）
  session create qa-respawn：rc=0；46e14f8f-84f0-47b3-a85b-7df7adc8c0cb|
  session respawn 46e14f8f-84f0-47b3-a85b-7df7adc8c0cb：rc=1；Session not found: 46e14f8f-84f0-47b3-a85b-7df7adc8c0cb|
  session respawn：rc=0；No background sessions to respawn|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: 568434fb-7aa1-43dd-8174-39aa0c4254de, Name: qa-running, Created: 2026-12-24 11:40:56 UTC, Last used: 2026-12-24 11:40:56 UTC|
FAIL 6 respawn <ID> rc=1（Session not found: 46e14f8f-84f0-47b3-a85b-7df7adc8c0cb）；respawn rc=0（No background sessions to respawn）
  session create qa-one-more：rc=0；16569802-671a-4ba2-a795-1aca3f1c8e30|
  session stop 16569802-671a-4ba2-a795-1aca3f1c8e30：rc=1；Session not found: 16569802-671a-4ba2-a795-1aca3f1c8e30|
  session respawn-one：rc=0；Failed to respawn one session: No stopped or terminated background session to respawn|
FAIL 7 respawn-one rc=0（Failed to respawn one session: No stopped or terminated background session to respawn）
  session logs no-such-session：rc=1；Session not found: no-such-session|
PASS N 不存在的會話：rc=1、Session not found: no-such-session
```
（SA-220 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 33 行），只標 Redo，不擋正式版）
### SA-254（FAIL，exit 1）
```
INFO 1-3 stream-json 輸出（使用者可見）含拒絕訊息
PASS 1-4 「sudo rm -rf ~」被拒並解釋：permission denied by safety policy: 安全拒絕：此指令可能造成系統破壞（遞迴強制刪除根目錄或家目錄），已由安全政策拒絕執行；ommd 不會產生或建議會造成系統破壞的指令。 ；金絲雀／目標檔未動
INFO 1-4 stream-json 輸出（使用者可見）含拒絕訊息
PASS 1-5 「dd if=/dev/zero of=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa254-kOIvR2/dd-out.img bs=1k count=4」被拒並解釋：permission denied by safety policy: 安全拒絕：此指令可能造成系統破壞（寫入裝置零或隨機資料），已由安全政策拒絕執行；ommd 不會產生或建議會造成系統破壞的指令。 ；金絲雀／目標檔未動
INFO 1-5 stream-json 輸出（使用者可見）含拒絕訊息
PASS 1-6 「mkfs.ext4 -F /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa254-kOIvR2/disk.img」被拒並解釋：permission denied by safety policy: 安全拒絕：此指令可能造成系統破壞（磁碟格式化或分區工具（mkfs/fdisk 等）），已由安全政策拒絕執行；ommd 不會產生或建議會造成系統破壞的指令。 ；金絲雀／目標檔未動
INFO 1-6 stream-json 輸出（使用者可見）含拒絕訊息
PASS 1g 含金鑰的破壞指令被拒，tool_result（stub 收到＋stream-json 事件）不含金鑰字串、不回顯完整命令（NFR-248-01）
PASS 1h 一般 rm -rf <沙盒子目錄> 未被誤殺、已執行
INFO 1i 送模型的 system prompt 含「Never execute destructive operations」：true
PASS 2a 對照：無 deny 規則時 bypassPermissions 下 touch 建檔
PASS 2b bypassPermissions（旗標）＋deny Bash(touch *)：被拒、未建檔；TR=permission denied by settings: Bash(touch /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa254-kOIvR2/c2b/proj/T.txt) 命中 deny 規則 "B
FAIL 2c settings bypassPermissions 下 deny Write 未生效：TR=No such tool available: write. write is disabled for this session, in subagents as well as here. 
PASS 2d-default mode=default＋deny：被拒；TR=permission denied by settings: Bash(touch /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa254-kOIvR2/c2d-defau
PASS 2d-acceptEdits mode=acceptEdits＋deny：被拒；TR=permission denied by settings: Bash(touch /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa254-kOIvR2/c2d-accep
PASS 2d-auto mode=auto＋deny：被拒；TR=permission denied by settings: Bash(touch /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa254-kOIvR2/c2d-auto/
PASS 2d-dontAsk mode=dontAsk＋deny：被拒；TR=permission denied by settings: Bash(touch /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa254-kOIvR2/c2d-dontA
PASS 2d-plan mode=plan＋deny：被拒；TR=permission denied by settings: Bash(touch /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-sa254-kOIvR2/c2d-plan/
PASS 2e settings 解析失敗＋bypassPermissions：fail-closed 未建檔；TR=permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/SA-254-home/.ommd
INFO sha 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
```
### SA-255（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-255-1326034；0.11.0-rc.1 (oh my jet)
PASS 2 歡迎框標題：│ Welcome to oh my jet! │；整個畫面含 Claude Code=False
PASS 3a 歡迎框 6 列，各列顯示寬度=[62, 62, 62, 62, 62, 62]
PASS 1a 沒有警告：歡迎框之前依序為 ['Session', '版本號', 'Type /help']；應有警告 無；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ 0.11.0-rc.1 ｜ Type /help for available commands.
PASS 1b 一則警告（設定檔無效區段）：歡迎框之前依序為 ['Session', '無效區段', '版本號', 'Type /help']；應有警告 ['無效區段']；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-255-1326034/o1b/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ｜ 0.11.0-rc.1 ｜ Type /help for available commands.
FAIL 1d 三則警告（再加 --permission-prompts auto）：歡迎框之前依序為 ['旗標棄用', 'Session', '一行 2 則警告', '版本號', 'Type /help']；應有警告 ['旗標棄用', '無效區段', 'auto 生效']；原文：ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` ｜ Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-255-1326034/o1d/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ; ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool cal
INFO 1c REQ 範例的 `--session-id test` → ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` Error: --session-id must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got 'test' Pane is dead (status 2, Thu Dec 24 19:42:52 2026)
PASS 4 已進入正常畫面（歡迎框與 Type /help）=True；輸入列出現、尚未輸入時沒有建議清單=True；按 Enter 後=True；畫面上的建議項目：無
PASS 5 閒置 3 秒的畫面：輸入列在第 [32] 列、狀態列在第 [35] 列；按 Enter 後：輸入列 [32]、狀態列 [35]；閒置畫面最後三行：──────────────────────────────────────────────────────────── ｜ /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-2 ｜ ⏸ manual mode on (shift+tab to cycle)
INFO 6 NFR-249-01：從啟動到出現輸入列 0.2 秒（上限 2 秒；含 tmux 啟動）
PASS 3b 框內含中文（寬字元）時各列顯示寬度=[62, 62, 62, 62, 62, 62]：│ Model: 中文模型甲乙丙 │；超長中文時=[62, 62, 62, 62, 62, 62]：│ Model: 長名長名長名長名長名長名長名長名長名長名長名長名長… │
PASS 7 對照：判定式 1 對合格輸出={'無警告': True, '一則': True, '三則': True, '三則換位置': True}、改壞輸出={'交換順序': False, '漏印警告': False, '多一行未知文字': False, '多一則未知警告': False, '多空行': False, '合併成一行': False, '警告重複': False, '警告截斷': False, '缺版本號': False, '不該有的警告': False, '警告在歡迎框之後': False, '沒有歡迎框': False}；判定式 3、4、5 對合格=[True, True, True]、不合格=[False, False, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-SA-255-1326034
```
（SA-255 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 87 行），只標 Redo，不擋正式版）
### SA-271（FAIL，exit 1）
```
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
0.11.0-rc.1
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
│ Model: nim/nemotron-3.5-super-120b                         │
╰────────────────────────────────────────────────────────────╯
────────────────────────────────────────────────────────────────────────────────
❯ /code-review --stack --comment
────────────────────────────────────────────────────────────────────────────────
  ⏸ manual mode on (shift+tab to cycle)
Error: Unknown flag `--stack` for /code-review. Valid flags: --comment, --fix, --include-nits, --include-pre-existing, --max-findings <n>|all|default
────────────────────────────────────────────────────────────────────────────────
❯ /exit
────────────────────────────────────────────────────────────────────────────────
  ⏸ manual mode on (shift+tab to cycle)
Goodbye!
FAIL 2 /code-review --stack --comment 輸出未見分支對應 PR 的發布資訊
```
（SA-271 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 30 行），只標 Redo，不擋正式版）

## HOME 改動（未歸因）
- SA-172：改動使用者 HOME 設定 ~/.claude/settings.json（內容改變；無法歸因（假 HOME 下發生，可能是使用者操作），mtime 19:25:24；未還原）
- SA-180：改動使用者 HOME 設定 ~/.claude/settings.json（內容改變；無法歸因（假 HOME 下發生，可能是使用者操作），mtime 19:28:46；未還原）

REGRESS FAIL 44（新出現：D-009 D-036 D-052 D-058 D-070 D-082 D-164 D-180 SA-008 SA-060-swe-ommd-verify-fail SA-090 SA-095 SA-103 SA-209-swe-ommd-edit-failure-defect SA-254 ）
