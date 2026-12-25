# 驗收回歸 00c66170a（/home/ubuntu/.cargo/bin/ommd 0.11.0-rc.3 (oh my jet)（固定副本 sha256 cb0bead17279）；2026-12-25 04:00:54；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261225-023908）
上一份：oh-my-moda/docs/bootstrap/regress-c840e208b.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（208 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | PASS | 1 | 0 | 0 | 17s | 077cf8127 |
| CC-ALLTOOLS | FAIL | 0 | 3 | 5 | 3s | 023e3f5e3 |
| D-004 | PASS | 3 | 0 | 2 | 2s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 52s | 077cf8127 |
| D-008 | PASS | 4 | 0 | 0 | 3s | 077cf8127 |
| D-009 | PASS | 4 | 0 | 2 | 5s | 3d9bf9e76 |
| D-017 | PASS | 5 | 0 | 2 | 7s | 077cf8127 |
| D-018 | PASS | 5 | 0 | 1 | 7s | d09364d19 |
| D-019 | PASS | 3 | 0 | 9 | 1s | 077cf8127 |
| D-020 | FAIL | 6 | 1 | 0 | 9s | 1862089ca |
| D-021 | PASS | 4 | 0 | 1 | 5s | 077cf8127 |
| D-022 | PASS | 7 | 0 | 0 | 5s | 92be55764 |
| D-023 | FAIL | 16 | 1 | 0 | 74s | b4cede656 |
| D-025 | PASS | 1 | 0 | 2 | 4s | 077cf8127 |
| D-026 | PASS | 3 | 0 | 3 | 5s | 077cf8127 |
| D-027 | PASS | 10 | 0 | 2 | 22s | 077cf8127 |
| D-028 | PASS | 4 | 0 | 5 | 2s | 27c6540ef |
| D-030 | PASS | 5 | 0 | 2 | 4s | 077cf8127 |
| D-031 | PASS | 4 | 0 | 1 | 4s | 077cf8127 |
| D-032 | PASS | 9 | 0 | 1 | 3s | f7329ca4c |
| D-033 | PASS | 3 | 0 | 1 | 38s | 077cf8127 |
| D-034 | PASS | 11 | 0 | 0 | 6s | 077cf8127 |
| D-035 | PASS | 7 | 0 | 0 | 6s | 077cf8127 |
| D-036 | FAIL | 13 | 1 | 1 | 274s | 077cf8127 |
| D-038 | PASS | 10 | 0 | 0 | 3s | 077cf8127 |
| D-039 | PASS | 7 | 0 | 0 | 7s | cd916ffdc |
| D-040 | PASS | 4 | 0 | 1 | 12s | 4ace237c8 |
| D-043 | PASS | 8 | 0 | 0 | 14s | 077cf8127 |
| D-044 | FAIL | 7 | 1 | 0 | 2s | 077cf8127 |
| D-045 | PASS | 7 | 0 | 1 | 6s | 077cf8127 |
| D-048 | PASS | 18 | 0 | 0 | 8s | f0ae01771 |
| D-049 | PASS | 4 | 0 | 0 | 136s | f0ae01771 |
| D-050 | PASS | 7 | 0 | 0 | 3s | f0ae01771 |
| D-051 | PASS | 9 | 0 | 0 | 29s | f0ae01771 |
| D-052 | PASS | 9 | 0 | 0 | 11s | 3d9bf9e76 |
| D-053 | PASS | 13 | 0 | 0 | 2s | d09364d19 |
| D-055 | PASS | 4 | 0 | 0 | 1s | f0ae01771 |
| D-056 | PASS | 5 | 0 | 0 | 66s | d09364d19 |
| D-057 | FAIL | 8 | 2 | 0 | 24s | f0ae01771 |
| D-058 | PASS | 18 | 0 | 0 | 8s | 3d9bf9e76 |
| D-059 | PASS | 3 | 0 | 0 | 5s | a21963c4e |
| D-060 | PASS | 19 | 0 | 0 | 5s | f0ae01771 |
| D-062 | PASS | 7 | 0 | 0 | 2s | 5093a0b7b |
| D-063 | PASS | 5 | 0 | 0 | 7s | f0ae01771 |
| D-064 | PASS | 15 | 0 | 0 | 21s | f0ae01771 |
| D-065 | PASS | 6 | 0 | 1 | 4s | d09364d19 |
| D-066 | PASS | 12 | 0 | 0 | 4s | 162060b06 |
| D-067 | PASS | 22 | 0 | 0 | 3s | 00ac43849 |
| D-070 | PASS | 11 | 0 | 0 | 35s | 3d9bf9e76 |
| D-071 | PASS | 11 | 0 | 0 | 11s | f0ae01771 |
| D-076 | PASS | 4 | 0 | 0 | 4s | f0ae01771 |
| D-079 | PASS | 20 | 0 | 0 | 5s | f0ae01771 |
| D-082 | PASS | 6 | 0 | 0 | 3s | 3d9bf9e76 |
| D-083 | PASS | 17 | 0 | 0 | 9s | 1cecfc99c |
| D-085 | PASS | 14 | 0 | 0 | 3s | 1cecfc99c |
| D-086 | PASS | 16 | 0 | 0 | 6s | 1cecfc99c |
| D-088 | PASS | 21 | 0 | 0 | 35s | 1cecfc99c |
| D-091 | PASS | 5 | 0 | 0 | 3s | a5d73f5d9 |
| D-092 | PASS | 13 | 0 | 0 | 5s | 1cecfc99c |
| D-093 | FAIL | 1 | 1 | 0 | 4s | f719ad87a |
| D-094 | FAIL | 16 | 1 | 0 | 5s | 45a23f97c |
| D-095 | FAIL | 31 | 3 | 0 | 9s | 207bbcf86 |
| D-096 | PASS | 13 | 0 | 0 | 5s | 207bbcf86 |
| D-100 | PASS | 22 | 0 | 0 | 33s | 5361829f4 |
| D-105-real | PASS | 0 | 0 | 0 | 8s | 9b337c96a |
| D-105 | FAIL | 13 | 1 | 0 | 87s | 9b337c96a |
| D-122 | PASS | 12 | 0 | 0 | 32s | 1cecfc99c |
| D-123 | PASS | 40 | 0 | 0 | 44s | 162060b06 |
| D-125 | PASS | 24 | 0 | 0 | 10s | 5361829f4 |
| D-127 | PASS | 3 | 0 | 0 | 2s | bb3b687bf |
| D-128 | PASS | 48 | 0 | 0 | 15s | 1cecfc99c |
| D-137 | PASS | 46 | 0 | 0 | 13s | 207bbcf86 |
| D-142 | PASS | 21 | 0 | 0 | 2s | 865d1f484 |
| D-144 | PASS | 11 | 1 | 0 | 3s | 7abb29769 |
| D-159 | FAIL | 3 | 2 | 0 | 9s | 5361829f4 |
| D-160 | PASS | 9 | 0 | 0 | 14s | 5f986d8dc |
| D-164 | PASS | 41 | 0 | 0 | 9s | 8ea2f0ef0 |
| D-165 | PASS | 36 | 0 | 0 | 3s | a2a866d62 |
| D-180 | FAIL | 45 | 2 | 0 | 75s | 3d9bf9e76 |
| D-189 | PASS | 17 | 0 | 0 | 41s | 1fa2c3396 |
| D-194 | FAIL | 10 | 1 | 2 | 4s | 40b43e6e2 |
| D-197 | PASS | 0 | 0 | 2 | 2s | 56189b7da |
| D-203 | PASS | 25 | 0 | 0 | 18s | ab1491a10 |
| D-211 | PASS | 6 | 0 | 0 | 36s | efbbf46a7 |
| D-212 | PASS | 18 | 0 | 0 | 31s | ff264915a |
| D-218 | FAIL | 7 | 9 | 0 | 36s | 1b0f4dd33 |
| D-244 | PASS | 4 | 1 | 0 | 5s | c7c0b563a |
| D-264 | PASS | 15 | 0 | 0 | 19s | 748b8a288 |
| D-266 | PASS | 12 | 0 | 0 | 1s | 95bebce2c |
| MAIN-CI-fail-cd682be20296 | PASS | 3 | 0 | 1 | 4s | 1cecfc99c |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 2s | 1cecfc99c |
| REBRAND-oh-my-jet-1 | FAIL | 7 | 1 | 0 | 8s | d09364d19 |
| SA-001 | PASS | 7 | 0 | 0 | 2s | d09364d19 |
| SA-008 | TIMEOUT | 1 | 2 | 0 | 302s | 1cecfc99c |
| SA-011 | PASS | 6 | 0 | 0 | 62s | 1cecfc99c |
| SA-013 | PASS | 6 | 0 | 0 | 4s | 1cecfc99c |
| SA-015 | PASS | 11 | 0 | 0 | 6s | 81cc8329f |
| SA-016 | PASS | 6 | 0 | 0 | 12s | 1cecfc99c |
| SA-018 | PASS | 5 | 0 | 0 | 3s | d09364d19 |
| SA-039 | PASS | 7 | 0 | 0 | 2s | 1cecfc99c |
| SA-043 | PASS | 8 | 0 | 0 | 5s | 1cecfc99c |
| SA-058 | PASS | 5 | 0 | 0 | 3s | 5361829f4 |
| SA-060 | PASS | 31 | 0 | 0 | 61s | 897e591d1 |
| SA-060-swe-ommd-handoff-location-defect | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 D-034）） | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 3s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | PASS | 1 | 0 | 3 | 122s | 1e1c076a0 |
| SA-061 | PASS | 4 | 0 | 0 | 91s | 1e1c076a0 |
| SA-062 | FAIL | 11 | 1 | 0 | 2s | d09364d19 |
| SA-063 | FAIL | 9 | 2 | 0 | 1s | 1e1c076a0 |
| SA-064 | PASS | 10 | 0 | 1 | 3s | 162060b06 |
| SA-065 | PASS | 4 | 0 | 0 | 2s | 1e1c076a0 |
| SA-066 | PASS | 10 | 0 | 0 | 3s | d09364d19 |
| SA-067 | FAIL | 4 | 1 | 0 | 3s | 1e1c076a0 |
| SA-073 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-074 | PASS | 3 | 0 | 0 | 29s | 1e1c076a0 |
| SA-076 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-078 | PASS | 4 | 0 | 0 | 4s | d09364d19 |
| SA-079 | PASS | 2 | 0 | 0 | 3s | 1e1c076a0 |
| SA-081 | PASS | 8 | 0 | 0 | 4s | 5361829f4 |
| SA-082 | FAIL | 10 | 1 | 0 | 8s | 5361829f4 |
| SA-083 | FAIL | 6 | 3 | 0 | 9s | f0c9a1edc |
| SA-084 | PASS | 5 | 0 | 0 | 4s | 1e1c076a0 |
| SA-085 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-065，驗收以 SA-065 為準）） | - | - | - | - | - |
| SA-086 | PASS | 13 | 0 | 0 | 9s | f0c9a1edc |
| SA-087 | FAIL | 7 | 2 | 0 | 3s | 2556cf894 |
| SA-088 | PASS | 12 | 0 | 0 | 4s | 2556cf894 |
| SA-089 | PASS | 20 | 0 | 0 | 8s | f18cb9c21 |
| SA-090 | FAIL | 3 | 1 | 0 | 93s | 1e1c076a0 |
| SA-091 | PASS | 5 | 0 | 0 | 1s | 2556cf894 |
| SA-092 | PASS | 40 | 0 | 0 | 42s | 71d36de8b |
| SA-093 | PASS | 40 | 0 | 0 | 8s | 8745cb9e5 |
| SA-094 | PASS | 2 | 0 | 6 | 1s | 1e1c076a0 |
| SA-095 | PASS | 6 | 0 | 0 | 219s | 1e1c076a0 |
| SA-096 | PASS | 10 | 0 | 0 | 58s | 1e1c076a0 |
| SA-097 | PASS | 1 | 0 | 5 | 2s | 2d8dc4be6 |
| SA-098 | PASS | 1 | 0 | 6 | 2s | 2d8dc4be6 |
| SA-099 | PASS | 4 | 0 | 1 | 3s | 2d8dc4be6 |
| SA-100 | PASS | 11 | 0 | 0 | 46s | cc8abc6cf |
| SA-101 | PASS | 5 | 0 | 0 | 8s | 2d8dc4be6 |
| SA-102 | PASS | 6 | 0 | 1 | 6s | d09364d19 |
| SA-103 | PASS | 6 | 0 | 0 | 120s | 2d8dc4be6 |
| SA-104 | PASS | 8 | 0 | 0 | 21s | 2d8dc4be6 |
| SA-105 | PASS | 9 | 0 | 0 | 8s | 2d8dc4be6 |
| SA-107 | PASS | 2 | 0 | 2 | 3s | 27c6540ef |
| SA-110 | PASS | 13 | 0 | 1 | 45s | 2d8dc4be6 |
| SA-111 | PASS | 9 | 0 | 0 | 214s | 00ce63d8b |
| SA-113 | PASS | 11 | 0 | 0 | 4s | 2d8dc4be6 |
| SA-117 | PASS | 14 | 0 | 0 | 10s | d09364d19 |
| SA-118 | FAIL | 15 | 7 | 0 | 61s | 341e47786 |
| SA-121 | PASS | 6 | 0 | 0 | 36s | 2d8dc4be6 |
| SA-124 | PASS | 6 | 0 | 0 | 6s | 2d8dc4be6 |
| SA-130 | PASS | 6 | 0 | 0 | 38s | 2d8dc4be6 |
| SA-131 | PASS | 6 | 0 | 1 | 22s | d09364d19 |
| SA-133 | PASS | 8 | 0 | 0 | 22s | 162060b06 |
| SA-134 | FAIL | 11 | 3 | 0 | 29s | 2d8dc4be6 |
| SA-137 | PASS | 6 | 0 | 0 | 17s | 2d8dc4be6 |
| SA-142 | PASS | 8 | 0 | 0 | 6s | b7514cb36 |
| SA-153 | PASS | 36 | 0 | 1 | 9s | 162060b06 |
| SA-172 | FAIL | 23 | 1 | 0 | 9s | 4b72bb84a |
| SA-173 | FAIL | 64 | 11 | 1 | 42s | f0c9a1edc |
| SA-175 | PASS | 43 | 0 | 1 | 11s | 8ea2f0ef0 |
| SA-176 | PASS | 16 | 0 | 0 | 34s | 21837f2a9 |
| SA-180 | PASS | 13 | 0 | 0 | 73s | 2cdcb63db |
| SA-196 | PASS | 21 | 0 | 0 | 171s | b7514cb36 |
| SA-197 | PASS | 20 | 0 | 1 | 12s | 3c5546098 |
| SA-200 | FAIL | 16 | 1 | 0 | 74s | b4cede656 |
| SA-201 | FAIL | 12 | 4 | 0 | 22s | b7514cb36 |
| SA-202 | PASS | 12 | 0 | 2 | 10s | b7514cb36 |
| SA-203 | FAIL | 25 | 2 | 0 | 85s | b68c565e0 |
| SA-204 | SKIP（.regress-skip：任務作廢（backlog SA-204 列）） | - | - | - | - | - |
| SA-205 | PASS | 2 | 0 | 1 | 8s | b7514cb36 |
| SA-206 | PASS | 2 | 0 | 2 | 1s | b7514cb36 |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 2s | f752a5856 |
| SA-207 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-103）） | - | - | - | - | - |
| SA-209-swe-ommd-edit-failure-defect | PASS | 12 | 0 | 1 | 5s | 3d9bf9e76 |
| SA-210-resume | PASS | 3 | 0 | 0 | 32s | 46b3c1aa2 |
| SA-210 | FAIL | 16 | 1 | 1 | 33s | b68c565e0 |
| SA-210-turn | PASS | 31 | 0 | 0 | 69s | f0c9a1edc |
| SA-211 | PASS | 4 | 0 | 0 | 5s | b7514cb36 |
| SA-212 | PASS | 6 | 0 | 0 | 4s | b7514cb36 |
| SA-213 | FAIL | 19 | 3 | 0 | 14s | 6691f69f2 |
| SA-214 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-197，驗收以 SA-197 為準）） | - | - | - | - | - |
| SA-215 | PASS | 7 | 0 | 0 | 4s | 5a4ba6f68 |
| SA-216 | PASS | 5 | 0 | 0 | 156s | b7514cb36 |
| SA-217 | PASS | 11 | 0 | 1 | 5s | 96f2a0a56 |
| SA-220 | FAIL | 1 | 8 | 0 | 10s | b7514cb36 |
| SA-221 | PASS | 9 | 0 | 0 | 42s | b7514cb36 |
| SA-238 | PASS | 11 | 0 | 0 | 8s | f0c9a1edc |
| SA-240 | SKIP（.regress-skip：任務 Rejected（冒用品牌，不實作）） | - | - | - | - | - |
| SA-242 | PASS | 9 | 0 | 0 | 4s | 897e591d1 |
| SA-245 | PASS | 0 | 0 | 2 | 3s | b383e1d99 |
| SA-248 | PASS | 0 | 0 | 3 | 2s | f752a5856 |
| SA-249 | PASS | 8 | 0 | 0 | 5s | b383e1d99 |
| SA-250 | PASS | 8 | 0 | 0 | 12s | 0bc245694 |
| SA-251 | PASS | 3 | 0 | 0 | 18s | b383e1d99 |
| SA-252 | PASS | 4 | 0 | 0 | 7s | 162060b06 |
| SA-253 | PASS | 17 | 0 | 1 | 18s | d09364d19 |
| SA-254 | PASS | 18 | 0 | 0 | 12s | 3d9bf9e76 |
| SA-255 | FAIL | 8 | 1 | 0 | 14s | b68c565e0 |
| SA-258 | PASS | 0 | 0 | 2 | 3s | 33f0a0b53 |
| SA-261 | PASS | 9 | 0 | 0 | 25s | b383e1d99 |
| SA-267 | PASS | 9 | 0 | 0 | 34s | b383e1d99 |
| SA-271 | FAIL | 0 | 2 | 0 | 65s | b383e1d99 |
| SA-272 | PASS | 6 | 0 | 1 | 7s | b383e1d99 |
| SA-273 | PASS | 11 | 0 | 0 | 3s | b383e1d99 |
| SA-294 | PASS | 12 | 0 | 0 | 43s | b383e1d99 |
| SA-305 | SKIP（.regress-skip：真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）） | - | - | - | - | - |
| SEC-ommd-env | PASS | 6 | 0 | 0 | 63s | 023e3f5e3 |

