**Task ID:** MAIN-SYNC-FAIL
**From:** 推進器（scripts/py/main_sync.py，規則 0）
**To:** coordinator
**Assignee:** coordinator
**Background:** 2026-12-28 19:23:49 本機 main 無法自動同步 origin/main（2026-12-10 起推進器規則 0 每 180 秒同步一次；本機 main 落後時推進器與 hooks 會繼續跑舊腳本）。
同一個 origin/main sha 只寫一次；前一版見 `git -C /home/ubuntu/Workspace/oh-my-moda log -p -- handoff/MAIN-SYNC-FAIL-coordinator.md`。
**原因：** 主 working tree 未提交改動擋住本機 main 同步（error: The following untracked working tree files would be overwritten by merge: scripts/py/quick_test.py scripts/tests/test_quick_test.py Please move or remove them before you merge. Aborting）：請 triage 清理
**origin/main：** cba8f2cb525e78b271c7fbc5cf475b3aeaaacb16
**本機 main：** ab0c765e017d8a6f0818488b30e8333caf1b7135
**本機有、GitHub 沒有的 commit（前 10）：**
- ab0c765e0 deploy: ommd @ 80448b876 (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-execution-defect D-026 D-027 D-028 D-030 D-031 D-032 D-033 D-034 D-035 D-036 D-037 D-038 D-039 D-040 D-043 D-044 D-045 D-048 D-049 D-050 D-051 D-052 D-053 D-055 D-056 D-057 D-058 D-059 D-060 D-061 D-063 D-064 D-065 D-066 D-067 D-070 D-071 D-075 D-077 D-079 D-081 D-082 D-083 D-084 D-085 D-086 D-088 D-089 D-091 D-092 D-093 D-094 D-095 D-096 D-099 D-100 D-101 D-102 D-103 D-105 D-106 D-107 D-110 D-111 D-112 D-113 D-114 D-115 D-116 D-117 D-122 D-123 D-124 D-125 D-127 D-128 D-129 D-130 D-131 D-134 D-135 D-137 D-138 D-140 D-141 D-142 D-144 D-145 D-148 D-149 D-150 D-151 D-152 D-155 D-156 D-157 D-163 D-164 D-165 D-167 D-170 D-171 D-172 D-174 D-175 D-177 D-178 D-179 D-180 D-181 D-182 D-183 D-184 D-187 D-187-fix-version-stderr D-191 D-192 D-193 D-194 D-194-main D-195 D-196 D-197 D-198 D-199 D-200 D-201 D-203 D-204 D-205 D-207 D-209 D-211 D-212 D-213 D-214 D-215 D-216 D-217 D-218 D-219 D-220 D-221 D-223 D-224 D-225 D-226 D-227 D-228 D-231 D-233 D-234 D-235 D-236 D-242 D-243 D-244 D-245 D-246 D-248 D-249 D-250 D-251 D-252 D-256 D-258 D-263 D-264 D-266 D-267 D-268 D-270 D-274 D-280 D-283-arrow-keys D-284 D-286 D-287 D-288 D-289 D-290 D-291 D-292 D-293 D-295 D-297 D-298 D-300 D-301 D-302 D-304 D-305 D-309 FLAKY-d226-repeated-swaps MAIN-CI MAIN-CI-fail-12a727893512 MAIN-CI-fail-37b292303660 MAIN-CI-fail-408b7df52996 MAIN-CI-fail-41b923d90cb2 MAIN-CI-fail-49551a9ebf13 MAIN-CI-fail-4fd9927e7bb1 MAIN-CI-fail-76e62cc69c36 MAIN-CI-fail-78fb153c319f MAIN-CI-fail-791cf033a2a2 MAIN-CI-fail-7f61bcab4065 MAIN-CI-fail-9cec8b431ff5 MAIN-CI-fail-9ea27610b461 MAIN-CI-fail-af129325f87a MAIN-CI-fail-b23b501f7ba8 MAIN-CI-fail-b3edeebdc874 MAIN-CI-fail-cd682be20296 MAIN-CI-fail-e1156f622b60 MAIN-CI-fail-e626d1d3cc1a MAIN-DIRECT MAIN-DIRECT-9fdbd92-fix OMMD-UTF8-ERROR PARITY-swe QA-ACCEPTANCE-BATCH REBRAND-oh-my-jet-1 REFAC-001 REFAC-002 REFAC-003 REFAC-006 REVERT-043 SA-001 SA-008 SA-010 SA-011 SA-013 SA-015 SA-016 SA-017 SA-018 SA-021 SA-039 SA-043 SA-047 SA-048 SA-049 SA-051 SA-053 SA-058 SA-060 SA-060-swe-ommd-handoff-location-defect SA-060-swe-ommd-regex-defect SA-060-swe-ommd-verify-fail SA-061 SA-062 SA-063 SA-064 SA-065 SA-066 SA-067 SA-070 SA-073 SA-074 SA-076 SA-078 SA-079 SA-081 SA-082 SA-083 SA-084 SA-085 SA-086 SA-087 SA-088 SA-089 SA-090 SA-090-redo SA-091 SA-092 SA-093 SA-094 SA-095 SA-096 SA-097 SA-098 SA-099 SA-100 SA-101 SA-102 SA-103 SA-104 SA-105 SA-107 SA-110 SA-111 SA-113 SA-117 SA-118 SA-119 SA-121 SA-122 SA-124 SA-124-litellm-db-defect SA-130 SA-133 SA-134 SA-138 SA-142 SA-172 SA-173 SA-174 SA-175 SA-176 SA-180 SA-184 SA-196 SA-197 SA-200 SA-201 SA-202 SA-203 SA-204 SA-205 SA-206 SA-206-swe-ommd-task-mismatch-defect SA-207 SA-209-swe-ommd-edit-failure-defect SA-210 SA-211 SA-212 SA-213 SA-214 SA-215 SA-216 SA-217 SA-220 SA-221 SA-238 SA-242 SA-245 SA-248 SA-249 SA-250 SA-251 SA-252 SA-253 SA-254 SA-255 SA-258 SA-261 SA-267 SA-271 SA-272 SA-273 SA-294 SA-305 SA-311 SA-313 SA-314 SA-317 SA-321 SA-323 SA-341 SA-351 SA-355 SA-365 SA-383 SEC-ommd-env)
**GitHub 有、本機沒有的 commit（前 10）：**
- cba8f2cb5 Merge pull request #929 from wusung/pr/quick-test
- d3c5f7c70 quick-test 改用 GitHub 代管 runner（使用者 2026-12-28）
- 9b9fda4c5 Revert "自架 runner 檢查改為只允許 quick-test.yml，且只收 workflow_dispatch"
- d197f7dc0 自架 runner 檢查改為只允許 quick-test.yml，且只收 workflow_dispatch
- 3aa0d8d9a Merge remote-tracking branch 'origin/main' into pr/quick-test
- eca8fbd92 Merge remote-tracking branch 'origin/main' into pr/quick-test
- 786a2b587 開 PR 前的快速檢查改用 GitHub Actions（mxl runner）
**Scope:** 只處理本機 main 與 origin/main 的同步；不得 stash／reset --hard／丟棄主 tree 的未提交改動。
**Acceptance Criteria:** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --short` 與上方兩段 commit 清單，判斷是衝突、未提交改動擋住（would be overwritten）、或主 tree 不在 main／merge 進行中。
2. 依原因裁決（例：未提交改動擋住 → 交 triage／lead 清理該檔；衝突 → 開 worktree 合併後走 PR，或裁決以哪邊為準）；決定與理由寫在 Reply 區。
3. 修好後推進器下一輪自動重試；或手動執行 Acceptance Criteria 的指令並貼輸出。
**Notes:** 本腳本不推送、不 abort 別人的 merge、不碰工作樹的未提交改動。

## Reply