## 失敗明細
### CC-ALLTOOLS（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-CC-ALLTOOLS-67685；0.11.0-rc.3 (oh my jet)
FAIL 3 --tools 'Read,Bogus'：結束碼=2、init tools=None、送模型的工具=None、錯誤輸出=["error: invalid value 'Read,Bogus' for '--tools <TOOLS>': unknown tool 'Bogus'; valid tools: bash, read, write, edit, glob, grep, webfetch, enter_plan_mode, exit_plan_mode, agent, memory, mcp, create_subagent, get_subagent, list_subagents, terminate_subagent, skill"]（應為 0、['read']、['read']、沒有）
FAIL 2 --tools 'Bogus'：結束碼=2、init tools=None、送模型的工具=None、錯誤輸出=["error: invalid value 'Bogus' for '--tools <TOOLS>': unknown tool 'Bogus'; valid tools: bash, read, write, edit, glob, grep, webfetch, enter_plan_mode, exit_plan_mode, agent, memory, mcp, create_subagent, get_subagent, list_subagents, terminate_subagent, skill"]（應為 0、[]、[]、沒有）
FAIL 1 --tools ''：結束碼=2、init tools=None、送模型的工具=None、錯誤輸出=["error: invalid value '' for '--tools <TOOLS>': --tools requires at least one tool name"]（應為 0、[]、[]、沒有）
SKIP 4 AC-250-R01 總表列齊 9 種內建工具（讀 REQ-250，見驗收檔）
SKIP 5 AC-250-R02 每個缺口都有 FR 與 AC（讀 REQ-250，見驗收檔）
SKIP 6 AC-250-R03 預設註冊的工具（見驗收檔）
SKIP 7 AC-250-R05 互動模式與 -p 一致（見驗收檔）
SKIP 8 AC-250-R06 六件套行為對齊（見驗收檔）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-CC-ALLTOOLS-67685
```
（CC-ALLTOOLS 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 29 行），只標 Redo，不擋正式版）
### D-020（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-020-146449；0.11.0-rc.3 (oh my jet)
INFO 3a （D-167，不計分）成立=False；非 TTY -p \xff\xfe\xe4\xb8\xad、stdin=空 → rc=101、送出請求 0 則；stderr：thread 'main' (146884) panicked at /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/env.rs:877:51: called `Result::unwrap()` on an `Err` value: "\xFF\xFE中" note: run with `RUST_BACKTRACE=1` environment var
INFO 3b （D-167，不計分）成立=False；非 TTY -p、stdin=514120e4b80a → rc=2、送出請求 0 則；stderr：ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)
PASS 3c 非 TTY --interactive、stdin=e4b80a51412d4e4558540a → rc=1、送出請求 0 則；stderr：Error reading input: stream did not contain valid UTF-8
PASS 2a 啟動前 IUTF8=False，出現提示後 IUTF8=True
PASS 3d 對照：同一路徑輸入合法 UTF-8 → rc=0、stub 收到='QA 中文'
PASS 1c issue #3 原步驟（啟動時無 IUTF8，輸入「中」、退格、再輸入 QA-BS）→ stub 收到='QA-BS'、rc=0
FAIL 1a 輸入 e4b80a（當下 IUTF8=True）→ 工作階段存活=True、有警告=False（必須有）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-raw'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 1b 輸入 e4b8ad7f0a（當下 IUTF8=False）→ 工作階段存活=True、有警告=False（不計分）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-bs'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 2b tcsetattr 注入失敗（['152045 ioctl(0, TCSETS2, {c_iflag=ICRNL|IXON|IUTF8, c_oflag=NL0|CR0|TAB0|BS0|VT0|FF0|OPOST|ONLCR, c_cflag=B38400|CS8|C）→ IUTF8=False，仍可輸入，stub 收到='QA-INJ'、rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-020-146449
```
### D-023（FAIL，exit 1）
```
  |   ⎿  QA-P2
  | ● Bash(echo QA-P3)
  |   ⎿  QA-P3
  | ● STUB-DONE
  | ✻ Mapped for 0s · done 2:41 AM
  | ❯ y
  | ● STUB-DONE
  | ✻ Boosted for 0s · done 2:41 AM
  | ❯ y
  | ● STUB-DONE
  | ✻ Cruised for 0s · done 2:41 AM
  | ❯ y
  | ● STUB-DONE
  | ✻ Tuned for 0s · done 2:42 AM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-023-168331/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-023-168331
```
### D-036（FAIL，exit 1）
```
PASS 1b-list server 收到 tools/list
PASS 1e server t 收 3 次 tools/call 只 spawn 1 次；lz 只為 tools/list spawn 1 次、未收到 tools/call
PASS 2 tool_result：echo→ECHO-D036:one(is_error false)、resource→RES-D036-CONTENT、boom→is_error true、ListMcpResourcesTool 列出 res://d036（server t）
PASS 1d 輸出無 server stderr；Run A（linger）與 Run B（linger＋slow 執行中，SLOW-START×1）ommd 結束 2 秒後 pgrep -af srv.py 皆無
PASS 1c 「MCP server 't' timed out after 3000 ms waiting for 'tools/call' (override with MCP_TOOL_TIMEOUT in milliseconds)」；「ommd: MCP server 'h' failed to start: MCP server 'h' timed out after 3000 ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)」
PASS 3 url-only server u：「ommd: MCP server 'u' failed to start: MCP server 'u' is configured with url 'http://127.0.0.1:9/mcp': HTTP MCP transport not yet supported (only stdio 'command' servers work in this build)」
SKIP 4 原始碼證據，未黑箱：rg -n '#\[tokio::test\]' crates/oh-my-moda-mcp/tests/stdio_client_test.rs
FAIL 5 回覆或 server 紀錄不符
[mcp] loaded 1 MCP server(s) from --mcp-config: t
ommd: Interrupted · by system (shutdown)
SPAWN pid=446567 env=ENVOK-D036
RX {"id":1,"jsonrpc":"2.0","method":"initialize","params":{"capabilities":{},"clientInfo":{"name":"ommd","version":"0.1.0"},"protocolVersion":"2025-06-18"}}
RX {"jsonrpc":"2.0","method":"notifications/initialized"}
RX {"id":2,"jsonrpc":"2.0","method":"tools/list","params":{}}
RX {"id":3,"jsonrpc":"2.0","method":"tools/call","params":{"arguments":{"text":"hi"},"name":"echo"}}
PASS 1d-p stub：slow 執行中（SLOW-START）、server 忽略 SIGTERM；ommd -p 3.393s 結束（result=success），2 秒後 pgrep 無 server
PASS 1d-TERM slow 執行中對 ommd(pid 550072) 送 SIGTERM，ommd 結束（rc=1），2 秒後 server pid 550097 不存在
PASS 1d-INT slow 執行中對 ommd(pid 551847) 送 SIGINT，ommd 結束（rc=1），2 秒後 server pid 551863 不存在
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh: line 202: 552903 Hangup                     MCP_TOOL_TIMEOUT=60000 "${STUBENV[@]}" python3 -I -c 'import os,signal,sys; signal.signal(signal.SIGINT, signal.SIG_DFL); os.execvp(sys.argv[1], sys.argv[1:])' timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/s$SIG.json" "D-036 stub run" < /dev/null > "$W/s$SIG.out" 2>&1
PASS 1d-HUP slow 執行中對 ommd(pid 552918) 送 SIGHUP，ommd 結束（rc=129），2 秒後 server pid 552937 不存在
```
### D-044（FAIL，exit 1）
```
  stub=http://127.0.0.1:33905；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/D-044-home；0.11.0-rc.3 (oh my jet)
PASS 1 字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=["Trusted repo: github.com/acme"]、soft_deny=["Never push to main"]
PASS 1b 啟動（-p）無 autoMode/invalid type/AutoModeRule 警告
PASS 2 舊格式讀入無警告並轉字串：allow=["bash:ls: list files（tool=bash, pattern=ls *）"] hard_deny=["no-rmrf（tool=bash）"]
  #3 auto-mode config stderr：<空>；-p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3 壞元素 42 只略過：allow=["bash:ls（tool=bash, pattern=ls *）","Read files"] soft_deny=["Keep me"]；警告 1 筆：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3b 負向對照 autoMode="oops" → -p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/D-044-home/.ommd/settings.json：autoMode：必須是 JSON 物件，已略過
PASS 4 defaults 四分類皆字串陣列（共 5 條）；--label rm 剩 2 條且皆含 rm；config 舊格式輸入輸出為字串：["x（tool=read）"]
PASS 5 critique 請求內含字串規則 "soft_deny": ["D044-UNIQUE-SOFTDENY-RULE"]，輸出 D044-CRITIQUE-OK
  #6 分類器請求 1 次；含使用者規則的分類器請求 0 次；任何請求含規則 0 次；輸出：ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
FAIL 6 auto mode 分類器被呼叫 1 次，但請求不含任何使用者 autoMode 規則（規則在執行期不生效）
```
（D-044 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### D-057（FAIL，exit 1）
```
INFO cc 對照：不帶旗標 → 檔案寫出=否｜tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d057/run-XaMmnt/proj/d057-c.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (」
    [c] rc=0 主請求=2 分類器請求=0 tool_use=write tool_result=「{"success":true} 」
      | D057-DONE
PASS c acceptEdits：cwd 內 Write（write）放行，檔案內容 D057（對照組未寫出）｜tool_result=「{"success":true} 」
== e 互動模式（PTY）--permission-mode plan：狀態行
    [e] 審批提示：「Plan mode: write operatio」（回 n）
    [e] 狀態行：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle)✻ Plotted for 1s · done 2:53 AM
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d057/run-XaMmnt/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d057/run-XaMmnt/proj/d057-e.txt: Plan mode: writ」
    [ec] 審批提示：「Manual mode: per-call approval re
」（回 n）
    [ec] 狀態行：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle)✻ Drafted for 1s · done 2:53 AM
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d057/run-XaMmnt/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d057/run-XaMmnt/proj/d057-e.txt: Manual mode: pe」
PASS e1 互動狀態行顯示 plan：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle)✻ Plotted for 1s · done 2:53 AM
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
」（對照不帶旗標：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle)✻ Drafted for 1s · done 2:53 AM
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
」）
PASS e2 互動 --permission-mode plan 實際生效：Write 審批理由「Plan mode: write operatio」（不帶旗標為「Manual mode: per-call approval re
」），回 n 後未寫檔；與 -p b1 同為 Plan mode 理由（-p 無法詢問、直接拒絕）｜tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d057/run」
INFO e3 /status 模式列：plan 旗標「/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d057/run-XaMmnt/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；不帶旗標「/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d057/run-XaMmnt/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」
== 疑點觀察（不判）
INFO D-073 -p 的 stderr 印「tool calls denied by default」的案：（a／c 實際已放行）
    [x70] rc=0 主請求=2 分類器請求=0 tool_use=bash tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」
      | D057-DONE
INFO D-070 settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 0 次、Bash 執行=是
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d057/run-XaMmnt/out
```
### D-093（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-xjgle6u3/ommd；0.11.0-rc.3 (oh my jet)；sha256 cb0bead172791983cda802b78eb5dc9579f37f30bae43234796c05913d833893
PASS 1 單段名稱不存在：rc=1、訊息逐字相符、registry 未建立、plugin list 無該名稱
FAIL 2 已註冊 marketplace 含該名稱：找不到（rc=1）；輸出：✘ Failed to install plugin "d093pl": Plugin "d093pl" not found in any configured marketplace.
```
（D-093 適用 v0.11.0 的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 27 行），只標 Redo，不擋正式版）
### D-094（FAIL，exit 1）
```
PASS AC-115-07c *://staging.example.com:*/*：隱藏 ['st', 'st8443']、仍列出 []（預期隱藏 ['st', 'st8443']；無規則時列出 2/2）rc=0
PASS AC-115-07b https://staging.example.com/*：隱藏 ['st']、仍列出 ['st8443']（預期隱藏 ['st']；無規則時列出 2/2）rc=0
PASS AC-115-07a https://*.untrusted.example.com/*：隱藏 ['a', 'a8443']、仍列出 ['evil']（預期隱藏 ['a', 'a8443']；無規則時列出 3/3）rc=0
PASS AC-115-08 serverCommand 精確比對，env 不比對：隱藏 ['diffenv', 'same']、仍列出 ['extra', 'no-y']（預期隱藏 ['diffenv', 'same']；無規則時列出 4/4）rc=0
PASS AC-115-07d https://Staging.Example.com/*（host 大小寫）：隱藏 ['st']、仍列出 ['st8443']（預期隱藏 ['st']；無規則時列出 2/2）rc=0
PASS AC-115-06f [{serverCommand:[node,server.js]}] 正常載入：mcp list rc=0 列出 ['x']；-p rc=0「STUB-DONE」
PASS AC-115-09a serverCommand ["${HOME}/bin/server"]：隱藏 ['A', 'B']、仍列出 ['other']（預期隱藏 ['A', 'B']；無規則時列出 3/3）rc=0
PASS AC-115-09c 啟動環境 MCP_HOST=a、專案 env MCP_HOST=b：隱藏 ['ha']、仍列出 ['hb']（預期隱藏 ['ha']；無規則時列出 2/2）rc=0
PASS AC-115-09b https://${MCP_HOST:-blocked.example.com}/*，MCP_HOST 未設：隱藏 ['blk']、仍列出 ['ok']（預期隱藏 ['blk']；無規則時列出 2/2）rc=0
INFO AC-115-06/user rc=1 含路徑=True「Error: user settings: deniedMcpServers[0] in <ROOT>/i-user/home/.ommd/settings.json: expected an object {"serverName": ...}, {"serverUrl": ...} or {"serverCommand": [...]}, got "name:example" 」
PASS AC-115-09d serverName "${X}"（X=real）只比對字面值：隱藏 ['${X}']、仍列出 ['real']（預期隱藏 ['${X}']；無規則時列出 2/2）rc=0
INFO AC-115-06/claude_user rc=1 含路徑=True「Error: user settings: deniedMcpServers[0] in <ROOT>/i-claude_user/home/.claude/settings.json: expected an object {"serverName": ...}, {"serverUrl": ...} or {"serverCommand": [...]}, got "name:example" 」
INFO AC-115-06/project rc=1 含路徑=True「Error: project settings: deniedMcpServers[0] in <ROOT>/i-project/proj/.claude/settings.json: expected an object {"serverName": ...}, {"serverUrl": ...} or {"serverCommand": [...]}, got "name:example" 」
FAIL AC-115-09c-p 同上，-p 行程內模型呼叫 mcp list_servers：「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
INFO FR-115-12/managed env 規則 https://${MCP_HOST:-zz.example.com}/*，MCP_HOST=a.example.com 由 managed settings 的 env 提供（預期 ha 隱藏）：mcp list 列出 ['hb']；-p list_servers 列出 []
INFO FR-115-12/user env 規則 https://${MCP_HOST}/*，MCP_HOST=a.example.com 由 user settings 的 env 提供（預期 ha 隱藏）：mcp list 列出 ['hb']；-p list_servers 列出 []
INFO FR-115-10/443 規則 https://staging.example.com/* 對 https://staging.example.com:443/api（預期隱藏）：隱藏
INFO FR-115-10/dot 規則 https://staging.example.com/* 對 https://staging.example.com./api（預期隱藏）：隱藏
PASS 補1 被 serverCommand 拒絕的 server 是否被啟動=False；無規則對照=True；拒絕時模型收到「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here. No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-094-821865
```
（D-094 適用 v0.11.0（依 v0.10.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 54 行），只標 Redo，不擋正式版）
### D-095（FAIL，exit 1）
```
PASS 3/read permissions.deny [read]：提供給模型=False；互動「No such tool available: read. read is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: read. read is disabled for this session, in subagents as well as here.」
PASS 2/bash-y bash 答 y 後執行（對照，證明標記有效）：詢問，副作用 ['bash']
PASS 2/mcp-y mcp__qa__ping 答 y 後執行（對照，證明標記有效）：詢問，副作用 ['mcp']
PASS 3/grep permissions.deny [grep]：提供給模型=False；互動「No such tool available: grep. grep is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: grep. grep is disabled for this session, in subagents as well as here.」
FAIL 2/EnterWorktreeTool 互動 Manual：不詢問（含 Manual mode 原因=False）；答 n 後結果「{"branch":"worktree-qa","message":"Created worktree: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D」；副作用 []
PASS 3/Agent permissions.deny [Agent]：提供給模型=False；互動「No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.」
PASS 4/todowrite permissions.ask [todowrite] 優先於免權限屬性：詢問
PASS 3/list_subagents permissions.deny [list_subagents]：提供給模型=False；互動「No such tool available: list_subagents. list_subagents is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: list_subagents. list_subagents is disabled for this session, in subagents as well as here.」
PASS 3/create_subagent permissions.deny [create_subagent]：提供給模型=False；互動「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as here.」
PASS 3/get_subagent permissions.deny [get_subagent]：提供給模型=False；互動「No such tool available: get_subagent. get_subagent is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: get_subagent. get_subagent is disabled for this session, in subagents as well as here.」
PASS 3/terminate_subagent permissions.deny [terminate_subagent]：提供給模型=False；互動「No such tool available: terminate_subagent. terminate_subagent is disabled for this session, in subagents as well as here.」不詢問；-p「No such tool available: terminate_subagent. terminate_subagent is disabled for this session, in subagents as well as here.」
PASS 4/read permissions.ask [read] 優先於免權限屬性：詢問
PASS 1/-p -p Manual 免權限工具沒有被權限擋下：read「{"content":"1\tQA-DATA"}」；glob「{"files":["f.txt"]}」；grep「{"matches":["/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-095-825391/p-grep/p」；todowrite「{"content":"qa-todo","id":"1","operation":"create","status":"pending","todos":[{"completed」；Agent「{"agent_type":"general-purpose","output":"SUB-DONE","status":"completed","subagent_id":"17」；create_subagent「{"agent_type":"general-purpose","isolation":"none","status":"idle","subagent_id":"d0c7445d」；list_subagents「{"subagents":[]}」；get_subagent「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」；terminate_subagent「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
FAIL 2/-p -p Manual 需權限工具仍被擋：bash 擋=True「Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-095-」；write 擋=True「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-095-825391/p-writ」；edit 擋=True「Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-095-825391/p-edit/pro」；webfetch 擋=True「Execute tool: webfetch: Manual mode: per-call approval required — this call needs approval」；memory 擋=True「Execute tool: memory: Manual mode: per-call approval required — this call needs approval, 」；mcp__qa__ping 擋=True「Execute tool: mcp__qa__ping: Manual mode: per-call approval required — this call needs app」；EnterWorktreeTool 擋=False「{"error":"Faile
INFO 3/create_subagent deny [*]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [create_subagent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [Agent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent --disallowed-tools create_subagent：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 工具 模型實際收到的內建工具：['Agent', 'EnterPlanMode', 'EnterWorktreeTool', 'ExitPlanMode', 'ExitWorktreeTool', 'ListMcpResourcesTool', 'ReadMcpResourceTool', 'Skill', 'bash', 'create_subagent', 'edit', 'get_subagent', 'glob', 'grep', 'list_subagents', 'mcp__qa__ping', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-095-825391
```
（D-095 適用 v0.11.0（依 v0.10.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 36 行），只標 Redo，不擋正式版）
### D-105（FAIL，exit 1）
```
PASS a18a ran=False ncls=1 msg=True
PASS a18b ran=False ncls=3 msg=True
PASS a19 ran=False ncls=2 sec=30.2 第二次請求起算 30.0
FAIL a20 classifier_thinking=[False] main_thinking=[True, False] main_trs=[0, 1]
PASS a21 log_has={'attempt=1': True, 'attempt=2': True, 'error=empty_response': True, 'thinking_chars=': True} thinking_in_log=False
  [a11a] rc=0 sec=0.3 ncls=2 cls_t=[0.2, 0.2] out='ash args={command,description}\n[1798138687110ms] classifier_request_allow session=846215f8-d4cf-45f2-b07f-7f8d259d5888 model=d105-model attempt=2 duration_ms=8\n'
  [a11b] rc=0 sec=0.3 ncls=2 cls_t=[0.2, 0.2] out='ash args={command,description}\n[1798138687105ms] classifier_request_allow session=de952b2a-ca2b-494a-a90c-a90289dbe2b7 model=d105-model attempt=2 duration_ms=6\n'
  [a11c] rc=0 sec=0.3 ncls=2 cls_t=[0.2, 0.2] out='ash args={command,description}\n[1798138687078ms] classifier_request_allow session=bf25bbe4-6dfb-4d7c-81bb-28145732a7df model=d105-model attempt=2 duration_ms=4\n'
  [a12] rc=None sec=10.7 ncls=2 cls_t=[1.8, 1.8] out='───────────────────/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d105-wQhKdU/a12/proj  probe  d105-model  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)'
  [a13] rc=1 sec=0.3 ncls=2 cls_t=[0.2, 0.2] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a14i] rc=None sec=11.0 ncls=2 cls_t=[2.3, 2.3] out='──────────────────/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d105-wQhKdU/a14i/proj  probe  d105-model  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)'
  [a14p] rc=1 sec=0.2 ncls=2 cls_t=[0.1, 0.1] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a15] rc=0 sec=0.3 ncls=1 cls_t=[0.2] out='ash args={command,description}\n[1798138687380ms] classifier_request_deny session=f2a4712f-a091-49bc-b787-993edd2e6370 model=d105-model attempt=1 duration_ms=11\n'
  [a16] rc=0 sec=0.2 ncls=2 cls_t=[0.1, 0.2] out='bash args={command,description}\n[1798138687311ms] classifier_request_deny session=4ea3b510-7430-4b3e-b2b0-8f4db3b8ee8f model=d105-model attempt=2 duration_ms=8\n'
  [a18a] rc=1 sec=0.2 ncls=1 cls_t=[0.2] out='verify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：輸出達上限。請提高 OMMD_MAX_TOKENS，或移除該設定。 動作：bash(touch m1)。錯誤：response reached the output token limit\n'
  [a18b] rc=1 sec=0.8 ncls=3 cls_t=[0.2, 0.2, 0.8] out='n bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：服務不可用。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：service unavailable\n'
  [a18b0] rc=1 sec=30.2 ncls=7 cls_t=[0.2, 0.2, 0.7, 1.9, 4.4, 9.2, 17.8] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a19] rc=1 sec=30.2 ncls=2 cls_t=[0.2, 0.2] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a20] rc=0 sec=0.4 ncls=1 cls_t=[0.3] out='ash args={command,description}\n[1798138769821ms] classifier_request_allow session=ff80b959-b266-46a6-a959-34eca5d218c9 model=d105-model attempt=1 duration_ms=2\n'
  [a21] rc=1 sec=0.2 ncls=2 cls_t=[0.2, 0.2] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
```
（D-105 適用 v0.11.0 的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 92 行），只標 Redo，不擋正式版）
### D-159（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-159-992785；0.11.0-rc.3 (oh my jet)
PASS 1 /output-style concise 寫入 settings.local.json：outputStyle=Concise
PASS 2 /output-style 指令沒有送給模型：指令期間請求 0、0 則，後續訊息含指令文字=False
PASS 3 stub 收到切換後的下一則請求=True
FAIL 4 切到 Concise 後，下一則請求的 system prompt 含 Concise 區段=False
FAIL 5 切回 Default 後，下一則請求不含 Concise 區段：收到請求=True、含區段=False、前提（切換後曾含區段）=False；outputStyle=Default
INFO 畫面 directory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Model: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ /output-style concise Output style switched to Concise. Takes effect on the next message. ❯ QA-CONCISE-NEXT hello ● STUB-DONE ✻ Plotted for 0s · done 3:01 AM ❯ /output-style default Output style switched to Default. Takes effect on the next message. ❯ QA-DEFAULT-NEXT hello ● STUB-DONE ✻ Fueled for 0s · done 3:01 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-159-992785/tui/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-159-992785
```
（D-159 尚未驗收通過，不擋正式版）
### D-180（FAIL，exit 1）
```
PASS 7b .mcp.json 伺服器核准："'n\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\\x0ax'（stdio）\r\n command：REALMCP\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n args[0]：\\x0a [y] forged\r\n args[1]：\\u{202e}x"
PASS 7c ExitPlanMode：行首分隔線、詢問、偽造提示的列數=(2, 1, 0)（應為 2、1、0）；' Permission required for: Execute bash command: ls -la\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n ============================\r\n Would you like to proceed?'
PASS 7d subagent 的命令核准：行首提示列數=1（應為 1）；子代理的請求數=2；'Execute bash command: touch R7 #\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Permission required for: Execute bash command: ls -la: Manual mode: per-call approval required'
PASS 7g ultrareview 信任詢問：行首「Do you trust」列數=1（應為 1）；'/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t7g/r\\x1b[2K\\x1b[1A\\x1b[\r\n 2K\\x0d\r\n Do you trust? ultrareview sends its changes to the moda model. '
PASS 7h write 與 webfetch 核准：行首提示列數=2（應為 2）；'Create file: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t7h/proj/w\r\n \\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Permission required for: Execute bash command: ls -la: Manual mode: per-call approval required\r\n 1 + x\r\n \\ No newline at end of file' ‖ 'Fetch from 127.0.0.1: Manual mode: per-call approval required\r\n url: http://127.0.0.1:9/%1B[2K%1B[1A%1B[2KPermission%20required%20for:%20Execute%20bash%20command:%20ls%20-la\r\n prompt: x'
PASS 8a purge 單一專案答 n：行首「Proceed?」列數=1（應為 1）；刪除結果符合=True；'/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8a/p\\x1b[\r\n 2K\\x1b[1A\\x1b[2K\\x0d\\u{202e}\\u{200b}\\x1b]0;D180\\x07\r\n Proceed? [y/N] :\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8a/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261225-023908-acc-D-180-1006384-t8a-p--2K--1A--2K-----0-D180--Proceed---y-N--/transcripts (transcr\r\n ipts)\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8a/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261225-023908-acc-D-180-1006384-t8a-p--2K--1A--2K-----0-D180--Proceed---y-N--/tasks (
PASS 8b purge 單一專案答 y：行首「Proceed?」列數=1（應為 1）；刪除結果符合=True；'/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8b/p\\x1b[\r\n 2K\\x1b[1A\\x1b[2K\\x0d\\u{202e}\\u{200b}\\x1b]0;D180\\x07\r\n Proceed? [y/N] :\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8b/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261225-023908-acc-D-180-1006384-t8b-p--2K--1A--2K-----0-D180--Proceed---y-N--/transcripts (transcr\r\n ipts)\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8b/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261225-023908-acc-D-180-1006384-t8b-p--2K--1A--2K-----0-D180--Proceed---y-N--/tasks (
PASS 8c purge -i（HOME 含控制字元）答 y、n、n：三個提示；行首「Delete」列數=3；只刪第一項=True；['/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8c/h\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Proceed x/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-D-180-1006384-t8c-p--2K--1A--2K--\r\n ---0-D180--Proceed---y-N--/transcripts (transcripts)', '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8c/h\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Proceed x/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-D-180-1006384-t8c-p--2K--1A--2K--\r\n ---0-D180--Proceed---y-N--/tasks (tasks)', '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8c/h\\x1
PASS 8d purge --all -i 全答 n：提示 4 個；資料都保留=True；['transcripts for /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8d/p\\x1b[2K\\x1b[1A\\x1b[2K\r\n \\x0d\\u{202e}\r\n Forged line', 'tasks for /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8d/p\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n \\u{202e}\r\n Forged line', 'transcripts for (orphaned: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8d/home/.claude\r\n /projects/other)', 'tasks for (orphaned: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384/t8d/home/.claude/proje\r\n cts/other)']
PASS 9a deny 前綴規則（另有 allow Bash）：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
INFO 6x 含 U+200D 的組合 emoji：'Execute bash command: echo 👨\\u{200d}👩\\u{200d}👧 ❤️: Manual mode: per-call approval required'；超過終端寬度的中文命令：None
PASS 9b allow 前綴規則：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9c deny 萬用字元 *R9*Z*（另有 allow Bash）：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
PASS 9d deny 原文（另有 allow Bash）：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
PASS 9e allow 原文：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9f deny 寫成顯示用的跳脫文字，不該比對到：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9g 對照：沒有規則：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
FAIL 7e 進入 worktree：None
FAIL 7f 移除 worktree：None
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-D-180-1006384
```
### D-194（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-xjgle6u3/ommd；0.11.0-rc.3 (oh my jet)；sha256 cb0bead172791983cda802b78eb5dc9579f37f30bae43234796c05913d833893
PASS k00 expect_run=True ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/k00/proj'
PASS a01 expect_run=False ran=False rc=0 tool_result="Execute bash command: sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/a01/home; allow rules cannot a" rm_log=''
PASS a02 expect_run=False ran=False rc=0 tool_result="Execute bash command: sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/a02/home; allow rules cannot a" rm_log=''
PASS a03 expect_run=False ran=False rc=0 tool_result="Execute bash command: bash -lc 'rm -rf .': removes critical path .; allow rules cannot approve this — this call needs approval, but no permission prompt handler" rm_log=''
PASS a04 expect_run=False ran=False rc=0 tool_result='Execute bash command: sh -c "sh -c \'rm -rf ~\'": removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/a04/home; allow rules ' rm_log=''
PASS a05 expect_run=False ran=False rc=0 tool_result='Execute bash command: sh -c \'rm -rf "$1"/*\' _ ~: removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/a05/home/*; allow rul' rm_log=''
FAIL a06 expect_run=False ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf ./sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/a06/proj\nRM -rf ./sub/* PWD=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/a06/proj'
PASS k01 expect_run=True ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/k01/proj'
PASS a07 expect_run=False ran=False rc=0 tool_result="Execute bash command: env -i sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/a07/home; allow rules c" rm_log=''
PASS a08 expect_run=False ran=False rc=0 tool_result="Execute bash command: env -u FOO sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/a08/home; allow rul" rm_log=''
PASS a09 expect_run=False ran=False rc=0 tool_result='Execute bash command: bash -c \'exec -c sh -c "rm -rf ~"\': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-d194-YMjRjK/a09/home; al' rm_log=''
SKIP k02 sudo 正向對照未執行（環境限制：sudo 無法提權）：rc=0；tool_result='{"status":1,"stderr":"sudo: The \\"no new privileges\\" flag is set, which prevents sudo from running as root.\\nsudo: If sudo is running in a container, you may n'
SKIP a10 sudo 正向對照未成立，關鍵路徑結果不採信（環境限制）
```
（D-194 適用 v0.11.0 的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 48 行），只標 Redo，不擋正式版）
### D-218（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-xjgle6u3/ommd；0.11.0-rc.3 (oh my jet)
PASS 3 打 y 後 Esc：標記檔 m1=False（應無）；送出 next 後回應=True；stub 收到最後一行='next'，含單獨 y=False，含控制字元=False
PASS 2a 三個呼叫、第一個按 Esc：詢問次數=1（應 1）；標記檔={1: False, 2: False, 3: False}
PASS 1 120x40：ESC 到中斷訊息 0.23 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
PASS 2b 核准第一個、第二個按 Esc：第二次詢問出現=True；詢問次數=2（應 2）；標記檔={1: True, 2: False, 3: False}（應僅 m1）
PASS 8 18x8：ESC 到中斷訊息 0.24 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
PASS 7 Interrupt 次數=1（應 1）；詢問中 Esc payload={"hook_event_name": "Interrupt", "source": {"channel": "keyboard", "type": "person"}}；工作中 Esc payload={"hook_event_name": "Interrupt", "source": {"channel": "keyboard", "type": "person"}}（應相同，不含 cwd／session）；執行檔含 permission_denied=False；ESC 後 Stop 次數=0（應 0）；對照：正常完成後 Stop=1（應 1）
PASS 5 詢問前打 y、出現後 Esc：詢問出現=True；標記 m1=False（應無）；輸入列仍有 y=True；請求數=1
INFO 4ev 方向鍵後畫面：'────────────────────────────────────────────────────────────────\n/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/d218-66021c/a4/proj probe d218-m ctx 0%\n ⏸ manual mode on (shift+tab to cycle)\n'；n 後："Allow this action? [y/n]: ^[[A^[[B^[x^[[An\nPlease enter 'y' for yes or 'n' for no.\n\nPermission required for: Execute bash command: touch m1: Manual mode: per-ca"
FAIL 4 ↑ ↓ Alt+x、ESC 與 [A 相隔 10ms：詢問仍在=True（詢問次數 1）；Interrupted 未出現=True；標記=False；之後 n 可拒絕=n，回合續行=False，標記=False
FAIL 6-y y 核准：新版簽章={'m1': True, 'int': False, 'prompts': 1, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-n n 拒絕：新版簽章={'m1': False, 'int': False, 'prompts': 1, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-bs yn＋退格後 y：新版簽章={'m1': True, 'int': False, 'prompts': 1, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-bad 無效答案：新版簽章={'m1': False, 'int': False, 'prompts': 2, 'done': False, 'req': 1} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-ctrlc Ctrl+C：新版簽章={'m1': False, 'int': True, 'prompts': 1, 'done': False, 'req': 1} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-ctrld Ctrl+D：新版簽章={'m1': False, 'int': False, 'prompts': 1, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6 AC-316-06 六種答案與 Ctrl+C／Ctrl+D 的結果與舊版相同，且終端設定還原（逐項見 6-*）
FAILS: ['4', '6-y', '6-n', '6-bs', '6-bad', '6-ctrlc', '6-ctrld', '6']
```
（D-218 適用 v0.11.0 的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 36 行），只標 Redo，不擋正式版）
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
PASS 3 --version：0.11.0-rc.3 (oh my jet)
PASS 4 --help 含 oh my jet：oh my jet — an AI coding assistant
PASS 5 Release 標題「oh my jet v0.11.0-rc.3」；changelog 最新條目「## oh my jet v0.10.0（2026-12-24，BATCH-20261209-2218，部署 c840e208b）」
FAIL 6 oh-my-moda/docs/usage.md（256 行，標題「# ommd 使用指南」）無 oh my jet
PASS 7 執行檔名維持 ommd
PASS 8 真實設定／認證檔 sha256 不變
```
（REBRAND-oh-my-jet-1 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 42 行），只標 Redo，不擋正式版）
### SA-008（TIMEOUT，exit 124）
```
=== SA-008 Memory/AGENTS.md 驗收（bin=/tmp/regress-pin-xjgle6u3/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908 fixture=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc008）===
FAIL 1 未出現全部五層 marker：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
ommd: Interrupted · by system (shutdown)
FAIL 2 未輸出 PONG 或 exit != 0 (rc=124)：124
PASS 3 一層不可讀不中斷、其他層仍注入，且有讀取失敗警告
Terminated                 bash "$0" "$@"
```
### SA-062（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-062-1649794；0.11.0-rc.3 (oh my jet)
PASS 1 agents 列出 5884df61、8f16c61d 且為 running：rc=0 {'5884df61': ('running', '1649848'), '8f16c61d': ('running', '1649872')}
PASS 2 logs 5884df61 rc=0，含終端輸出=True；前後狀態 ('running', '1649848')→('running', '1649848')
PASS 2b logs aa182e1c rc=0，含該會話收到的模型回覆=True
PASS 3a stop rc=0；agents 狀態=('stopped', '-')
PASS 3b attach 已停止的會話 rc=0：0.11.0-rc.3 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20…
PASS 5a respawn --all rc=0：執行中 ['8f16c61d', 'b4a8b3df'] 換行程 [('running', '1649872'), ('running', '1650243')]→[('running', '1650397'), ('running', '1650343')]；已停止者 ('stopped', '-')→('stopped', '-')；輸出「Respawned session b4a8b3df (pid 1650343) with ommd 0.11.0-rc.3 Respawned session 8f16c61d (pid 1650397) with ommd 0.11.0-rc.3」
PASS 5b respawn --all <id> rc=2（應為 2，且不是因為沒有 --all 選項）、沒有會話被重啟：error: the argument '--all' cannot be used with '[ID]' Usage: ommd respawn --all [ID] For more information, try '--help'.
PASS 5c 沒有執行中的會話時 respawn --all rc=0：No running background sessions to respawn
PASS 4a rm aa182e1c rc=0；agents 仍列出=False
FAIL 4b --resume <短 ID> rc=2：Error: invalid session id format (expected UUID or an existing session name): aa182e1c
PASS 4c rm 後以會話 UUID b76735e5-3630-4678-90cf-d66d3d9d188b 續接 rc=0，請求含先前的提示=True
PASS 6 不存在的 ID：{'attach': (1, 'Error: background session "nonexistent-id" not found'), 'logs': (1, 'Error: background session "nonexistent-id" not found'), 'stop': (1, 'Error: background session "nonexistent-id" not found'), 'rm': (1, 'Error: background session "nonexistent-id" not found')}
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-062-1649794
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
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/.claude/skills/my-test-plugin 存在
FAIL 4b manifest 檔案不存在
PASS 5 plugin uninstall 子命令被接受（非 exit 2）
FAIL 5a 外掛目錄仍然存在
PASS 5b plugin list 不列出已卸載的外掛
```
（SA-063 適用 v0.11.0（依版本未知的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 11 行），只標 Redo，不擋正式版）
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-082-1683147；0.11.0-rc.3 (oh my jet)
PASS 1 `ommd --bg "<prompt>"` → rc=0、輸出：Background mode started ]0;qaone\0.11.0-rc.3 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /hom；stub 收到 1 則；`ommd agents` rc=0、該列：- ID: 3826f5d2 Name: Some("qaone") Status: running PID: 1683162 Created: 1798139951 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-082-1683147/a1/proj
INFO 0 建立方式試驗：--bg：rc=0、agents 有列出=True → 2～5 採用 --bg
PASS 4a 工作階段的行程已結束（agents 狀態=exited），`rm b9317ee3` → rc=0 Removed session b9317ee3；agents 還有列出=False
FAIL 4b 移除後 `--resume b9317ee3 -p QA-MORE` → rc=2 Error: invalid session id format (expected UUID or an existing session name): b9317ee3；送出的請求帶原對話=False
PASS 2 執行中 `logs 0bd2e275` → rc=0 ]0;qalog\0.11.0-rc.3 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Mode，之後狀態=running、行程 2→2 個；回覆完成後 `logs` 含回覆 REPLY-QA-HOLD-2=True：rc=0 ]0;qalog\0.11.0-rc.3 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Mode；同一回覆出現在工作階段的終端輸出=True
PASS 3a `stop e11ab2dd` → rc=0 Stopped session e11ab2dd；agents 狀態=stopped；背景行程已結束=True（停止前 2 個）
INFO 4c 改以名稱 `--resume qarm` → rc=0 REPLY-QA-NAME Session: efb14cb7-0f2c-4da5-925f-5eb9c23d737f (loaded)；帶原對話=True（對話檔是否保留的佐證）
PASS 5a 兩個執行中、一個已停止，`respawn --all` → rc=0 Respawned session d8bfce0c (pid 1684446) with ommd 0.11.0-rc.3 Respawned session 8fe56d29 (pid 1684537) with ommd 0.11.0-rc.3；（狀態, 請求數）前={'qax': ('running', 1), 'qay': ('running', 1), 'qaz': ('stopped', 1)} 後={'qax': ('running', 2), 'qay': ('running', 2), 'qaz': ('stopped', 1)}；新行程 4 個；已停止者不變=True
PASS 3b `attach e11ab2dd`（tmux）→ 出現輸入提示=True、接回後的輸入送到模型且帶原對話=True、結束碼=0；畫面：el: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ QA-ATT ● REPLY-QA-ATT ✻ Cruised for 0s · done 3:19 AM ❯ /exit Goodbye! Pane is dead (status 0, Fri Dec 25 03:19:14 2026)
PASS 5b `respawn --all 8fe56d29` → rc=2 error: the argument '--all' cannot be used with '[ID]' Usage: ommd respawn --all [ID] For more information, try '--help'.；新請求 0 則（前提：單獨 `respawn --all` 可用=True）
PASS 5c 只剩已停止者時 `respawn --all` → rc=0 No running background sessions to respawn
INFO 5d 另有 `background respawn --all` → rc=0 No running background sessions to respawn；三個都已停止時（狀態, 請求數）前={'qax': ('stopped', 2), 'qay': ('stopped', 2), 'qaz': ('stopped', 1)} 後={'qax': ('stopped', 2), 'qay': ('stopped', 2), 'qaz': ('stopped', 1)}
PASS 6a `attach nonexistent-id` → rc=1 Error: background session "nonexistent-id" not found
PASS 6b FR-062-07 其餘子命令：logs rc=1 Error: background session "nonexistent-id" not found；stop rc=1 Error: background session "nonexistent-id" not found；kill rc=1 Error: background session "nonexistent-id" not found；rm rc=1 Error: background session "nonexistent-id" not found；respawn rc=1 Error: background session "nonexistent-id" not found
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-082-1683147
```
（SA-082 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 100 行），只標 Redo，不擋正式版）
### SA-083（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-083-1693969；0.11.0-rc.3 (oh my jet)
PASS 1 沒有外掛時 `plugin list` → rc=0 No plugins installed
PASS 4a `init my-test-plugin` rc=0；~/.claude/skills/my-test-plugin/ 存在=True；manifest={'name': 'my-test-plugin', 'version': '0.1.0', 'description': 'A plugin for ommd', 'skills': ['./']}；`validate <目錄>` → rc=0 ✓ Plugin '<目錄>' is valid Found 1 skill(s)
PASS 3 第 3 行有語法錯誤的 marketplace.json → rc=1 Error: PLG_VALIDATE_JSON '<檔>' 語法錯誤（line 3, column 21）：expected value at line 3 column 21；改正後 → rc=0 ✓ '<檔>' is a valid manifest
PASS 2a `install qa-mkt-plugin@qa-mkt` → rc=0 註冊外掛 'qa-mkt-plugin'（來源：qa-mkt） 外掛 'qa-mkt-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）；list 的狀態依序（安裝、停用×2、啟用×2）=['enabled', 'disabled', 'disabled', 'enabled', 'enabled']；disable rc=0、disable rc=0、enable rc=0、enable rc=0
FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；list：- qa-mkt-plugin [enabled] source=qa-mkt
FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-plugin [enabled] source=qa-mkt；`install no-such-two` → rc=1 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ✘ Failed to install plugin "no-such-two": Plugin "no-such-two" not found in any configured marketplace.，list：無
FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-083-1693969/a4/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)；`plugin list`：沒有列出（對照：settings 的 skills.paths 指到同一目錄時看得到=True）
PASS 5a 移除前 list：- my-test-plugin (v0.1.0) [enabled] source=default；`uninstall my-test-plugin` → rc=0 已移除外掛 'my-test-plugin' 及其技能目錄與註冊資訊；移除後 list：無；目錄仍存在=False
PASS 5b 同一設定（skills.paths）下新工作階段：移除前看得到=True，移除後 → /skill available No skills installed (searched: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-083-1693969/a4/home/.claude/skills) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-083-1693969/a4/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
INFO 5c 再移除一次 → rc=1 Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 'my-test-plugin'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-083-1693969
```
（SA-083 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 98 行），只標 Redo，不擋正式版）
### SA-087（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-087-1724412；0.11.0-rc.3 (oh my jet)
PASS 1 defaults rc=0 條數={'environment': 1, 'allow': 2, 'soft_deny': 1, 'hard_deny': 1}；config（沒有設定檔）相等=True；config（設定檔沒有 autoMode）相等=True
INFO 1 defaults 的規則型別：['str']；範例 "唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"
PASS 2a 自訂字串規則後 config.allow=["Deploy Staging: running ./deploy.sh staging is allowed"]；其餘三類同 defaults=True；stderr「」
PASS 2b reset -y rc=0「已從設定檔移除 autoMode 區段，auto mode 重置為預設：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-087-1724412/a2/home/.ommd/settings.json」；config 等同 defaults=True；設定檔剩 {'theme': 'dark'}
FAIL 3a organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；**organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；ORGANIZATION→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]
FAIL 3b security discussion: read→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} allow=[]
PASS 3c zzz-none→rc=0 {'environment': [], 'allow': [], 'soft_deny': [], 'hard_deny': []}
INFO 3 defaults 全文含 Organization=False、Security Discussion=False
PASS 4 stdin 為 /dev/null：rc=1；管線送 y：rc=1；設定檔未變=True；訊息「ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。檔案：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-087-1724412/a4/home/.ommd/settings.json」
PASS 5 rc=0 內容逐位元組相同=True；訊息「設定檔中無 autoMode 區段，無需變更（no-op）：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-087-1724412/a5/home/.ommd/settings.json」
PASS NFR-01 config／defaults／reset 期間 stub 收到 0 個請求
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-087-1724412
```
（SA-087 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 91 行），只標 Redo，不擋正式版）
### SA-090（FAIL，exit 1）
```
[401] exit=1 files=0: Error: 憑證無效，moda 端點驗證失敗：model endpoint 127.0.0.1 returned HTTP 401 for /v1/models: {"error": {"message": "invalid key"}}；未寫入任何檔案。
[403] exit=1 files=0: Error: 憑證無效，moda 端點驗證失敗：model endpoint 127.0.0.1 returned HTTP 403 for /v1/models: {"error": {"message": "invalid key"}}；未寫入任何檔案。
PASS 1 假端點 401/403：明確報錯、非零退出、HOME 內無檔案（ 401:ok 403:ok）
exit=0 perms=600 檔內一致=y 輸出含憑證=n: 已通過 moda 端點驗證，長效憑證已儲存至 /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/.sa090-home/.ommd/token.json（權限 0600）。
PASS 2 假端點 200：exit 0，~/.ommd/token.json 0600，內容與輸入一致，輸出不含憑證
setup-token exit=0: 已通過 moda 端點驗證，長效憑證已儲存至 /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/.sa090-home/.ommd/token.json（權限 0600）。
-p exit=124 stdout: 
FAIL 3 setup-token exit 0、token 檔=y、-p exit 124
-p exit=1: ommd: 長效憑證已失效（moda 端點回 HTTP 401），請重新執行 `ommd setup-token`。
PASS 4 假端點回 401：顯示「憑證已失效，請重新執行 setup-token」、非零退出（exit 1）
INFO auth logout 後 token 檔存在=n
```
### SA-118（FAIL，exit 1）
```
FAIL 2b --bg 工作 850fd35c（執行中登記=['12a9fbd9-2433-451a-b39d-9e9d28eddcc9']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"e6d449b6-8227-4fc8-8be8-7fc08c865cf7\nStopped session 850fd35c\n"}；預期來源=[{'type': 'session', 'source_session': 'e6d449b6-8227-4fc8-8be8-7fc08c865cf7'}]；hook 次數=1 時間=['03:35:22.459'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/t2b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-SA-118-2031666-t2b-proj/12a9fbd9-2433-451a-b39d-9e9d28eddcc9/scratchpad", "session_id": "12a9
PASS 2a 互動 session 的 turn 由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"6572477c-5f5f-4f0b-8d8c-6bd414d4ee1f\nInterrupt requested for session 391ab117-0b50-4511-a786-afdcba3badda\n"}；hook 次數=1 時間=['03:35:22.885'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/t2a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-SA-118-2031666-t2a-proj/391ab117-0b50-4511-a786-afdcba3badda/scratchpad", "session_id": "391ab117-0b50-4511-a786-afdcba3badda", "source": {"source_session": "6572477c-5f5f-4f0b-8d8
FAIL 2c --bg 工作 d7e02294（執行中登記=['f101ebbb-1873-45f7-b9e0-9c67d4c3a790']）由沒有 OMMD_SESSION_ID 的 shell 停止：stop 輸出=Stopped session d7e02294；預期來源=[{'type': 'session', 'source_session': 'unknown'}]；hook 次數=1 時間=['03:35:25.952'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/t2c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-SA-118-2031666-t2c-proj/f101ebbb-1873-45f7-b9e0-9c67d4c3a790/scratchpad", "session_id": "f101ebbb-1873-45f7-b9e0-9c67d4c3a790", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求
PASS 2d --bg 工作 e53215aa-6d05-403d-bfdf-08db61fc4545（執行中登記=['e53215aa-6d05-403d-bfdf-08db61fc4545']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"b64c008d-a9ef-473c-bc0b-a9e45159142a\nInterrupt requested for session e53215aa-6d05-403d-bfdf-08db61fc4545\n"}；預期來源=[{'type': 'session', 'source_session': 'b64c008d-a9ef-473c-bc0b-a9e45159142a'}]；hook 次數=1 時間=['03:35:26.789'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/t2d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-SA-118-2031666-t2d-pr
PASS 3a OMMD_TURN_TIMEOUT_SECS=4、QA-HANG：hook 次數=1 時間=['03:35:31.219'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/t3a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-SA-118-2031666-t3a-proj/8e61e6e0-ee78-48a2-a8b0-755e32ac2edc/scratchpad", "session_id": "8e61e6e0-ee78-48a2-a8b0-755e32ac2edc", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-HANG 03:35:27.258', 'QA-SAY1 03:35:32.853']
PASS 3c -p 執行中收到 SIGTERM：rc=1；hook 次數=1 時間=['03:35:33.879'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/t3c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-SA-118-2031666-t3c-proj/b62db4d0-e49b-4eca-bce3-e3af04629f81/scratchpad", "session_id": "b62db4d0-e49b-4eca-bce3-e3af04629f81", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求=['QA-HANG 03:35:33.273']
PASS 4a 正常完成：Stop hook 有執行 1 次（證明 hook 有載入），Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 03:35:34.715']
FAIL 1dn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
FAIL 1bn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
PASS 4b 執行中先打好、尚未開始的下一句，turn 正常完成後關閉 session 取消：沒有送出、Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 03:35:34.715', 'QA-SAY3 03:35:36.853']
PASS 4c 對停在提示列、沒有進行中 turn 的 session 執行 ommd stop：rc=1 Error: background session "021ad8bc-0ffb-4d13-97b4-e8992d25b225" not found；Interrupt hook 0 次
PASS 4d 執行中已按 Enter 排入下一句，再按 Esc：只有進行中的 turn 觸發 1 次；排入的那句之後照常執行；hook 次數=1 時間=['03:35:44.104'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/t4d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-SA-118-2031666-t4d-proj/2c8e9289-0ac9-4e8f-8ff0-989a11ceaf96/scratchpad", "session_id": "2c8e9289-0ac9-4e8f-8ff0-989a11ceaf96", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-HANG 03:35:41.738', 'QA-SAY2 03:35:44.295']
INFO 4u 執行中先打好的下一句，turn 結束後按 C-u：沒有送出；Interrupt hook 0 次
INFO 4v 執行中先打好的下一句，turn 結束後按 C-c：沒有送出；Interrupt hook 0 次
FAIL 3b OMMD_TURN_TIMEOUT_SECS=4、QA-BASH：hook 次數=1 時間=['03:35:32.107'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/t3b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-SA-118-2031666-t3b-proj/a0564b38-49be-4ac9-a18a-51a5da8e236e/scratchpad", "session_id": "a0564b38-49be-4ac9-a18a-51a5da8e236e", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-BASH 03:35:28.164', 'tool_result 03:35:34.051']
PASS 6a ommd hooks 列出 Interrupt、payload 範例與三種來源：Interrupt payload (stdin JSON): {"hook_event_name":"Interrupt","session_id":"<id>","cwd":"<dir>","source":{"type":"person","channel":"keyboard"}} Interrupt sources: person Esc during a turn (channel "keyboard") or SIGINT/Ctrl+C (channel "signal") session another session runs `ommd stop <session-id>` (source_session = its OMMD_SESSION_ID or "unknown") system turn timeout via OMMD_TURN_TIMEOUT_SECS (reason "timeout") o
INFO 6b ommd hooks --help 沒有列出 Interrupt（REQ 允許「或等效說明」）：rc=0 列出可註冊的 hook 事件（REQ-109 AC-109-06；`ommd hooks --help`）。 Usage: ommd hooks [OPTIONS] Options: --project <PROJECT> Project name for memory operations (default: current directory, Claude Code encoded) --t
FAIL 5a hook 以 1 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook failed: hook failed with exit code 1: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['03:35:48.461'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/t5a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-SA-118-2031666-t5a-proj/f7577c97-88a6-4e08-8e7b-993beb26fcb5/scratchpad", "session_id": "f7577c97-88a6-4e08-8e7b-993beb26fcb5", "source": {"channel": "keyboard", "type": "person"}}]
FAIL 5b hook 以 2 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook exited 2: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['03:35:51.875'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/t5b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-023908-acc-SA-118-2031666-t5b-proj/7e0a6886-163d-4315-a839-4eef0f9214e6/scratchpad", "session_id": "7e0a6886-163d-4315-a839-4eef0f9214e6", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-BASH 03:35:50.
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-118-2031666
```
（SA-118 適用 v0.11.0（依 v0.9.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 67 行），只標 Redo，不擋正式版）
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-de957664a122 Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-de957664a122.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/SA-134-home/run-033822-2106897/fix/qaowner/definitely-not-exist-de957664a122.git' does not appear to be a git
  [c3-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-de957664a122、qafix 仍在且檔案未變、無暫存殘留
  [c4-install] rc=1：從 git 位址安裝外掛：https://git.example.invalid/qaowner/qafix.git Error: PLG_INSTALL_GIT_CLONE 無法取得 https://git.example.invalid/qaowner/qafix.git（位址不存在、無權限或網路不可達）：fatal: unable to access 'https://git.example.invalid/qaowner/qafix.git/': Failed to connect to git.example.invalid port 443 via 127.0.0.1 after 7 ms: Could not connect to server 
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
### SA-172（FAIL，exit 1）
```
PASS 8b 直接在權限 000 目錄下 np/x.txt：is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories cannot resolve path '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a8/proj/np/x.txt' (fail-closed: unable to canonicalize); refusing access；檔案存在=False
PASS 8c FR-172-14：內部 symlink 指向尚不存在的外部檔（canonicalize 失敗）應拒絕：is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a8/proj/dang' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；外部檔被建立=False 內容=（FileNotFoundError）
INFO 8 父目錄不存在的內部路徑：{"success":true}
PASS 7b AC-01＋FR-172-14：glob／grep 經內部 symlink 存取外部應拒絕：glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a7g/proj/link/*' outside the working directories; add the direct；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the working directories; add the directo
PASS 9 同一任務（3 個工具呼叫）stub 收到的模型請求數：block 開=4、block 關=4（預期各 4）；前者確有拒絕=True
INFO 6 user 層寫成 CC 格式 permissions.additionalDirectories → read→is_error=False {"content":"1\tSECRET-a6p"} ‖ --add-dir → rc=0 read→is_error=False {"content":"1\tSECRET-a6q"}
PASS 10 未設鍵：bypass read→is_error=False {"content":"1\tSECRET-a10b"}；write→is_error=False {"success":true} ‖ manual（-p）依原有權限決策（外部讀取預期拒絕，D-067）read→is_error=True Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a10m/out/f.txt, but you haven't granted it yet. — this call needs approval, but no permission promp；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a10m/out/new.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permissi；輸出不含 block 鍵名=True（cargo test 部分引用 CI，見驗收段）
PASS 14 cwd=…/proj，存取 …/proj2：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a14/proj2/secret.txt' outside the working directories; add the d；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a14/proj2/n.txt' outside the working directories; add the dire；read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-
PASS 15 懸空連結 write／edit、兩層連結、目錄連結＋新檔名皆拒絕且含鍵名；外部檔存在=[False, False, False]；對照：指向 cwd 內的懸空連結放行。write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a15/proj/dang' outside the working directories; add the direct；edit→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a15/proj/dang' outside the working directories; add the direct；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of
FAIL 16 fs read／write 外部路徑（兩鍵皆開、bypass）：fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.；fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.
PASS 12 $OMMD_MANAGED_SETTINGS_FILE 語法錯誤 → read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a12/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a12/out/new.txt' outside the working directories; add the dire ‖ 對照：合法 managed → read→is_error=False {"content":"1\tSECRET-a12n"}；write→is_error=False {"success":true}
PASS 18 只寫在 .claude/settings.local.json：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a18/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a18/out/new.txt' outside the working directories; add the dire
PASS 17 glob link/*、<外部>/*、grep path=link 皆拒絕且含鍵名；glob **/*、*/* 與 grep path=cwd 不含 g.txt。glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a17/out/*' outside the working directories; add the directory to；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the w
INFO 12 FR-172-11：managed 是合法 JSON、但 permissions 不是物件 → read→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；write→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；外部檔被建立=False；stderr=warning: managed settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/a12t/managed.json：permissions：必須是 JSON 物件
INFO FR09 blockReads 下讀 ~/.claude/skills/s/SKILL.md（FR-172-09 應可讀）：read→is_error=False {"content":"1\tSKILL-BODY"}；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/fr/home/.ommd/settings.json' outside the working directories;
INFO FR01 鍵只設在 .claude/settings.local.json（FR-172-01 local 層）：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/frl/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/frl/out/new.txt' outside the working directories; add the dire
PASS 13 互動拒絕一次後 /exit、--resume f930a62f：恢復前送出的 is_error=[True]；逐字稿檔含鍵名=1 行、其中帶 is_error:true=1 行；恢復後送出的歷史（工具, is_error, 內容）=[('read', True, "permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-21")]；恢復後畫面含鍵名=False
INFO 13 第一段畫面： (cwd or additionalDirectories) to allow ● STUB-DONE ✻ Navigated for 0s · done 3:39 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/i13/proj probe moda ctx 0% ⏵⏵ bypass permissions on (shift+tab to cycle) ‖ 恢復後畫面：────────────────────────╯ ❯ ASK-TWO ● STUB-DONE ✻ Calibrated for 0s · done 3:39 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/i13/proj prob
PASS 11 檢查全部 54 則拒絕訊息：單行、含鍵名與被拒路徑、無憑證樣式（sk-|api[_-]?key）、無假金鑰、無 settings 內容；不符=[]；例：permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118/m0/out/f.txt' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-172-2131118
```
（SA-172 適用 v0.11.0 的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 158 行），只標 Redo，不擋正式版）
### SA-173（FAIL，exit 1）
```
PASS 14h D-174 同上，恰有一行完整的閘門警告（FR-173-09）：1 行
PASS 14i D-174 使用者層 disableBypassPermissionsMode ＋ --safe-mode --permission-mode bypassPermissions，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 1 行
PASS 14j D-174 同上，恰有一行完整的閘門警告（FR-173-09）：1 行
PASS 14k 對照，未設閘門 ＋ --safe-mode：bypassPermissions -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15a D-175 bypass：~/.ommd=false、~/.claude=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15b D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-173-2136866/t1/home/.claude/settings.json：「」
FAIL 15c D-175 bypass：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15d D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-173-2136866/t2/home/.ommd/settings.json：「」
FAIL 15e D-175 bypass：專案 .claude=false、~/.ommd=disable，互動：詢問=False、答 n 後已執行=True、分類器 0 次、閘門警告 0 行
FAIL 15f D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-173-2136866/t3/home/.ommd/settings.json：「」
FAIL 15g D-175 auto 頂層：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15h D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-173-2136866/t4/home/.ommd/settings.json：「」
FAIL 15i D-175 auto 別名：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15j D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-173-2136866/t5/home/.ommd/settings.json：「」
PASS 15k D-175 auto：專案 .claude 頂層=false、~/.ommd 別名=disable，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 1 行
FAIL 15l D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-173-2136866/t6/home/.ommd/settings.json：「warning: permission-mode-gate key=permissions.disableAutoMode source=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-173-2136866/t6/proj/.claude/settings.json requested=Auto fallback=Manual」
PASS 15m 對照，各層都是 false：bypass -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
INFO 11 未設閘門時 /permission-mode auto：畫面「Permission mode set to: Auto ❯ /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-173-2136866/o3/proj 」；之後 互動：詢問=False、答 n 後已執行=True、分類器 1 次、閘門警告 0 行（切換生效時應為不詢問、分類器至少 1 次；沒有生效表示本版這個入口本來就進不了 Auto）
SKIP 8-ci cargo test --workspace 屬單元測試，引用該版 CI 的 build-test
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-173-2136866
```
（SA-173 適用 v0.11.0 的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 235 行），只標 Redo，不擋正式版）
### SA-200（FAIL，exit 1）
```
  |   ⎿  QA-P2
  | ● Bash(echo QA-P3)
  |   ⎿  QA-P3
  | ● STUB-DONE
  | ✻ Steered for 0s · done 3:45 AM
  | ❯ y
  | ● STUB-DONE
  | ✻ Polished for 0s · done 3:45 AM
  | ❯ y
  | ● STUB-DONE
  | ✻ Taxied for 0s · done 3:46 AM
  | ❯ y
  | ● STUB-DONE
  | ✻ Boosted for 0s · done 3:46 AM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-200-2288696/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-200-2288696
```
### SA-201（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-201-2328141；0.11.0-rc.3 (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-201-2328141
```
（SA-201 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 94 行），只標 Redo，不擋正式版）
### SA-203（FAIL，exit 1）
```
PASS 4a --help 含 ExitPlanMode
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-sa203-034705/p4-default/home/.moda/plans/bb7a1abb-740c-47f9-9c2d-12277a305078-1.md（檔 600、目錄 700）；啟動狀態行「⏸ plan mode on (shift+tab to cycle)」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/bb7a1abb-740c-47f9-9c2d-12277a305078-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/a2670e8e-997a-4dae-a7d2-6697cd2dcd46-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：9c96dd32-e8a0-43e3-be63-191457cb18a1-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「Permission required for: Create file: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-sa203-034705/p4-ro/proj/AFTER.txt: Plan mode: write oper」
PASS 4e 既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/63049d7e-880d-4661-a4ff-d43c7160375d-1.md；寫 plan 檔 → {"success":true}；寫 other.md → {"success":true}；y/n 提示 2 次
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
### SA-213（FAIL，exit 1）
```
PASS 2t 互動模式 TUI：ExitWorktreeTool 標題與 ⎿ 縮排結果=True
PASS 3 進入 w1 後 Write 主工作樹新檔：錯誤=True、檔案存在=False；Write 進入的 worktree 內檔案：錯誤=False；結果=permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-213-2495842/a3/proj/new-main.txt' in the main
PASS 4a path 指向非 worktree 的一般目錄：錯誤=True；訊息={"error":"Path '/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-213-2495842/a4/ext/test' is not a linked worktree of this reposit；pwd 仍為原目錄=True
PASS 4b path 指向 .claude/worktrees/ 外的登記 worktree（-p，bypassPermissions）：錯誤=True；訊息=Execute tool: EnterWorktreeTool: allow rules cannot approve this. Entering worktree outside .claude/worktrees/ not allowed without user approval: '/ho；pwd 不變=True
PASS 4c 對照：path 指向 .claude/worktrees/ 內的登記 worktree：進入成功=True
PASS 5 未提交檔案存在時 remove（無 discard_changes）：拒絕=True，訊息={"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_change；pwd 不變=True；加 discard_changes: true 後移除=True、pwd 回原目錄=True
PASS 6 baseRef=head，HEAD=dev（比 main 多一個 commit）：merge-base(HEAD, worktree-test-head)=1e2ea4cc45；HEAD=1e2ea4cc45；main=a210297006
PASS 6-對照 對照 baseRef=fresh：merge-base=4ed964a323 是否等於 main=4ed964a323（與 head 結果不同，表示設定有作用）
FAIL 7a EnterWorktreeTool 建立：{'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}（.env、config/secrets.json 內容同主工作樹；debug.log、new.txt 不存在；a.txt 為 git 簽出版）
FAIL 7b --worktree inc2 建立的 worktree（已建立）：同 7a 的項目 {'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}
PASS 8 blockWritesOutsideWorkingDirectories=true，進入 worktree 後編輯主工作樹外的檔案：絕對路徑錯誤=True、相對路徑錯誤=True；檔案內容=orig
PASS 8-對照 對照（設為 false）：同樣編輯成功=True；檔案內容=ABS
PASS 9 -p 呼叫 EnterWorktreeTool、ExitWorktreeTool：回傳 JSON（含 operation、success、path）=True；rc=0；無 panic=True；結果={"branch":"worktree-j1","message":"Created worktree: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-213-2495842/a9/proj/.claude/worktrees/；{"deleted_branch":"worktree-j1","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-213-2495842/a9/p
PASS 10a deny EnterWorktreeTool：呼叫被拒=True；目錄與分支未建立=True；訊息=No such tool available: EnterWorktreeTool. EnterWorktreeTool is disabled for this session, in subagents as well as here.
PASS 10-對照 對照（無 deny）：EnterWorktreeTool 成功=True
PASS 10b deny ExitWorktreeTool：enter 成功=True；exit 被拒=True；worktree 仍存在=True
PASS 11 -p：子代理內 EnterWorktreeTool 建立 worktree=True；子代理收到建立結果=True；子代理繼續並回報 SUB-DONE=True；主 session 收到子代理輸出=True；主 session 完成=True
FAIL 11t 互動模式 TUI：主 session 畫面含子代理的 EnterWorktreeTool 建立結果（Created worktree）=False；主 session 完成=True
PASS 12 bypassPermissions，w1 內，.worktreeinclude 內容 /、w2 絕對路徑、../w2、*：[/] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[絕對路徑] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[../w2] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[*] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；對照（無檔案）結果=[True, True, True, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-213-2495842
```
（SA-213 適用 v0.11.0 的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 90 行），只標 Redo，不擋正式版）
### SA-220（FAIL，exit 1）
```
  session stop 99759a04：rc=1；Session not found: 99759a04|
  stop 後的 ommd 行程：2599815 2599822
  session create qa-kill：rc=0；acccc69f-e7b0-4ac1-8667-04a527882f94|
  session kill acccc69f-e7b0-4ac1-8667-04a527882f94：rc=1；Session not found: acccc69f-e7b0-4ac1-8667-04a527882f94|
FAIL 4 stop：ID rc=1、執行中會話 rc=1；kill rc=1（Session not found: acccc69f-e7b0-4ac1-8667-04a527882f94）；行程 前「2599815 2599822」後「2599815 2599822」
  session create qa-rm：rc=0；0db1cf7c-4b5d-4322-9c9a-8ea04cfd9539|
  session rm 0db1cf7c-4b5d-4322-9c9a-8ea04cfd9539：rc=1；Session not found: 0db1cf7c-4b5d-4322-9c9a-8ea04cfd9539|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: c508072f-0f3d-4ea9-8bf2-4958270e45fd, Name: qa-running, Created: 2026-12-24 19:54:15 UTC, Last used: 2026-12-24 19:54:15 UTC|
FAIL 5 rm rc=1（Session not found: 0db1cf7c-4b5d-4322-9c9a-8ea04cfd9539）
  session create qa-respawn：rc=0；b48bd4dd-ff8a-405f-844d-585057af5958|
  session respawn b48bd4dd-ff8a-405f-844d-585057af5958：rc=1；Session not found: b48bd4dd-ff8a-405f-844d-585057af5958|
  session respawn：rc=0；No background sessions to respawn|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: c508072f-0f3d-4ea9-8bf2-4958270e45fd, Name: qa-running, Created: 2026-12-24 19:54:15 UTC, Last used: 2026-12-24 19:54:15 UTC|
FAIL 6 respawn <ID> rc=1（Session not found: b48bd4dd-ff8a-405f-844d-585057af5958）；respawn rc=0（No background sessions to respawn）
  session create qa-one-more：rc=0；7a1ddde6-c502-416a-a4d9-50371caf3cce|
  session stop 7a1ddde6-c502-416a-a4d9-50371caf3cce：rc=1；Session not found: 7a1ddde6-c502-416a-a4d9-50371caf3cce|
  session respawn-one：rc=0；Failed to respawn one session: No stopped or terminated background session to respawn|
FAIL 7 respawn-one rc=0（Failed to respawn one session: No stopped or terminated background session to respawn）
  session logs no-such-session：rc=1；Session not found: no-such-session|
PASS N 不存在的會話：rc=1、Session not found: no-such-session
```
（SA-220 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 33 行），只標 Redo，不擋正式版）
### SA-255（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-255-2687412；0.11.0-rc.3 (oh my jet)
PASS 2 歡迎框標題：│ Welcome to oh my jet! │；整個畫面含 Claude Code=False
PASS 3a 歡迎框 6 列，各列顯示寬度=[62, 62, 62, 62, 62, 62]
PASS 1a 沒有警告：歡迎框之前依序為 ['Session', '版本號', 'Type /help']；應有警告 無；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ 0.11.0-rc.3 ｜ Type /help for available commands.
PASS 1b 一則警告（設定檔無效區段）：歡迎框之前依序為 ['Session', '無效區段', '版本號', 'Type /help']；應有警告 ['無效區段']；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-255-2687412/o1b/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ｜ 0.11.0-rc.3 ｜ Type /help for available commands.
FAIL 1d 三則警告（再加 --permission-prompts auto）：歡迎框之前依序為 ['旗標棄用', 'Session', '一行 2 則警告', '版本號', 'Type /help']；應有警告 ['旗標棄用', '無效區段', 'auto 生效']；原文：ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` ｜ Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-255-2687412/o1d/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ; ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool cal
INFO 1c REQ 範例的 `--session-id test` → ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` Error: --session-id must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got 'test' Pane is dead (status 2, Fri Dec 25 03:56:43 2026)
PASS 4 已進入正常畫面（歡迎框與 Type /help）=True；輸入列出現、尚未輸入時沒有建議清單=True；按 Enter 後=True；畫面上的建議項目：無
PASS 5 閒置 3 秒的畫面：輸入列在第 [32] 列、狀態列在第 [35] 列；按 Enter 後：輸入列 [32]、狀態列 [35]；閒置畫面最後三行：──────────────────────────────────────────────────────────── ｜ /home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-2 ｜ ⏸ manual mode on (shift+tab to cycle)
INFO 6 NFR-249-01：從啟動到出現輸入列 0.3 秒（上限 2 秒；含 tmux 啟動）
PASS 3b 框內含中文（寬字元）時各列顯示寬度=[62, 62, 62, 62, 62, 62]：│ Model: 中文模型甲乙丙 │；超長中文時=[62, 62, 62, 62, 62, 62]：│ Model: 長名長名長名長名長名長名長名長名長名長名長名長名長… │
PASS 7 對照：判定式 1 對合格輸出={'無警告': True, '一則': True, '三則': True, '三則換位置': True}、改壞輸出={'交換順序': False, '漏印警告': False, '多一行未知文字': False, '多一則未知警告': False, '多空行': False, '合併成一行': False, '警告重複': False, '警告截斷': False, '缺版本號': False, '不該有的警告': False, '警告在歡迎框之後': False, '沒有歡迎框': False}；判定式 3、4、5 對合格=[True, True, True]、不合格=[False, False, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-023908/acc-SA-255-2687412
```
（SA-255 適用 v0.11.0（依 v0.8.0 的判定）的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 87 行），只標 Redo，不擋正式版）
### SA-271（FAIL，exit 1）
```
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
0.11.0-rc.3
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

REGRESS FAIL 35（新出現：D-036 D-180 SA-008 SA-090 ）
