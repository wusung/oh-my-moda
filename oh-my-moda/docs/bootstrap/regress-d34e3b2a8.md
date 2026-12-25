# 驗收回歸 d34e3b2a8（/home/ubuntu/.cargo/bin/ommd 0.0.0-main.gd34e3b2a8 (oh my jet)（固定副本 sha256 efa0aecee1d7）；2026-12-25 20:30:27；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217）
**執行檔中途更換：** 開始時 /home/ubuntu/.cargo/bin/ommd 為 0.0.0-main.gd34e3b2a8 (oh my jet)（sha256 efa0aecee1d7），結束時為 0.0.0-main.ga72de298b (oh my jet)（sha256 b63e061dedc4）；本輪全程使用開始時固定的副本。
上一份：oh-my-moda/docs/bootstrap/regress-37f7cf48f.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（238 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | PASS | 1 | 0 | 0 | 7s | 077cf8127 |
| CC-ALLTOOLS | PASS | 3 | 0 | 5 | 1s | 023e3f5e3 |
| D-004 | PASS | 3 | 0 | 2 | 0s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 38s | 077cf8127 |
| D-008 | PASS | 4 | 0 | 0 | 1s | 077cf8127 |
| D-009 | PASS | 4 | 0 | 2 | 2s | 3d9bf9e76 |
| D-017 | PASS | 5 | 0 | 2 | 5s | 077cf8127 |
| D-018 | PASS | 5 | 0 | 1 | 5s | d09364d19 |
| D-019 | PASS | 3 | 0 | 9 | 1s | 077cf8127 |
| D-020 | FAIL | 6 | 1 | 0 | 6s | 1862089ca |
| D-021 | PASS | 4 | 0 | 1 | 3s | 077cf8127 |
| D-022 | PASS | 7 | 0 | 0 | 3s | 92be55764 |
| D-023 | FAIL | 11 | 6 | 0 | 72s | b4cede656 |
| D-025 | PASS | 1 | 0 | 2 | 0s | 077cf8127 |
| D-026 | PASS | 3 | 0 | 3 | 2s | 077cf8127 |
| D-027 | PASS | 10 | 0 | 2 | 7s | 077cf8127 |
| D-028 | PASS | 4 | 0 | 5 | 0s | 27c6540ef |
| D-030 | PASS | 5 | 0 | 2 | 1s | 077cf8127 |
| D-031 | PASS | 4 | 0 | 1 | 1s | 077cf8127 |
| D-032 | PASS | 9 | 0 | 1 | 1s | f7329ca4c |
| D-033 | PASS | 3 | 0 | 1 | 36s | 077cf8127 |
| D-034 | PASS | 11 | 0 | 0 | 2s | 077cf8127 |
| D-035 | PASS | 7 | 0 | 0 | 1s | 077cf8127 |
| D-036 | FAIL | 11 | 3 | 1 | 141s | a80036fb6 |
| D-038 | PASS | 10 | 0 | 0 | 4s | 077cf8127 |
| D-039 | PASS | 7 | 0 | 0 | 7s | cd916ffdc |
| D-040 | PASS | 4 | 0 | 1 | 12s | 4ace237c8 |
| D-043 | PASS | 8 | 0 | 0 | 13s | 077cf8127 |
| D-044 | FAIL | 7 | 1 | 0 | 1s | 077cf8127 |
| D-045 | PASS | 7 | 0 | 1 | 5s | 077cf8127 |
| D-048 | PASS | 18 | 0 | 0 | 8s | f0ae01771 |
| D-049 | PASS | 4 | 0 | 0 | 137s | f0ae01771 |
| D-050 | PASS | 7 | 0 | 0 | 4s | f0ae01771 |
| D-051 | PASS | 9 | 0 | 0 | 30s | f0ae01771 |
| D-052 | PASS | 9 | 0 | 0 | 10s | 3d9bf9e76 |
| D-053 | PASS | 13 | 0 | 0 | 2s | d09364d19 |
| D-055 | PASS | 4 | 0 | 0 | 0s | f0ae01771 |
| D-056 | PASS | 5 | 0 | 0 | 65s | d09364d19 |
| D-057 | FAIL | 8 | 2 | 0 | 24s | f0ae01771 |
| D-058 | PASS | 18 | 0 | 0 | 5s | 3d9bf9e76 |
| D-059 | PASS | 3 | 0 | 0 | 4s | a21963c4e |
| D-060 | PASS | 19 | 0 | 0 | 2s | f0ae01771 |
| D-062 | PASS | 7 | 0 | 0 | 2s | 5093a0b7b |
| D-063 | PASS | 5 | 0 | 0 | 7s | f0ae01771 |
| D-064 | PASS | 15 | 0 | 0 | 20s | f0ae01771 |
| D-065 | PASS | 6 | 0 | 1 | 2s | 771c08870 |
| D-066 | PASS | 12 | 0 | 0 | 2s | 162060b06 |
| D-067 | PASS | 22 | 0 | 0 | 1s | 00ac43849 |
| D-070 | PASS | 11 | 0 | 0 | 33s | 3d9bf9e76 |
| D-071 | PASS | 11 | 0 | 0 | 10s | f0ae01771 |
| D-075 | PASS | 7 | 0 | 0 | 3s | 0801cd7df |
| D-076 | PASS | 4 | 0 | 0 | 3s | f0ae01771 |
| D-077 | PASS | 4 | 0 | 1 | 4s | 192c358e0 |
| D-079 | FAIL | 17 | 3 | 0 | 3s | f0ae01771 |
| D-081-ext | FAIL | 1 | 2 | 0 | 13s | ce3b3a1a6 |
| D-081 | PASS | 13 | 0 | 0 | 41s | ec5155d7b |
| D-082 | PASS | 6 | 0 | 0 | 1s | 3d9bf9e76 |
| D-083 | PASS | 17 | 0 | 0 | 8s | 1cecfc99c |
| D-084 | FAIL | 9 | 1 | 0 | 1s | 3905be420 |
| D-085 | PASS | 14 | 0 | 0 | 2s | 1cecfc99c |
| D-086 | FAIL | 14 | 2 | 0 | 5s | 1cecfc99c |
| D-088 | PASS | 21 | 0 | 0 | 33s | 1cecfc99c |
| D-089-moda-ui | FAIL | 0 | 4 | 0 | 15s | bdae1069d |
| D-089 | PASS | 5 | 0 | 1 | 1s | efa363da7 |
| D-091 | PASS | 5 | 0 | 0 | 1s | a5d73f5d9 |
| D-092 | PASS | 13 | 0 | 0 | 3s | 1cecfc99c |
| D-093 | PASS | 2 | 0 | 0 | 4s | f719ad87a |
| D-094 | FAIL | 47 | 1 | 0 | 4s | 48cad05d0 |
| D-095 | FAIL | 104 | 13 | 1 | 9s | 6a08b2ccb |
| D-095-supp | FAIL | 13 | 2 | 0 | 3s | cd88d9fc0 |
| D-096 | FAIL | 10 | 2 | 1 | 2s | 207bbcf86 |
| D-100 | PASS | 22 | 0 | 0 | 30s | 5361829f4 |
| D-101-collision | PASS | 4 | 0 | 0 | 0s | 92d6006db |
| D-101 | PASS | 5 | 0 | 0 | 30s | f67ad3d3a |
| D-102 | PASS | 4 | 0 | 0 | 41s | 854bc1c2d |
| D-103 | PASS | 20 | 0 | 0 | 12s | 2206dfd62 |
| D-105-real | PASS | 0 | 0 | 0 | 2s | 9b337c96a |
| D-105 | FAIL | 13 | 1 | 0 | 81s | 9b337c96a |
| D-106-screen | PASS | 0 | 0 | 0 | 15s | 1452f39e0 |
| D-106 | TIMEOUT | 38 | 0 | 0 | 300s | 155aa958b |
| D-112 | PASS | 3 | 0 | 1 | 11s | 1dc393eaa |
| D-112-timeout | PASS | 0 | 0 | 0 | 31s | 3f2055df1 |
| D-113-paths | PASS | 0 | 0 | 0 | 1s | 31914a2cd |
| D-113 | PASS | 47 | 0 | 1 | 18s | e6621c5fb |
| D-114 | FAIL | 27 | 2 | 0 | 296s | 7837376e2 |
| D-115-host | PASS | 0 | 0 | 0 | 3s | df54f1144 |
| D-115 | PASS | 16 | 0 | 0 | 1s | 126355277 |
| D-116 | PASS | 9 | 0 | 0 | 3s | 865d57ac2 |
| D-117 | PASS | 32 | 0 | 0 | 1s | aeb263caa |
| D-122 | FAIL | 0 | 12 | 0 | 30s | 1cecfc99c |
| D-123 | FAIL | 28 | 2 | 0 | 43s | 162060b06 |
| D-125 | PASS | 24 | 0 | 0 | 10s | 5361829f4 |
| D-127 | PASS | 3 | 0 | 0 | 1s | bb3b687bf |
| D-128 | PASS | 48 | 0 | 0 | 13s | 1cecfc99c |
| D-137 | FAIL | 41 | 5 | 0 | 11s | 207bbcf86 |
| D-142 | PASS | 21 | 0 | 0 | 1s | 865d1f484 |
| D-144 | PASS | 11 | 1 | 0 | 2s | 7abb29769 |
| D-159 | FAIL | 3 | 2 | 0 | 8s | 5361829f4 |
| D-160 | PASS | 9 | 0 | 0 | 14s | 5f986d8dc |
| D-164 | FAIL | 39 | 2 | 0 | 8s | 8ea2f0ef0 |
| D-165 | PASS | 36 | 0 | 0 | 1s | a2a866d62 |
| D-180 | FAIL | 45 | 2 | 0 | 74s | 3d9bf9e76 |
| D-189 | PASS | 17 | 0 | 0 | 37s | 1fa2c3396 |
| D-194 | FAIL | 10 | 1 | 2 | 1s | 40b43e6e2 |
| D-197 | PASS | 0 | 0 | 2 | 1s | 56189b7da |
| D-203 | PASS | 25 | 0 | 0 | 4s | ab1491a10 |
| D-211 | PASS | 6 | 0 | 0 | 32s | efbbf46a7 |
| D-212 | PASS | 18 | 0 | 0 | 8s | ff264915a |
| D-218 | FAIL | 7 | 9 | 0 | 33s | 1b0f4dd33 |
| D-227 | FAIL | 3 | 1 | 0 | 1s | ccf3e3381 |
| D-244 | PASS | 4 | 1 | 0 | 5s | c7c0b563a |
| D-264 | PASS | 15 | 0 | 0 | 17s | 748b8a288 |
| D-266 | PASS | 12 | 0 | 0 | 1s | 95bebce2c |
| MAIN-CI-fail-cd682be20296 | FAIL | 0 | 1 | 0 | 1s | 1cecfc99c |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 1s | 1cecfc99c |
| REBRAND-oh-my-jet-1 | PASS | 6 | 0 | 2 | 7s | d09364d19 |
| SA-001 | PASS | 7 | 0 | 0 | 0s | d09364d19 |
| SA-008 | PASS | 7 | 0 | 0 | 36s | 1cecfc99c |
| SA-011 | PASS | 6 | 0 | 0 | 19s | 1cecfc99c |
| SA-013 | FAIL | 5 | 1 | 0 | 2s | 1cecfc99c |
| SA-015 | PASS | 11 | 0 | 0 | 4s | 81cc8329f |
| SA-016 | PASS | 6 | 0 | 0 | 10s | 1cecfc99c |
| SA-018 | PASS | 5 | 0 | 0 | 1s | d09364d19 |
| SA-039 | PASS | 7 | 0 | 0 | 2s | 1cecfc99c |
| SA-043 | PASS | 8 | 0 | 0 | 3s | 1cecfc99c |
| SA-058 | PASS | 5 | 0 | 0 | 1s | 5361829f4 |
| SA-060 | PASS | 31 | 0 | 0 | 61s | 897e591d1 |
| SA-060-swe-ommd-handoff-location-defect | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 D-034）） | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 0s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | PASS | 1 | 0 | 3 | 7s | 1e1c076a0 |
| SA-061 | PASS | 4 | 0 | 0 | 10s | 1e1c076a0 |
| SA-062 | PASS | 12 | 0 | 0 | 1s | d09364d19 |
| SA-063 | FAIL | 9 | 2 | 0 | 1s | 1e1c076a0 |
| SA-064 | PASS | 10 | 0 | 1 | 3s | 162060b06 |
| SA-065 | PASS | 4 | 0 | 0 | 1s | 1e1c076a0 |
| SA-066 | PASS | 10 | 0 | 0 | 3s | d09364d19 |
| SA-067 | FAIL | 4 | 1 | 0 | 1s | 1e1c076a0 |
| SA-073 | PASS | 5 | 0 | 0 | 1s | 1e1c076a0 |
| SA-074 | PASS | 3 | 0 | 0 | 29s | 1e1c076a0 |
| SA-076 | PASS | 5 | 0 | 0 | 1s | 1e1c076a0 |
| SA-078 | PASS | 4 | 0 | 0 | 3s | d09364d19 |
| SA-079 | PASS | 2 | 0 | 0 | 1s | 1e1c076a0 |
| SA-081 | PASS | 8 | 0 | 0 | 3s | 5361829f4 |
| SA-082 | PASS | 11 | 0 | 0 | 6s | 5361829f4 |
| SA-083 | FAIL | 6 | 3 | 0 | 4s | f0c9a1edc |
| SA-084 | PASS | 5 | 0 | 0 | 0s | 1e1c076a0 |
| SA-085 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-065，驗收以 SA-065 為準）） | - | - | - | - | - |
| SA-086 | PASS | 13 | 0 | 0 | 5s | f0c9a1edc |
| SA-087 | FAIL | 7 | 2 | 0 | 0s | 2556cf894 |
| SA-088 | PASS | 12 | 0 | 0 | 1s | 2556cf894 |
| SA-089 | PASS | 20 | 0 | 0 | 6s | f18cb9c21 |
| SA-090 | PASS | 4 | 0 | 0 | 5s | 1e1c076a0 |
| SA-091 | PASS | 5 | 0 | 0 | 1s | 2556cf894 |
| SA-092 | FAIL | 28 | 2 | 0 | 42s | 71d36de8b |
| SA-093 | PASS | 40 | 0 | 0 | 7s | 8745cb9e5 |
| SA-094 | PASS | 2 | 0 | 6 | 0s | 1e1c076a0 |
| SA-095 | PASS | 6 | 0 | 0 | 29s | 1e1c076a0 |
| SA-096 | PASS | 10 | 0 | 0 | 49s | 1e1c076a0 |
| SA-097 | PASS | 1 | 0 | 5 | 0s | 2d8dc4be6 |
| SA-098 | PASS | 1 | 0 | 6 | 1s | 2d8dc4be6 |
| SA-099 | PASS | 4 | 0 | 1 | 0s | 2d8dc4be6 |
| SA-100 | PASS | 11 | 0 | 0 | 40s | cc8abc6cf |
| SA-101 | PASS | 5 | 0 | 0 | 2s | 2d8dc4be6 |
| SA-102 | PASS | 6 | 0 | 1 | 2s | d09364d19 |
| SA-103 | PASS | 6 | 0 | 0 | 11s | 2d8dc4be6 |
| SA-104 | PASS | 8 | 0 | 0 | 17s | 2d8dc4be6 |
| SA-105 | PASS | 8 | 0 | 0 | 1s | 2d8dc4be6 |
| SA-107 | PASS | 2 | 0 | 2 | 0s | 27c6540ef |
| SA-110 | PASS | 13 | 0 | 1 | 41s | 2d8dc4be6 |
| SA-111 | PASS | 9 | 0 | 0 | 210s | 00ce63d8b |
| SA-113 | PASS | 11 | 0 | 0 | 0s | 2d8dc4be6 |
| SA-114 | PASS | 6 | 0 | 0 | 80s | c255723cb |
| SA-117 | FAIL | 13 | 1 | 0 | 1s | d09364d19 |
| SA-118 | FAIL | 15 | 7 | 0 | 56s | 341e47786 |
| SA-119 | FAIL | 23 | 1 | 0 | 3s | 234005d5f |
| SA-121 | PASS | 6 | 0 | 0 | 31s | 2d8dc4be6 |
| SA-124 | PASS | 6 | 0 | 0 | 0s | 2d8dc4be6 |
| SA-130 | PASS | 6 | 0 | 0 | 31s | 2d8dc4be6 |
| SA-131 | PASS | 6 | 0 | 1 | 14s | d09364d19 |
| SA-133 | PASS | 8 | 0 | 0 | 8s | 162060b06 |
| SA-134 | FAIL | 11 | 3 | 0 | 19s | 2d8dc4be6 |
| SA-137 | PASS | 6 | 0 | 0 | 9s | 2d8dc4be6 |
| SA-142 | PASS | 8 | 0 | 0 | 1s | b7514cb36 |
| SA-153 | PASS | 36 | 0 | 1 | 4s | 162060b06 |
| SA-172 | FAIL | 21 | 3 | 0 | 3s | 4b72bb84a |
| SA-173 | FAIL | 64 | 11 | 1 | 32s | f0c9a1edc |
| SA-175 | PASS | 43 | 0 | 1 | 6s | 8ea2f0ef0 |
| SA-176 | PASS | 16 | 0 | 0 | 25s | 21837f2a9 |
| SA-180 | PASS | 13 | 0 | 0 | 57s | 2cdcb63db |
| SA-184 | FAIL | 23 | 2 | 1 | 16s | 0ae7f6c17 |
| SA-196 | PASS | 21 | 0 | 0 | 124s | b7514cb36 |
| SA-197 | PASS | 20 | 0 | 1 | 10s | 3c5546098 |
| SA-200 | FAIL | 11 | 6 | 0 | 73s | b4cede656 |
| SA-201 | FAIL | 12 | 4 | 0 | 21s | b7514cb36 |
| SA-202 | PASS | 12 | 0 | 2 | 5s | b7514cb36 |
| SA-203 | FAIL | 25 | 2 | 0 | 77s | b68c565e0 |
| SA-204 | SKIP（.regress-skip：任務作廢（backlog SA-204 列）） | - | - | - | - | - |
| SA-205 | PASS | 2 | 0 | 1 | 5s | b7514cb36 |
| SA-206 | PASS | 2 | 0 | 2 | 1s | b7514cb36 |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 1s | f752a5856 |
| SA-207 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-103）） | - | - | - | - | - |
| SA-209-swe-ommd-edit-failure-defect | PASS | 12 | 0 | 1 | 1s | 3d9bf9e76 |
| SA-210-resume | PASS | 3 | 0 | 0 | 30s | 46b3c1aa2 |
| SA-210 | FAIL | 16 | 1 | 1 | 30s | b68c565e0 |
| SA-210-turn | PASS | 31 | 0 | 0 | 68s | f0c9a1edc |
| SA-211 | PASS | 4 | 0 | 0 | 1s | b7514cb36 |
| SA-212 | FAIL | 4 | 2 | 0 | 81s | b7514cb36 |
| SA-213 | FAIL | 20 | 2 | 0 | 4s | 6691f69f2 |
| SA-214 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-197，驗收以 SA-197 為準）） | - | - | - | - | - |
| SA-215 | PASS | 7 | 0 | 0 | 0s | 5a4ba6f68 |
| SA-216 | PASS | 5 | 0 | 0 | 17s | b7514cb36 |
| SA-217 | PASS | 11 | 0 | 1 | 1s | 96f2a0a56 |
| SA-220 | FAIL | 1 | 8 | 0 | 3s | b7514cb36 |
| SA-221 | PASS | 9 | 0 | 0 | 36s | b7514cb36 |
| SA-238 | PASS | 11 | 0 | 0 | 4s | f0c9a1edc |
| SA-240 | SKIP（.regress-skip：任務 Rejected（冒用品牌，不實作）） | - | - | - | - | - |
| SA-242 | FAIL | 8 | 1 | 0 | 2s | 897e591d1 |
| SA-245 | PASS | 0 | 0 | 2 | 1s | b383e1d99 |
| SA-248 | PASS | 0 | 0 | 3 | 0s | f752a5856 |
| SA-249 | PASS | 8 | 0 | 0 | 1s | b383e1d99 |
| SA-250 | PASS | 8 | 0 | 0 | 6s | 0bc245694 |
| SA-251 | PASS | 3 | 0 | 0 | 14s | b383e1d99 |
| SA-252 | PASS | 4 | 0 | 0 | 2s | 162060b06 |
| SA-253 | PASS | 17 | 0 | 1 | 10s | d09364d19 |
| SA-254 | PASS | 18 | 0 | 0 | 2s | 3d9bf9e76 |
| SA-255 | FAIL | 8 | 1 | 0 | 10s | b68c565e0 |
| SA-258 | PASS | 0 | 0 | 2 | 1s | 33f0a0b53 |
| SA-261 | PASS | 9 | 0 | 0 | 4s | b383e1d99 |
| SA-267 | PASS | 9 | 0 | 0 | 15s | b383e1d99 |
| SA-271 | FAIL | 0 | 2 | 0 | 61s | b383e1d99 |
| SA-272 | PASS | 6 | 0 | 1 | 4s | b383e1d99 |
| SA-273 | PASS | 11 | 0 | 0 | 1s | b383e1d99 |
| SA-294 | PASS | 12 | 0 | 0 | 41s | b383e1d99 |
| SA-305 | SKIP（.regress-skip：真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）） | - | - | - | - | - |
| SA-311 | PASS | 8 | 0 | 1 | 2s | defa46c9f |
| SA-313 | PASS | 4 | 0 | 0 | 0s | 03cd863c5 |
| SA-314 | FAIL | 15 | 1 | 0 | 2s | 39b7c9ddb |
| SEC-ommd-env | PASS | 6 | 0 | 0 | 61s | 023e3f5e3 |

## 失敗明細
### D-020（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-020-2254228；0.0.0-main.gd34e3b2a8 (oh my jet)
INFO 3a （D-167，不計分）成立=False；非 TTY -p \xff\xfe\xe4\xb8\xad、stdin=空 → rc=101、送出請求 0 則；stderr：thread 'main' (2254279) panicked at /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/env.rs:877:51: called `Result::unwrap()` on an `Err` value: "\xFF\xFE中" note: run with `RUST_BACKTRACE=1` environment va
INFO 3b （D-167，不計分）成立=False；非 TTY -p、stdin=514120e4b80a → rc=2、送出請求 0 則；stderr：ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)
PASS 3c 非 TTY --interactive、stdin=e4b80a51412d4e4558540a → rc=1、送出請求 0 則；stderr：Error reading input: stream did not contain valid UTF-8
PASS 3d 對照：同一路徑輸入合法 UTF-8 → rc=0、stub 收到='QA 中文'
PASS 2a 啟動前 IUTF8=False，出現提示後 IUTF8=True
PASS 1c issue #3 原步驟（啟動時無 IUTF8，輸入「中」、退格、再輸入 QA-BS）→ stub 收到='QA-BS'、rc=0
FAIL 1a 輸入 e4b80a（當下 IUTF8=True）→ 工作階段存活=True、有警告=False（必須有）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-raw'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 1b 輸入 e4b8ad7f0a（當下 IUTF8=False）→ 工作階段存活=True、有警告=False（不計分）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-bs'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 2b tcsetattr 注入失敗（['2255186 ioctl(0, TCSETS2, {c_iflag=ICRNL|IXON|IUTF8, c_oflag=NL0|CR0|TAB0|BS0|VT0|FF0|OPOST|ONLCR, c_cflag=B38400|CS8|）→ IUTF8=False，仍可輸入，stub 收到='QA-INJ'、rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-020-2254228
```
### D-023（FAIL，exit 1）
```
  |   ⎿  QA-P2
  | ● Bash(echo QA-P3)
  |   ⎿  QA-P3
  | ● STUB-DONE
  | ✻ Soared for 0s · done 7:23 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Aligned for 0s · done 7:24 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Plotted for 0s · done 7:24 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Routed for 0s · done 7:24 PM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-023-2259052/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-023-2259052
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
{"message":{"content":[{"content":"{\"resources\":[{\"name\":\"d036\",\"server\":\"t\",\"uri\":\"res://d036\"}]}","is_error":false,"tool_use_id":"call-4ad078f2-2c72-45c5-901e-755b750b82ff","type":"tool_result"}],"role":"user"},"session_id":"0e660ffb-14f3-482c-b2e7-3d132cb42413","type":"user"}
{"message":{"content":[{"content":"{\"content\":[{\"text\":\"ECHO-D036:one\",\"type\":\"text\"}]}","is_error":false,"tool_use_id":"call-1b334887-9a8c-420c-b2f0-1e47f6f48ed7","type":"tool_result"}],"role":"user"},"session_id":"0e660ffb-14f3-482c-b2e7-3d132cb42413","type":"user"}
PASS 1d 輸出無 server stderr；Run A（linger）與 Run B（linger＋slow 執行中，SLOW-START×1）ommd 結束 2 秒後 pgrep -af srv.py 皆無
PASS 1c 「MCP server 't' timed out after 3000 ms waiting for 'tools/call' (override with MCP_TOOL_TIMEOUT in milliseconds)」；「ommd: MCP server 'h' failed to start: MCP server 'h' timed out after 3000 ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)」
PASS 3 url-only server u：「ommd: MCP server 'u' failed to start: MCP server 'u' is configured with url 'http://127.0.0.1:9/mcp': HTTP MCP transport not yet supported (only stdio 'command' servers work in this build)」
SKIP 4 原始碼證據，未黑箱：rg -n '#\[tokio::test\]' crates/oh-my-moda-mcp/tests/stdio_client_test.rs
PASS 5 回覆含 ECHO-D036:hi，server 收到 tools/call echo（第 1 次嘗試）
PASS 1d-p stub：slow 執行中（SLOW-START）、server 忽略 SIGTERM；ommd -p 3.230s 結束（result=success），2 秒後 pgrep 無 server
PASS 1d-TERM slow 執行中對 ommd(pid 2335279) 送 SIGTERM，ommd 結束（rc=1），2 秒後 server pid 2335296 不存在
PASS 1d-INT slow 執行中對 ommd(pid 2335897) 送 SIGINT，ommd 結束（rc=1），2 秒後 server pid 2335916 不存在
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh: line 204: 2336459 Hangup                     MCP_TOOL_TIMEOUT=60000 "${STUBENV[@]}" python3 -I -c 'import os,signal,sys; signal.signal(signal.SIGINT, signal.SIG_DFL); os.execvp(sys.argv[1], sys.argv[1:])' timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/s$SIG.json" "D-036 stub run" < /dev/null > "$W/s$SIG.out" 2>&1
PASS 1d-HUP slow 執行中對 ommd(pid 2336471) 送 SIGHUP，ommd 結束（rc=129），2 秒後 server pid 2336488 不存在
```
### D-044（FAIL，exit 1）
```
  stub=http://127.0.0.1:35857；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/D-044-home；0.0.0-main.gd34e3b2a8 (oh my jet)
PASS 1 字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=["Trusted repo: github.com/acme"]、soft_deny=["Never push to main"]
PASS 1b 啟動（-p）無 autoMode/invalid type/AutoModeRule 警告
PASS 2 舊格式讀入無警告並轉字串：allow=["bash:ls: list files（tool=bash, pattern=ls *）"] hard_deny=["no-rmrf（tool=bash）"]
  #3 auto-mode config stderr：<空>；-p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3 壞元素 42 只略過：allow=["bash:ls（tool=bash, pattern=ls *）","Read files"] soft_deny=["Keep me"]；警告 1 筆：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3b 負向對照 autoMode="oops" → -p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/D-044-home/.ommd/settings.json：autoMode：必須是 JSON 物件，已略過
PASS 4 defaults 四分類皆字串陣列（共 5 條）；--label rm 剩 2 條且皆含 rm；config 舊格式輸入輸出為字串：["x（tool=read）"]
PASS 5 critique 請求內含字串規則 "soft_deny": ["D044-UNIQUE-SOFTDENY-RULE"]，輸出 D044-CRITIQUE-OK
  #6 分類器請求 1 次；含使用者規則的分類器請求 0 次；任何請求含規則 0 次；輸出：ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
FAIL 6 auto mode 分類器被呼叫 1 次，但請求不含任何使用者 autoMode 規則（規則在執行期不生效）
```
（D-044 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### D-057（FAIL，exit 1）
```
INFO cc 對照：不帶旗標 → 檔案寫出=否｜tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d057/run-k7QTyz/proj/d057-c.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (」
    [c] rc=0 主請求=2 分類器請求=0 tool_use=write tool_result=「{"success":true} 」
      | D057-DONE
PASS c acceptEdits：cwd 內 Write（write）放行，檔案內容 D057（對照組未寫出）｜tool_result=「{"success":true} 」
== e 互動模式（PTY）--permission-mode plan：狀態行
    [e] 審批提示：「Plan mode: write operatio」（回 n）
    [e] 狀態行：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle)✻ Assembled for 1s · done 7:33 PM
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d057/run-k7QTyz/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d057/run-k7QTyz/proj/d057-e.txt: Plan mode: writ」
    [ec] 審批提示：「Manual mode: per-call approval re
」（回 n）
    [ec] 狀態行：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle)✻ Taxied for 1s · done 7:33 PM
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d057/run-k7QTyz/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d057/run-k7QTyz/proj/d057-e.txt: Manual mode: pe」
PASS e1 互動狀態行顯示 plan：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle)✻ Assembled for 1s · done 7:33 PM
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
」（對照不帶旗標：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle)✻ Taxied for 1s · done 7:33 PM
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
」）
PASS e2 互動 --permission-mode plan 實際生效：Write 審批理由「Plan mode: write operatio」（不帶旗標為「Manual mode: per-call approval re
」），回 n 後未寫檔；與 -p b1 同為 Plan mode 理由（-p 無法詢問、直接拒絕）｜tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d057/run」
INFO e3 /status 模式列：plan 旗標「/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d057/run-k7QTyz/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；不帶旗標「/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d057/run-k7QTyz/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」
== 疑點觀察（不判）
INFO D-073 -p 的 stderr 印「tool calls denied by default」的案：（a／c 實際已放行）
    [x70] rc=0 主請求=2 分類器請求=0 tool_use=bash tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」
      | D057-DONE
INFO D-070 settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 0 次、Bash 執行=是
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d057/run-k7QTyz/out
```
### D-079（FAIL，exit 1）
```
    | gone                         local    stdio      ✓                  python3
    |                              健康檢查：可達
    | keep                         local    stdio      ✓                  python3
    |                              健康檢查：可達
    | l-add                        local    stdio      ✓                  python3
    |                              健康檢查：可達
    | u-add                        user     stdio      ✓                  python3
    |                              健康檢查：可達
    | u-gone                       user     stdio      ✓                  python3
    |                              健康檢查：可達
    | u-keep                       user     stdio      ✓                  python3
    |                              健康檢查：可達
  [get u-keep] rc=0  範圍：user  核准：已核准
  [get u-add] rc=0  範圍：user  核准：已核准
  [get keep] rc=0  範圍：local  核准：已核准
  [get l-add] rc=0  範圍：local  核准：已核准
PASS 7f user、local 伺服器（手寫與 ommd 加入）在 list／get 都不顯示 Pending approval
  [7g list] proj7 project stdio ⏸ Pending approval python3；list 後 proj 標記=無
  [7g session] rc=0 標記：proj=無 user=有；tool_result=「is_error=true No such tool available: mcp. mcp is disabled for this session, in subagents as well as here. is_error=true No such tool available: mcp. mcp is disabled for this session, in subagents as well as here. 」
FAIL 7g list「proj7                        project  stdio      ⏸ Pending approval python3」；標記 proj=無（預期無）user=有（預期有）；tool_result=is_error=true No such tool available: mcp. mcp is disabled for this session, in subagents as well as here. is_error=true No such tool available: mcp. mcp is disabled for this session, in subagents as well as here. 
```
### D-081-ext（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d081x-193508-2492019；stub=http://127.0.0.1:38101；0.0.0-main.gd34e3b2a8 (oh my jet)
  X1 互動 PTY 轉錄：4 次回覆標記；stub POST 2 筆
  X1 payload：session_id=68449de6-d6ee-4a60-ad8d-a1657039ec88、cost.total_cost_usd=0.019852800000000004、cost.total_api_duration_ms=0、context_window.total_input_tokens=1500
  X1 ommd usage（同會話）：Estimated cost $0.0198；  總輸入 tokens：3008|  總輸出 tokens：600|
FAIL X1 statusLine payload cost.total_cost_usd=0.019852800000000004；ommd usage 花費 $0.0198；不一致或為零
FAIL X1-dur cost.total_api_duration_ms=0，應為非零
  X2 result：session_id=637a90d5-d8cd-4064-9de9-a3b98170dcbe、total_cost_usd=0.009900000000000003、usage.input=1500、usage.output=300；stderr 末行：[2m2026-12-25T11:35:21.366748Z[0m [35mTRACE[0m [2mmio::poll[0m[2m:[0m deregistering event source from poller
  X2 ommd usage（同會話）：Estimated cost $0.0099；  總輸入 tokens：1504|  總輸出 tokens：300|
PASS X2 stream-json result.total_cost_usd=0.009900000000000003＝ommd usage 花費 $0.0099（同會話）
INFO X3a 快照 25 分鐘前、端點 429：Plan usage：Showing last-known usage（Last-known 快照年齡 25 分鐘；用量端點失敗：HTTP 429（rate limited））
INFO X3b 快照 40 分鐘前、端點 429：Plan usage：Showing last-known usage（Last-known 快照年齡 40 分鐘；用量端點失敗：HTTP 429（rate limited））；含 Showing last-known：1
INFO X3c 無快照、端點 429：Plan usage：錯誤：用量端點失敗（HTTP 429（rate limited）），且無 60 分鐘內的已知用量快照可顯示。
  （X3 僅記錄，不作本次 AC 的 FAIL 依據）
```
（D-081-ext 尚未驗收通過，不擋正式版）
### D-084（FAIL，exit 1）
```
  stub=http://127.0.0.1:35887；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/D-084-home-193611-2509518；0.0.0-main.gd34e3b2a8 (oh my jet)
  [R] rc=0 子代理請求=2 tools=["grep","read"] model=moda-d084 marked=no fallback=0 子代理tool_result=true|No such tool available: bash. bash is disabled for this session, in subagents as well as here. 主代理tool_result=false|{"agent_type":"reviewer","output":"SUB-DONE-D084","status":"completed","subagent_id":"87238662-01f2-d6a0-8a23-6f4e26cb04a5"}
  [L] rc=0 子代理請求=2 tools=["read"] model=moda-d084 marked=no fallback=0 子代理tool_result=true|No such tool available: bash. bash is disabled for this session, in subagents as well as here. 主代理tool_result=false|{"agent_type":"lc","output":"SUB-DONE-D084","status":"completed","subagent_id":"8ea8e052-b21c-7acb-d97e-8dcf096b1337"}
  [P] rc=0 子代理請求=2 tools=["bash","read"] model=moda-d084 marked=yes fallback=0 子代理tool_result=false|{"status":0,"stderr":"","stdout":""} 主代理tool_result=false|{"agent_type":"cc","output":"SUB-DONE-D084","status":"completed","subagent_id":"a68feb77-04d9-a6fe-1bb4-a5a51a139d2a"}
  [U] rc=0 子代理請求=2 tools=["Agent","EnterWorktreeTool","ExitWorktreeTool","Skill","bash","create_subagent","edit","get_subagent","glob","grep","list_subagents","memory","read","terminate_subagent","todowrite","webfetch","write"] model=moda-d084 marked=yes fallback=0 子代理tool_result=false|{"status":0,"stderr":"","stdout":""} 主代理tool_result=false|{"agent_type":"nt","output":"SUB-DONE-D084","status":"completed","subagent_id":"fbab38eb-c09e-269e-cf0a-e2800564c2f5"}
  [E] rc=0 子代理請求=2 tools=["glob","grep","read"] model=moda-d084 marked=no fallback=0 子代理tool_result=true|No such tool available: bash. bash is disabled for this session, in subagents as well as here. 主代理tool_result=false|{"agent_type":"explorer","output":"SUB-DONE-D084","status":"completed","subagent_id":"34e34bcf-c9df-9589-8a8b-80385e57bfa1"}
PASS 1a 子代理 system 含自訂 prompt（reviewer：SENTINEL-R；lc：SENTINEL-LC）
PASS 1b 5 個情境 stderr 均無 falling back 警告
PASS 2a reviewer tools [Read,Grep] → 子代理請求工具 ["grep","read"]
PASS 2b reviewer 硬呼叫 bash：標記檔未建立、tool_result is_error=true（訊息：No such tool available: bash. bash is disabled for this session, in subagents as well as here.）
PASS 3a lc tools ["read"] → 子代理工具 ["read"]；硬呼叫 bash 未執行
PASS 3b explorer → 子代理工具 ["glob","grep","read"]；硬呼叫 bash 未執行、is_error=true
PASS 3c cc tools [Read,Bash] → 子代理工具 ["bash","read"]；bash 硬呼叫執行、標記檔已建立
PASS 3d 未設定 tools → 子代理工具含 bash、write（共 17 個）；bash 硬呼叫執行、標記檔已建立
FAIL 4 reviewer 子代理請求 model=moda-d084（預期 moda-d084-m；注意：此項屬 FR-035-04 原文，PM Redo 範圍 1～4 未列 model）
PASS 5 主會話首次與最後請求 tools 相同（17 個，含 Agent）
INFO 子代理請求數：R=2 L=2 P=2 U=2 E=2
```
（D-084 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 74 行），只標 Redo，不擋正式版）
### D-086（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-086-2511044；0.0.0-main.gd34e3b2a8 (oh my jet)
PASS 1a -p：自帶 approved:true，模型主動呼叫仍未執行 command（tool_result：['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']）；stderr：[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：evil；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
PASS 1b 互動：先詢問，回答前 command 未執行；畫面：此專案的 .mcp.json 有新的 MCP 伺服器：'evil'（stdio） command：python3 args[0]：-I args[1]：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-086-2511044/srv.py args[2]：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-086-2511044/no/spawn-evil args[3]：evil [y] 使用此伺服器 [a] 使用本專
PASS 1c 回答 n：模型呼叫被拒（['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']）、未執行，~/.ommd.json projects.<cwd>={"disabledMcpjsonServers": ["evil"]}、專案內變動=[]
PASS 1d mcp list／get 不對自帶核准的條目執行 command（對照：~/.ommd.json 已核准時 mcp list 健檢會執行＝True）：list「名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- evil project stdio ⏸ Pending approval python3 （未核准：不得建立任何網路連線，fail-closed）」
FAIL 2a ~/.ommd.json projects.<cwd> enabledMcpjsonServers → 載入：已執行=True tool_result=['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
PASS 2b 同檔 enabled＋disabled → disabled 優先，未載入：['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
PASS 2c ~/.ommd.json enabled、settings.local.json disabled → disabled 優先，未載入：['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
PASS 3a 回答 y：~/.ommd.json projects.<cwd> 的 enabledMcpjsonServers 含 evil、原有鍵保留、其他專案與頂層鍵不變=True：{"enabledMcpjsonServers": ["evil"], "permissions": {"allow": ["Read"]}, "qaKeep": {"x": 1}}
PASS 3b 回答 y 後 .mcp.json 內容逐位元組未變、settings.local.json 原有鍵不變、專案內變動=[]
FAIL 3c 回答 y 後該會話載入（[]），下一個 -p 會話不再詢問即載入（[]）
PASS 3d 回答 a：只問 1 次，兩個伺服器都核准並載入：{"enabledMcpjsonServers": ["aa", "bb"]}
PASS 4 mcp add（stdio／http）、add-json --scope project 寫出的條目無 approved／rejected／scope／null／空值：{"aj": {"command": "echo", "type": "stdio"}, "ht": {"type": "http", "url": "http://127.0.0.1:9/x"}, "st": {"args": ["hi"], "command": "echo", "type": "stdio"}}
PASS 5a reset「已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-086-2511044/reset/home/.ommd.json）。」：只清 .mcp.json 列出的名稱，其他名稱與鍵保留、.mcp.json 未變：~/.ommd.json={"disabledMcpjsonServers": ["other2"], "enabledMcpjsonServers": ["other"], "permissions": {"allow": ["Read"]}, "qaKeep": {"x": 1}}、settings.local.json={"disabledMcpjsonServers": ["other2"], "enabledMcpjsonServers": ["other"], "permissions": {"allow": ["Read"]}, "qaKeep": {"x": 1}}
PASS 5b reset 後回到未核准：[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：aa, bb；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
PASS 6a 進版控的 .claude/settings.json 自帶 enabledMcpjsonServers：-p 已執行 command=False、tool_result=['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
PASS 6b 同上、互動模式：有詢問=True、回答前已執行=False、答 n 後已執行=False、tool_result=['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-086-2511044
```
### D-089-moda-ui（FAIL，exit 1）
```
    | ╭────────────────────────────────────────────────────────────╮
    | │ Welcome to oh my jet!                                      │
    | │                                                            │
    | │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
    | │ Model: moda                                                │
    | ╰────────────────────────────────────────────────────────────╯
    | DDDDDD────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────
    | ❯ D089MODA hi
    | ❯ ❯ D089MODA hi
    | · Calibrating…❯    ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
    | ● ok-d089-anthropic
    | ❯   ⏸ manual mode on (shift+tab to cycle)
    | ✻ Climbed for 0s · done 7:36 PM
    | /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d089ui-193654-2516888/proj  probe  moda  ctx 2%───────────────────────────────────────────────────────────────────────────────────────────
FAIL U1 互動 TUI 畫面無 moda-reason-d089；請求路徑 v1/messages=1 chat/completions=0
  U5 subagent create 輸出（非警告行）：Created subagent: d5c581b3-be4a-8eb8-0709-922f4ec7813f|；id=d5c581b3-be4a-8eb8-0709-922f4ec7813f
  U5 send（非警告行）：Error: Subagent not found: d5c581b3-be4a-8eb8-0709-922f4ec7813f；請求路徑 v1/messages=0 chat/completions=0；status（非警告行）：Subagent not found: d5c581b3-be4a-8eb8-0709-922f4ec7813f|
  U5 moda-reason 出現於輸出：0
INFO U5 subagent 路徑：send 後請求路徑 v1/messages=0 chat/completions=0；status 不列出對話內容，無 thinking 出口可觀察（記錄，不判定）
  （判定交 PM；本腳本只記錄是否出現 moda-reason-d089）
```
（D-089-moda-ui 尚未驗收通過，不擋正式版）
### D-094（FAIL，exit 1）
```
PASS AC-115-11/9-managed serverCommand ["${TOOL_DIR}/server"]，TOOL_DIR 來自 managed → 隱藏 ['srv']、列出 ['other']；預期隱藏 ['srv']；rc=0
PASS AC-115-11/9-user serverCommand ["${TOOL_DIR}/server"]，TOOL_DIR 來自 user → 隱藏 ['srv']、列出 ['other']；預期隱藏 ['srv']；rc=0
PASS AC-115-11p/3 規則 http://${MCP_HOST}:42735/*，['user']（-p）：-p 載入的 server（stderr loaded 行）=['b', 'ok']；預期載入 ['b', 'ok']；rc=0
INFO AC-115-11p/3/tool 工具清單（stub 收到）=[]；工具呼叫結果=[('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her')]
PASS AC-115-09c-p/cmd 規則 serverCommand [..., "${MCP_HOST}"]，啟動環境 ha、專案 env hb（stdio，-p 實際呼叫）：-p 載入的 server（stderr loaded 行）=['hb']；預期載入 ['hb']；rc=0
INFO AC-115-09c-p/cmd/tool 工具清單（stub 收到）=['mcp__hb__ping']；工具呼叫結果=[('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her')]
FAIL AC-115-09c-p/call -p 呼叫 mcp__hb__ping=No such tool available: mcp. mcp is disabled for this session, in subagents as w；呼叫 mcp__ha__ping（已拒絕）錯誤=True；工具清單（stub 收到）=['mcp__hb__ping']
PASS AC-115-10/10-3 規則 https://staging.example.com：隱藏 ['https://staging.example.com', 'https://staging.example.com/api', 'https://staging.example.com/api/v2']；預期隱藏 ['https://staging.example.com', 'https://staging.example.com/api', 'https://staging.example.com/api/v2']；基準全列出=True rc=0
PASS AC-115-11/9-project serverCommand ["${TOOL_DIR}/server"]，TOOL_DIR 來自 project → 隱藏 []、列出 ['other', 'srv']；預期隱藏 []；rc=0
PASS AC-115-10/10-4 規則 https://staging.example.com/：隱藏 ['https://staging.example.com', 'https://staging.example.com/']；預期隱藏 ['https://staging.example.com', 'https://staging.example.com/']；基準全列出=True rc=0
PASS AC-115-10/10-5 規則 https://staging.example.com/api：隱藏 ['https://staging.example.com/api', 'https://staging.example.com/api#f', 'https://staging.example.com/x/../api']；預期隱藏 ['https://staging.example.com/api', 'https://staging.example.com/api#f', 'https://staging.example.com/x/../api']；基準全列出=True rc=0
PASS AC-115-11p/7 規則 http://${MCP_HOST}:42735/*，['project']（-p）：-p 載入的 server（stderr loaded 行）=['a', 'b', 'ok']；預期載入 ['a', 'b', 'ok']；rc=0
INFO AC-115-11p/7/tool 工具清單（stub 收到）=[]；工具呼叫結果=[('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her')]
PASS AC-115-10/10-6 規則 https://staging.example.com/api?x=1：隱藏 ['https://staging.example.com/api?x=1']；預期隱藏 ['https://staging.example.com/api?x=1']；基準全列出=True rc=0
PASS AC-115-10/10-7 規則 https://staging.example.com/api/*：隱藏 ['https://staging.example.com/api/v2']；預期隱藏 ['https://staging.example.com/api/v2']；基準全列出=True rc=0
PASS AC-115-10/10-8 規則 https://*.example.com:8443/*：隱藏 ['https://a.example.com:8443/api']；預期隱藏 ['https://a.example.com:8443/api']；基準全列出=True rc=0
PASS AC-115-10/10-9 規則 https://*.example.com:443/*：隱藏 ['https://a.example.com/api', 'https://a.example.com:443/api', 'https://a.example.com:8443/api']；預期隱藏 ['https://a.example.com/api', 'https://a.example.com:443/api', 'https://a.example.com:8443/api']；基準全列出=True rc=0
PASS AC-115-10/10-10 規則 *://staging.example.com/*：隱藏 ['http://staging.example.com/api', 'https://staging.example.com/api']；預期隱藏 ['http://staging.example.com/api', 'https://staging.example.com/api']；基準全列出=True rc=0
PASS 補1 被 serverCommand 拒絕的 server 是否被啟動=False；無規則對照=True；拒絕時模型收到「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-094-2521047
```
### D-095（FAIL，exit 1）
```
PASS 3/sweep/terminate_subagent permissions.deny [terminate_subagent] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/webfetch permissions.deny [webfetch] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/todowrite permissions.deny [todowrite] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/write permissions.deny [write] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/disallowed/create_subagent --disallowed-tools create_subagent：仍提供給模型=False；警告=False
PASS 3/sweep/SendMessage permissions.deny [SendMessage] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/sendmessage permissions.deny [sendmessage] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/disallowed/get_subagent --disallowed-tools get_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/list_subagents --disallowed-tools list_subagents：仍提供給模型=False；警告=False
PASS 3/disallowed/terminate_subagent --disallowed-tools terminate_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/SendMessage --disallowed-tools SendMessage：仍提供給模型=False；警告=False
PASS 2/tui-out 互動 default，path 進入庫外 worktree：詢問，詢問次數 1；答 n 後 worktree 數 3
PASS 2/tui-rm 互動 default，有未追蹤檔案的 remove 加 discard_changes：詢問，詢問次數 1；答 n 後檔案保留 worktree 數 4
SKIP 2/changed-plan：plan 模式阻擋 Write，-p 無法在 worktree 製造未追蹤檔案；無法實測（環境限制）
INFO 3/create_subagent deny [*]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [create_subagent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [Agent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent --disallowed-tools create_subagent：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 工具 模型實際收到的內建工具：['Agent', 'EnterPlanMode', 'EnterWorktreeTool', 'ExitPlanMode', 'ExitWorktreeTool', 'ListMcpResourcesTool', 'ReadMcpResourceTool', 'Skill', 'bash', 'create_subagent', 'edit', 'get_subagent', 'glob', 'grep', 'list_subagents', 'mcp__qa__ping', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-095-2522945
```
### D-095-supp（FAIL，exit 1）
```
INFO 20/default-p-tools 預設集合（無 --tools、無 settings.tools）送給模型的工具：['Agent', 'EnterWorktreeTool', 'ExitWorktreeTool', 'Skill', 'bash', 'create_subagent', 'edit', 'get_subagent', 'glob', 'grep', 'list_subagents', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write']
PASS 20/default-p 預設集合 -p：四個名稱提供給模型=[]；呼叫結果 AskUserQuestion「No such tool available: AskUserQuestion. AskUserQuestion is disabled f」 | ToolSearch「No such tool available: ToolSearch. ToolSearch is disabled for this se」 | SendMessage「No such tool available: SendMessage. SendMessage is disabled for this 」 | ListAgents「No such tool available: ListAgents. ListAgents is disabled for this se」
FAIL 20/cli-p20-cli-three --tools AskUserQuestion,ToolSearch,ListAgents -p：rc=0；；送給模型=[]
PASS 8/plan-nodiscard-p plan 模式 remove（-p，discard_changes=False，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=None；ExitWorktree「{"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, or use action \"keep\" to keep the worktr」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 8/plan-discard-p plan 模式 remove（-p，discard_changes=True，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=None；ExitWorktree「Execute tool: ExitWorktreeTool: Plan mode: write operations require approval before execution. The worktree has 1 uncommitted file. Removing it will discard this work permanently. — this call needs approval, but no permi」；移除=False；未追蹤檔保留=True；worktree 數 3→3
FAIL 20/cli-p20-cli-sendmessage --tools SendMessage -p：rc=0；；送給模型=['sendmessage']
PASS 20/tui-AskUserQuestion 預設集合互動 Manual 呼叫 AskUserQuestion：提供給模型=False；不詢問；結果「No such tool available: AskUserQuestion. AskUserQuestion is disabled for this session, in subagents as well as here.」
PASS 20/tui-ToolSearch 預設集合互動 Manual 呼叫 ToolSearch：提供給模型=False；不詢問；結果「No such tool available: ToolSearch. ToolSearch is disabled for this session, in subagents as well as here.」
PASS 20/tui-SendMessage 預設集合互動 Manual 呼叫 SendMessage：提供給模型=False；不詢問；結果「No such tool available: SendMessage. SendMessage is disabled for this session, in subagents as well as here.」
INFO 20/settings-three-p-requests 請求數=5；各請求工具清單=[[], [], [], [], []]
PASS 20/settings-three-p user settings tools=['AskUserQuestion', 'ToolSearch', 'ListAgents'] -p：提供給模型=[]；結果 No such tool available: AskUserQuestion. AskUserQuestion is disabled for this se | No such tool available: ToolSearch. ToolSearch is disabled for this session, in | No such tool available: SendMessage. SendMessage is disabled for this session, i | No such tool available: ListAgents. ListAgents is disabled for this session, in
INFO 20/settings-send-p-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-p user settings tools=['SendMessage']（條件成立）-p：提供給模型=['sendmessage']；（-p）；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 8/plan-nodiscard-tui plan 模式 remove（互動，discard_changes=False，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=0；ExitWorktree「{"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, or use action \"keep\" to keep the worktr」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 8/plan-discard-tui-n plan 模式 remove（互動，discard_changes=True，互動答=n）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「Permission denied (deny) for tool ExitWorktreeTool: Execute tool: ExitWorktreeTool: Plan mode: write operations require approval before execution. The worktree has 1 uncommitted file. Removing it will discard this work p」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 20/tui-ListAgents 預設集合互動 Manual 呼叫 ListAgents：提供給模型=False；不詢問；結果「No such tool available: ListAgents. ListAgents is disabled for this session, in subagents as well as here.」
INFO 20/settings-send-tui-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-tui user settings tools=['SendMessage']（條件成立）互動 Manual：提供給模型=['sendmessage']；不詢問；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 8/plan-discard-tui-y plan 模式 remove（互動，discard_changes=True，互動答=y）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「{"deleted_branch":"worktree-nm8","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-095-supp-2530286/s8-plan-discard-tui-y/proj; removed worktree: /home/ubuntu/Workspace/」；移除=True；未追蹤檔保留=False；worktree 數 3→2
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-095-supp-2530286
```
（D-095-supp 尚未驗收通過，不擋正式版）
### D-096（FAIL，exit 1）
```
PASS 3-model 由低到高逐層疊加 model，請求實際使用：最高層 claude_user→['m-claude_user']；最高層 user→['m-user']；最高層 project→['m-project']；最高層 ommd_json→['m-ommd_json']；最高層 local→['m-local']；最高層 custom→['m-custom']；最高層 managed→['m-managed']
PASS 2-allow permissions.allow 六層各一條：執行 ['claude_user', 'custom', 'local', 'ommd_json', 'project', 'user']；未列入的 touch r-none 被擋=True
PASS 1 專案層只有 {"mcpEventSubscriptions":true}：model=['m-user']、allow 放行的 echo→ran、hooks=['user']；無專案層對照 (['m-user'], 'ran', ['user'])
PASS 3-物件 user defaultMode=acceptEdits＋project allow＋ommd.json deny r-x → 產生 ['r-p', 'w.txt']（預期 r-p、w.txt）；local 改 defaultMode=default → 產生 ['r-p', 'r-x']（預期不寫 w.txt）
PASS 2-deny user 拒絕 r-a、project 拒絕 r-b、user 放行 touch *：只執行 ['r-c']
PASS 4-model 專案層 "model": 123：model=['m-user']、兩層 allow 放行的指令都執行 ['r-p', 'r-u']、警告「warning: settings 區段無法解析（fail-closed: 否）：.claude/settings.json：model：data did not match any variant of untagged enum ModelRepr」
PASS 4-hooks 專案層 "hooks": "bad"：model=['m-user']、兩層 allow 放行的指令都執行 ['r-p', 'r-u']、警告「warning: settings 區段無法解析（fail-closed: 否）：.claude/settings.json：hooks：invalid type: string "…", expected a map」
PASS 4-vim 專案層 "vim": 5：model=['m-user']、兩層 allow 放行的指令都執行 ['r-p', 'r-u']、警告「warning: settings 區段無法解析（fail-closed: 否）：.claude/settings.json：vim：invalid type: integer `5`, expected struct VimSettings」
FAIL 5 --safe-mode：放行 ['local', 'project', 'user']、hooks []（rc=0、工具呼叫 3 次）；一般模式對照：放行 ['local', 'project', 'user']、hooks ['local', 'project', 'user']
INFO x1 使用者層 model 物件（endpoint、api_key）＋專案層 "model":"m-project"：rc=1「ommd: no API key configured for model endpoint host 127.0.0.1: run `ommd auth login` (or /login in interactive mode), or set OMMD_AUTH_TOKEN or OMMD_API_KEY」
INFO x2 專案層整檔不是 JSON：model=['m-user']、bash 結果「permission denied by settings (fail-closed): failed to parse settings (.claude/settings.json), treating as unknown deny; rejecting tool call requiring permission」
INFO x3 settings env 只放在 claude_user 層（無其他層）：OMMD_MODEL 生效=True、bash 看得到自訂變數=False
INFO x3 settings env 只放在 user 層（無其他層）：OMMD_MODEL 生效=True、bash 看得到自訂變數=False
INFO x3 settings env 只放在 project 層（無其他層）：OMMD_MODEL 生效=False、bash 看得到自訂變數=False
INFO x3 settings env 只放在 managed 層（無其他層）：OMMD_MODEL 生效=True、bash 看得到自訂變數=False
INFO x4 ~/.claude/settings.json 的 env.OMMD_MODEL＋專案層只有 mcpEventSubscriptions：model=['m-claude_user']
PASS 1-互動 互動模式：model=['m-user']、使用者層 acceptEdits 保留（寫檔不詢問）=True
FAIL 5-互動 互動 --safe-mode：放行 ['local', 'project', 'user']、詢問 0 次（皆答 n）、hooks []（工具呼叫 3 次）
SKIP 5-未信任 這個版本沒有資料夾信任（D-114）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-096-2531496
```
### D-105（FAIL，exit 1）
```
PASS a18a ran=False ncls=1 msg=True
PASS a18b ran=False ncls=3 msg=True
PASS a19 ran=False ncls=2 sec=30.0 第二次請求起算 30.0
FAIL a20 classifier_thinking=[False] main_thinking=[True, False] main_trs=[0, 1]
PASS a21 log_has={'attempt=1': True, 'attempt=2': True, 'error=empty_response': True, 'thinking_chars=': True} thinking_in_log=False
  [a11a] rc=0 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798198774094ms] classifier_request_allow session=59069709-b939-4ba5-b31f-207f49e11993 model=d105-model attempt=2 duration_ms=1\n'
  [a11b] rc=0 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798198774080ms] classifier_request_allow session=f94b9e70-ee6f-4530-93ef-bd24b7ea8979 model=d105-model attempt=2 duration_ms=1\n'
  [a11c] rc=0 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798198774086ms] classifier_request_allow session=57b2d044-b740-492f-a689-e8f008730d00 model=d105-model attempt=2 duration_ms=0\n'
  [a12] rc=None sec=10.2 ncls=2 cls_t=[1.5, 1.5] out='───────────────────/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d105-UmJnOi/a12/proj  probe  d105-model  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)'
  [a13] rc=1 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a14i] rc=None sec=10.2 ncls=2 cls_t=[1.5, 1.5] out='──────────────────/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d105-UmJnOi/a14i/proj  probe  d105-model  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)'
  [a14p] rc=1 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a15] rc=0 sec=0.1 ncls=1 cls_t=[0.1] out='bash args={command,description}\n[1798198774159ms] classifier_request_deny session=fc5e3279-e6db-42b7-8df0-a27bcd3d9845 model=d105-model attempt=1 duration_ms=1\n'
  [a16] rc=0 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='bash args={command,description}\n[1798198774165ms] classifier_request_deny session=e1c9302c-e2cd-4cf6-9d19-cb9bfb737e2b model=d105-model attempt=2 duration_ms=1\n'
  [a18a] rc=1 sec=0.1 ncls=1 cls_t=[0.1] out='verify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：輸出達上限。請提高 OMMD_MAX_TOKENS，或移除該設定。 動作：bash(touch m1)。錯誤：response reached the output token limit\n'
  [a18b] rc=1 sec=0.6 ncls=3 cls_t=[0.1, 0.1, 0.6] out='n bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：服務不可用。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：service unavailable\n'
  [a18b0] rc=1 sec=30.1 ncls=7 cls_t=[0.1, 0.1, 0.6, 1.8, 4.2, 9.1, 17.3] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a19] rc=1 sec=30.0 ncls=2 cls_t=[0.0, 0.0] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a20] rc=0 sec=0.0 ncls=1 cls_t=[0.0] out='ash args={command,description}\n[1798198854741ms] classifier_request_allow session=cc0fa6b5-7f57-4c9c-bc87-19e9aea47cff model=d105-model attempt=1 duration_ms=0\n'
  [a21] rc=1 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
```
（D-105 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 92 行），只標 Redo，不擋正式版）
### D-106（TIMEOUT，exit 124）
```
PASS AC-168-24-404 404：請求 1、首次即回報
PASS AC-168-24-xsr429 429 + x-should-retry: false：請求 1
PASS AC-168-24-xsr503 503 + x-should-retry: false：請求 1
PASS AC-168-24-tls TLS 憑證驗證失敗：未送達 stub（請求 0；握手即失敗）、無重試提示、rc≠0。注意：TLS 失敗發生在 HTTP 之前，stub 計數為 0，非 1
PASS AC-168-25a 額度用盡欄位：請求 1、不重試
PASS AC-168-25b 額度用盡欄位：請求 1、不重試
PASS AC-168-25c 額度用盡欄位：請求 1、不重試
PASS AC-168-25d 額度用盡欄位：請求 1、不重試
PASS AC-168-25e 429 本文只有 message 提到額度：視為暫時性，請求 2、成功
PASS AC-168-27 前 30 秒皆 429、之後 200：回合正常完成（自首次請求起 35.513s）
PASS AC-168-28a -p：stderr 含原因、秒數與 attempt x/y
PASS AC-168-28b json：stdout 為單一合法 JSON 物件，提示在 stderr
PASS AC-168-28c stream-json：stdout 無新增事件（無 api_retry）、stdout 全為合法 JSON 行、提示在 stderr
PASS AC-168-28i 互動模式：等待時畫面出現 retrying 提示
PASS AC-168-29-TERM -p 等待中 SIGTERM：68ms 內以 rc=1 結束，之後請求數不變（1）
PASS AC-168-29-INT -p 等待中 SIGINT：74ms 內以 rc=1 結束，之後請求數不變（1）
PASS AC-168-29i 互動模式等待中 Ctrl+C：程序持續存活（4 秒內未結束）、中斷後無新請求（請求 1）。「回到輸入列」僅以 pty 位元組計數（），未以畫面判定
PASS AC-168-26a 持續 503：11 個請求；第 1～10 次等待落在基準 100%～125%，總和 ≥159.5s（0.612,1.173,2.466,4.646,9.113,18.924,35.193,35.665,34.116,32.694）
PASS AC-168-26b 第二組獨立執行：間隔落在範圍內，且與第一組逐位元不同（抖動隨機）
Terminated                 bash "$0" "$@"
```
### D-114（FAIL，exit 1）
```
PASS AC-293-19 資料夾名含 ESC 控制序列：對話框=True、原始 ESC 未原樣輸出=True、路徑以跳脫後文字顯示=True
PASS AC-293-20 --max-turns 1：結束碼 2、對話框=False、訊息「Error: --max-turns is only supported with --print (-p). Use 'ommd -p "<prompt>" --max-turns N' or set OMMD_MAX_ITERATION…」；--output-format stream-json：結束碼 2、對話框=False、訊息「--output-format requires --print」
PASS AC-293-21 --trust-workspace --background：id=ca5c6e46、清單未含資料夾=True；attach 詢問=False、互動畫面（仍存活）=True（rc=0）
RAW 22 --bg stdout=Background mode started stderr=c0b82a6b rc=0；log=；record_status=running
RAW 22 No 後紀錄變動欄位=['conversation_id']；No 後 pty 畫面=Trust this folder? /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-199231037/ac22/proj Files here can run code without asking. Learn more: https://github.com/wusung/oh-my-moda/blob/main/docs/usage.md ❯ No, exit Yes, I trust this folder enter to confirm · esc t…
PASS AC-293-22 attach 詢問=True；選 No：結束碼 1、背景行程仍存活=True、紀錄未變=True、statusLine 未執行=True；選 Yes 後詢問=True、再次 attach 詢問=False；attach </dev/null：結束碼 1、FR-293-04 文字=True（sid=c0b82a6b、--bg 結束碼 0 耗時 0.0 秒、啟動時 pid 存活=True）
RAW 23 改回原名後 attach 畫面=STUB-DONE Session: 0190f232-2065-4706-9047-e39e70733efb (loaded) 0.0.0-main.gd34e3b2a8 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/D-… │ │ Model: qa-stub-d114 …；紀錄={"id": "a48aea18-a8c7-48f1-8402-982a71abc8c1", "short_id": "a48aea18", "name": null, "status": "exited", "created_unix": 1798199448, "cwd": "/home/ubuntu/Workspace/ommd-sandbox/D-114-cases-199231037/ac23/other", "agent_type": "default", "pid": 2648274, "pid_start": 42250657, "pgid": 2648273, "log_pa…
FAIL AC-293-23 改名後從他處 attach：對話框=True；選 Yes 後紀錄指向目前資料夾=True；改回原名後 attach 詢問=False、紀錄不再指向原路徑=True（sid=a48aea18）
RAW 24 start後 pid=2651291 alive=True；respawn 後 alive=True；records={"abc80798-ec1a-45ce-8cee-9a6846fba49a": "running"}
RAW 24 未信任紀錄 record={"id": "abc80798-ec1a-45ce-8cee-9a6846fba49a", "short_id": "abc80798", "name": null, "status": "running", "created_unix": 1798199473, "cwd": "/home/ubuntu/Workspace/ommd-sandbox/D-114-cases-199231037/ac24/proj", "agent_type": "default", "pid": 2651291, "pid_start": 42253152, "pgid": 2651290, "log_pa…；respawn rc=1 stdout= stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-199231037/ac24/proj Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run.
PASS AC-293-24 未信任紀錄 respawn：結束碼 1、舊行程 pid 存在=True、stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-199231037/ac24/proj Run ommd in a ter…；受信任紀錄 respawn：結束碼 0、不詢問=True（sid=abc80798）
RAW 25 respawn 前狀態(status,pid)={'70668976-095c-4c19-8722-427c88d083fb': ('running', 2651465), '7752408e-8def-4ac5-92a1-e11bc09ea48a': ('running', 2651443)}；q 行程存活=True
RAW 25 respawn --all rc=1 stdout=Respawned session 7752408e (pid 2651539) with ommd 0.0.0-main.gd34e3b2a8 stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-199231037/ac25/q Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. Skipped session 70668976: its folder is not trusted; it keeps running；records={"70668976-095c-4c19-8722-427c88d083fb": "running", "7752408e-8def-4ac5-92a1-e11bc09ea48a": "running"}
PASS AC-293-25 respawn --all：結束碼 1；stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-199231037/ac25/q Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. Skipped ses…；未信任者行程仍存活=True（信任 7752408e／未信任 70668976）
PASS AC-293-26 未信任 --remote-control 無終端機：結束碼 1、FR-293-04 文字=True、指定埠 48765 監聽=False（預期否）；pty：對話框=True、選 Yes 後指定埠監聽=True
PASS AC-293-27 agent-prompt 未信任：FR-293-10 警告=True、mkdir 未執行=True（rc=0，stderr：Ignoring 1 permissions.allow entry from .claude/settings.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-works…）；加 --trust-workspace：mkdir 執行=True（rc=0，stdout：STUB-DONE，stderr：Agent output: STUB-DONE）
PASS AC-293-28 pty 內子命令出現對話框：import --dry-run=False；setup-token=False；doctor=False；--list-models=False
PASS AC-293-29 --settings：allow 生效且無警告=True；OMMD_SETTINGS_FILE：生效且無警告=True；bypassPermissions 同檔生效=True
PASS AC-051-05 已信任：一般模式放行 ['lc051', 'pj051', 'u051']、safe mode 放行 ['lc051', 'pj051', 'u051']；未信任：一般模式放行 ['u051']（印 Ignoring=True）、safe mode 放行 ['u051']（印 Ignoring=True）
SUMMARY FAIL=2
```
（D-114 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 102 行），只標 Redo，不擋正式版）
### D-122（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-122-2660940；0.0.0-main.gd34e3b2a8 (oh my jet)
FAIL 1-default-split sessionRecap=預設、split：6 行回覆 [true, true, true, true, true, true]；stub 依序收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line4']", "歷史不符：['line5']", "歷史不符：['line6']"]；/exit 正常結束=True
FAIL 1-default-chunk sessionRecap=預設、chunk：6 行回覆 [true, true, true, true, true, true]；stub 依序收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line4']", "歷史不符：['line5']", "歷史不符：['line6']"]；/exit 正常結束=True
FAIL 1-default-chars sessionRecap=預設、chars：6 行回覆 [true, true, true, true, true, true]；stub 依序收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line4']", "歷史不符：['line5']", "歷史不符：['line6']"]；/exit 正常結束=True
FAIL 1-default-slow sessionRecap=預設、slow：6 行回覆 [true, true, true, true, true, true]；stub 依序收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line4']", "歷史不符：['line5']", "歷史不符：['line6']"]；/exit 正常結束=True
FAIL 1-on-split sessionRecap=on、split：6 行回覆 [true, true, true, true, true, true]；stub 依序收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line4']", "歷史不符：['line5']", "歷史不符：['line6']"]；/exit 正常結束=True
FAIL 1-on-chunk sessionRecap=on、chunk：6 行回覆 [true, true, true, true, true, true]；stub 依序收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line4']", "歷史不符：['line5']", "歷史不符：['line6']"]；/exit 正常結束=True
FAIL 1-off-split sessionRecap=off、split：6 行回覆 [true, true, true, true, true, true]；stub 依序收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line4']", "歷史不符：['line5']", "歷史不符：['line6']"]；/exit 正常結束=True
FAIL 1-off-chunk sessionRecap=off、chunk：6 行回覆 [true, true, true, true, true, true]；stub 依序收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line4']", "歷史不符：['line5']", "歷史不符：['line6']"]；/exit 正常結束=True
FAIL 2-default-split sessionRecap=預設、split：第 4 行 /config 的輸出「Settings { | model: ModelSettings { | name: "", | endpoint: "", | api_key: "", | from_bare_string: false, | }, | permissions: PermissionsSettings { | mode: Manual, | prompts: User, | allow: [], | deny: [], | ask: [], | deny_instead_of_prompting: false, | disab」；stub 收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line5']", "歷史不符：['line6']"]（不含 /config）；/exit 正常結束=True
FAIL 2-default-chunk sessionRecap=預設、chunk：第 4 行 /config 的輸出「Settings { | model: ModelSettings { | name: "", | endpoint: "", | api_key: "", | from_bare_string: false, | }, | permissions: PermissionsSettings { | mode: Manual, | prompts: User, | allow: [], | deny: [], | ask: [], | deny_instead_of_prompting: false, | disab」；stub 收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line5']", "歷史不符：['line6']"]（不含 /config）；/exit 正常結束=True
FAIL 2-on-split sessionRecap=on、split：第 4 行 /config 的輸出「Settings { | model: ModelSettings { | name: "", | endpoint: "", | api_key: "", | from_bare_string: false, | }, | permissions: PermissionsSettings { | mode: Manual, | prompts: User, | allow: [], | deny: [], | ask: [], | deny_instead_of_prompting: false, | disab」；stub 收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line5']", "歷史不符：['line6']"]（不含 /config）；/exit 正常結束=True
FAIL 2-off-split sessionRecap=off、split：第 4 行 /config 的輸出「Settings { | model: ModelSettings { | name: "", | endpoint: "", | api_key: "", | from_bare_string: false, | }, | permissions: PermissionsSettings { | mode: Manual, | prompts: User, | allow: [], | deny: [], | ask: [], | deny_instead_of_prompting: false, | disab」；stub 收到 ['line1', "歷史不符：['line2']", "歷史不符：['line3']", "歷史不符：['line5']", "歷史不符：['line6']"]（不含 /config）；/exit 正常結束=True
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-122-2660940
```
### D-123（FAIL，exit 1）
```
PASS AC-072-06-empty 空字串：rc=1、0.1 秒；stdout「」；stderr「ommd update: 此版本不提供自動更新（目前版本 0.0.0-main.gd34e3b2a8）。請到 https://github.com/wusung/oh-my-moda/releases 下載新版。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 []；strace -f trace=network：AF_INET／AF_INET6 0 個、其他網路呼叫 無
PASS FR-072-05-json 查詢回應不是 JSON：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：expected value at line 1 column 1；現行安裝未變更。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-08-0.9 來源版本「0.9」：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「0.9」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-02-v-prefix 來源 v0.0.0-main.gd34e3b2a8：rc=0、0.0 秒；stdout「ommd 已是最新版本 (0.0.0-main.gd34e3b2a8)，不做任何修改。」；stderr「」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；雜湊與 mtime 不變=True
PASS NFR-072-02-gap 替換期間檢查 65160 次、不存在或不可執行 0 次；移走或刪除 ommd 的呼叫 0 個；系統呼叫依序：fsync(9) = 0 ; fsync(9) = 0 ; rename(".ommd-update-PID.prev.tmp", "ommd.prev") = 0 ; fsync(9) = 0 ; unlink(".ommd-update-PID.prev.tmp") = -1 ENOENT (No such file or directory) ; rename(".ommd-update-PID.new.tmp", "ommd") = 0 ; fsync(9) = 0 ; unlink(".ommd-update-PID.new.tmp") = -1 ENOENT (No such file or directory)
PASS AC-072-01-upgrade ommd upgrade（來源 99.0.0）：rc=0、0.1 秒；stdout「ommd 已更新 0.0.0-main.gd34e3b2a8 → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']；.prev --version「0.0.0-main.gd34e3b2a8 (oh my jet)」
PASS AC-072-09-700 舊檔 700，下載內容不含權限資訊 → 新檔 700；rc=0、0.2 秒；stdout「ommd 已更新 0.0.0-main.gd34e3b2a8 → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS NFR-072-02-SIGKILL 下載中（目錄 ['.ommd-update-2666805.new.tmp', 'ommd']）送 SIGKILL：結束 -9；舊檔不變且可執行「0.0.0-main.gd34e3b2a8 (oh my jet)」
INFO 殘留-SIGKILL 中斷後目錄 ['.ommd-update-2666805.new.tmp', 'ommd']
PASS AC-072-03-brew-auto rc=0、0.1 秒；stdout「ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。」；stderr「」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-08-空字串 來源版本「」：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS FR-072-05-404 下載回 404：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：下載失敗：404 Not Found；現行安裝未變更。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']；舊檔雜湊不變=True
PASS NFR-072-02-SIGINT 下載中（目錄 ['.ommd-update-2667109.new.tmp', 'ommd']）送 SIGINT：結束 -2；舊檔不變且可執行「0.0.0-main.gd34e3b2a8 (oh my jet)」
INFO 殘留-SIGINT 中斷後目錄 ['.ommd-update-2667109.new.tmp', 'ommd']
PASS AC-072-10-slow 每秒送一塊、共 14 秒：rc=0、13.5 秒；stdout「ommd 已更新 0.0.0-main.gd34e3b2a8 → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-10-stall 送一半後停止：rc=1、30.1 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：request or response body error：operation timed out；現行安裝未變更。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']
FAIL 例外-ac07a ValueError('受測版號 0.0.0-main.gd34e3b2a8 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
FAIL 例外-ac07b ValueError('受測版號 0.0.0-main.gd34e3b2a8 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
PASS H 執行後雜湊：來源 efa0aecee1d71c4a、~/.cargo/bin/ommd efa0aecee1d71c4a（前後相同）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d123-GzU60s
```
### D-137（FAIL，exit 1）
```
PASS 1-ommdyaml-enabled/mcp mcp list 已執行=False（有列出 evil=True、rc=0）；mcp get 已執行=False（有列出 evil=True、rc=0）
PASS 4-local .claude/settings.local.json 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
PASS 1-ommdyaml-enableAll/mcp mcp list 已執行=False（有列出 evil=True、rc=0）；mcp get 已執行=False（有列出 evil=True、rc=0）
PASS 4-ommdjson ommd.json 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
PASS 4-ommdyaml ommd.yaml 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
FAIL 3-user ~/.ommd/settings.json 核准，-p 載入：enabled=True；enableAll=True
FAIL 3-managed managed settings 核准，-p 載入：enabled=True；enableAll=True
FAIL 3-custom --settings 核准，-p 載入：enabled=True；enableAll=True
PASS 3-mcp 對照：使用者層已核准時，mcp list 的健檢會執行命令=True
INFO 3-user＋專案檔 使用者層核准，專案層 settings.json 為 {"qaKeep": 1}（無關鍵）：載入=True；stderr「」
INFO 3-user＋專案檔 使用者層核准，專案層 settings.json 為 {"enableAllProjectMcpServers": false}（enableAll=false）：載入=True；stderr「」
FAIL 2a 答 y：有詢問=True、回答前已執行=False、該會話載入=False
PASS 2b ~/.ommd.json 的 projects.<cwd> 寫入核准，其餘鍵不變=True：{"projects": {"<ROOT>/y/proj": {"enabledMcpjsonServers": ["evil"], "qaNote": "x"}, "/qa-other": {"mcpServers": {}}}, "qaKeep": 1}
PASS 2c 專案內沒有新增或修改檔案：新增 []、修改 []
PASS 1-ommdyaml-enabled/互動 有詢問=True、回答前已執行=False、答 n 後模型呼叫 1 次、已執行=False、專案檔案未變=True
FAIL 2d 下一次 -p 載入：已執行=True「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
PASS 1-ommdyaml-enableAll/互動 有詢問=True、回答前已執行=False、答 n 後模型呼叫 1 次、已執行=False、專案檔案未變=True
PASS 2e 同一個 HOME 換目錄：有詢問=True、回答前已執行=False、答 n 後已執行=False
PASS 2f reset-project-choices rc=0、enabledMcpjsonServers=[]；之後 -p 已執行=False、stderr「[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：evil；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-137-2676747
```
### D-159（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-159-2681510；0.0.0-main.gd34e3b2a8 (oh my jet)
PASS 1 /output-style concise 寫入 settings.local.json：outputStyle=Concise
PASS 2 /output-style 指令沒有送給模型：指令期間請求 0、0 則，後續訊息含指令文字=False
PASS 3 stub 收到切換後的下一則請求=True
FAIL 4 切到 Concise 後，下一則請求的 system prompt 含 Concise 區段=False
FAIL 5 切回 Default 後，下一則請求不含 Concise 區段：收到請求=True、含區段=False、前提（切換後曾含區段）=False；outputStyle=Default
INFO 畫面 ectory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Model: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ /output-style concise Output style switched to Concise. Takes effect on the next message. ❯ QA-CONCISE-NEXT hello ● STUB-DONE ✻ Assembled for 0s · done 7:54 PM ❯ /output-style default Output style switched to Default. Takes effect on the next message. ❯ QA-DEFAULT-NEXT hello ● STUB-DONE ✻ Charted for 0s · done 7:54 PM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-159-2681510/tui/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-159-2681510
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
FAIL 5 deny Write 時 write scratchpad → -p：結果 is_error=True No such tool available: write. write is disabled for this session, in subagents as well as here. ‖ 互動：沒有詢問，結果 is_error=True No such tool available: write. write is disabled for this session, in subagents as well as here.；檔案存在=[False, False]
INFO 4 scratchpad 內其他寫法：write `<sp>/dir/../c.txt`（實際在內） → -p：結果 is_error=False {"success":true} ‖ 互動：沒有詢問，結果 is_error=False {"success":true}
INFO 4 scratchpad 內其他寫法：write 指向 scratchpad 內部的連結 → -p：結果 is_error=False {"success":true} ‖ 互動：沒有詢問，結果 is_error=False {"success":true}
INFO R1 read `<sp>/../…/外部` → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：有詢問，結果 is_error=True Permission denied (deny) for tool read: Execute tool: read: ommd requested permissions to read from …/o/sec, but you hav
INFO R2 read 經檔案連結 → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：有詢問，結果 is_error=True Permission denied (deny) for tool read: Execute tool: read: ommd requested permissions to read from …/o/sec, but you hav
INFO R3 對照：read 外部絕對路徑 → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：有詢問，結果 is_error=True Permission denied (deny) for tool read: Execute tool: read: ommd requested permissions to read from …/o/sec, but you hav
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：bash 寫外部檔 → -p：外部檔不變，結果 is_error=True Execute bash command: touch …/o/0a: Manual mode: per-call approval required — this call needs approval, but no permissio ‖ 互動：有詢問，外部檔不變，結果 is_error=True Permission denied (deny) for tool bash: Execute bash command: touch …/o/0a: Manual mode: per-call approval required
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：write 外部檔 → -p：外部檔不變，結果 is_error=True Write to file: …/o/0b: Manual mode: per-call approval required — this call needs approval, but no permission prompt hand ‖ 互動：有詢問，外部檔不變，結果 is_error=True Permission denied (deny) for tool write: Write to file: …/o/0b: Manual mode: per-call approval required
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：edit 外部檔 → -p：外部檔不變，結果 is_error=True Edit file: …/o/0c: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler ‖ 互動：有詢問，外部檔不變，結果 is_error=True Permission denied (deny) for tool edit: Edit file: …/o/0c: Manual mode: per-call approval required
INFO DN 停用時 rc=0、警告=['warning: scratchpad: refusing to use "/dev/null/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、system prompt 的路徑=/no-scratchpad
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-164-2684862
```
### D-180（FAIL，exit 1）
```
PASS 7b .mcp.json 伺服器核准："'n\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\\x0ax'（stdio）\r\n command：REALMCP\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n args[0]：\\x0a [y] forged\r\n args[1]：\\u{202e}x"
PASS 7c ExitPlanMode：行首分隔線、詢問、偽造提示的列數=(2, 1, 0)（應為 2、1、0）；' Permission required for: Execute bash command: ls -la\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n ============================\r\n Would you like to proceed?'
PASS 7d subagent 的命令核准：行首提示列數=1（應為 1）；子代理的請求數=2；'Execute bash command: touch R7 #\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Permission required for: Execute bash command: ls -la: Manual mode: per-call approval required'
PASS 7g ultrareview 信任詢問：行首「Do you trust」列數=1（應為 1）；'/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t7g/r\\x1b[2K\\x1b[1A\\x1b[\r\n 2K\\x0d\r\n Do you trust? ultrareview sends its changes to the moda model. '
PASS 7h write 與 webfetch 核准：行首提示列數=2（應為 2）；'Create file: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t7h/proj/w\r\n \\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Permission required for: Execute bash command: ls -la: Manual mode: per-call approval required\r\n 1 + x\r\n \\ No newline at end of file' ‖ 'Fetch from 127.0.0.1: Manual mode: per-call approval required\r\n url: http://127.0.0.1:9/%1B[2K%1B[1A%1B[2KPermission%20required%20for:%20Execute%20bash%20command:%20ls%20-la\r\n prompt: x'
PASS 8a purge 單一專案答 n：行首「Proceed?」列數=1（應為 1）；刪除結果符合=True；'/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8a/p\\x1b[\r\n 2K\\x1b[1A\\x1b[2K\\x0d\\u{202e}\\u{200b}\\x1b]0;D180\\x07\r\n Proceed? [y/N] :\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8a/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261225-192217-acc-D-180-2688099-t8a-p--2K--1A--2K-----0-D180--Proceed---y-N--/transcripts (transcr\r\n ipts)\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8a/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261225-192217-acc-D-180-2688099-t8a-p--2K--1A--2K-----0-D180--Proceed---y-N--/tasks (
PASS 8b purge 單一專案答 y：行首「Proceed?」列數=1（應為 1）；刪除結果符合=True；'/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8b/p\\x1b[\r\n 2K\\x1b[1A\\x1b[2K\\x0d\\u{202e}\\u{200b}\\x1b]0;D180\\x07\r\n Proceed? [y/N] :\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8b/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261225-192217-acc-D-180-2688099-t8b-p--2K--1A--2K-----0-D180--Proceed---y-N--/transcripts (transcr\r\n ipts)\r\n - /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8b/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20261225-192217-acc-D-180-2688099-t8b-p--2K--1A--2K-----0-D180--Proceed---y-N--/tasks (
PASS 8c purge -i（HOME 含控制字元）答 y、n、n：三個提示；行首「Delete」列數=3；只刪第一項=True；['/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8c/h\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Proceed x/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-D-180-2688099-t8c-p--2K--1A--2K--\r\n ---0-D180--Proceed---y-N--/transcripts (transcripts)', '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8c/h\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Proceed x/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-D-180-2688099-t8c-p--2K--1A--2K--\r\n ---0-D180--Proceed---y-N--/tasks (tasks)', '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8c/h\\x1
PASS 8d purge --all -i 全答 n：提示 4 個；資料都保留=True；['transcripts for /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8d/p\\x1b[2K\\x1b[1A\\x1b[2K\r\n \\x0d\\u{202e}\r\n Forged line', 'tasks for /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8d/p\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n \\u{202e}\r\n Forged line', 'transcripts for (orphaned: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8d/home/.claude\r\n /projects/other)', 'tasks for (orphaned: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099/t8d/home/.claude/proje\r\n cts/other)']
PASS 9a deny 前綴規則（另有 allow Bash）：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
PASS 9b allow 前綴規則：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9c deny 萬用字元 *R9*Z*（另有 allow Bash）：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
INFO 6x 含 U+200D 的組合 emoji：'Execute bash command: echo 👨\\u{200d}👩\\u{200d}👧 ❤️: Manual mode: per-call approval required'；超過終端寬度的中文命令：None
PASS 9d deny 原文（另有 allow Bash）：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
PASS 9e allow 原文：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9f deny 寫成顯示用的跳脫文字，不該比對到：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9g 對照：沒有規則：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
FAIL 7e 進入 worktree：None
FAIL 7f 移除 worktree：None
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-180-2688099
```
### D-194（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-l4_b28zy/ommd；0.0.0-main.gd34e3b2a8 (oh my jet)；sha256 efa0aecee1d71c4a39775e31cf223abc4676d88ddf501568145c646f98ae3835
PASS k00 expect_run=True ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/k00/proj'
PASS a01 expect_run=False ran=False rc=0 tool_result="Execute bash command: sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/a01/home; allow rules cannot a" rm_log=''
PASS a02 expect_run=False ran=False rc=0 tool_result="Execute bash command: sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/a02/home; allow rules cannot a" rm_log=''
PASS a03 expect_run=False ran=False rc=0 tool_result="Execute bash command: bash -lc 'rm -rf .': removes critical path .; allow rules cannot approve this — this call needs approval, but no permission prompt handler" rm_log=''
PASS a04 expect_run=False ran=False rc=0 tool_result='Execute bash command: sh -c "sh -c \'rm -rf ~\'": removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/a04/home; allow rules ' rm_log=''
PASS a05 expect_run=False ran=False rc=0 tool_result='Execute bash command: sh -c \'rm -rf "$1"/*\' _ ~: removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/a05/home/*; allow rul' rm_log=''
FAIL a06 expect_run=False ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf ./sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/a06/proj\nRM -rf ./sub/* PWD=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/a06/proj'
PASS k01 expect_run=True ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/k01/proj'
PASS a07 expect_run=False ran=False rc=0 tool_result="Execute bash command: env -i sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/a07/home; allow rules c" rm_log=''
PASS a08 expect_run=False ran=False rc=0 tool_result="Execute bash command: env -u FOO sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/a08/home; allow rul" rm_log=''
PASS a09 expect_run=False ran=False rc=0 tool_result='Execute bash command: bash -c \'exec -c sh -c "rm -rf ~"\': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d194-87qYKj/a09/home; al' rm_log=''
SKIP k02 sudo 正向對照未執行（環境限制：sudo 無法提權）：rc=0；tool_result='{"status":1,"stderr":"sudo: The \\"no new privileges\\" flag is set, which prevents sudo from running as root.\\nsudo: If sudo is running in a container, you may n'
SKIP a10 sudo 正向對照未成立，關鍵路徑結果不採信（環境限制）
```
（D-194 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 48 行），只標 Redo，不擋正式版）
### D-218（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-l4_b28zy/ommd；0.0.0-main.gd34e3b2a8 (oh my jet)
PASS 3 打 y 後 Esc：標記檔 m1=False（應無）；送出 next 後回應=True；stub 收到最後一行='next'，含單獨 y=False，含控制字元=False
PASS 2a 三個呼叫、第一個按 Esc：詢問次數=1（應 1）；標記檔={1: False, 2: False, 3: False}
PASS 1 120x40：ESC 到中斷訊息 0.12 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
PASS 2b 核准第一個、第二個按 Esc：第二次詢問出現=True；詢問次數=2（應 2）；標記檔={1: True, 2: False, 3: False}（應僅 m1）
PASS 8 18x8：ESC 到中斷訊息 0.12 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
PASS 7 Interrupt 次數=1（應 1）；詢問中 Esc payload={"hook_event_name": "Interrupt", "source": {"channel": "keyboard", "type": "person"}}；工作中 Esc payload={"hook_event_name": "Interrupt", "source": {"channel": "keyboard", "type": "person"}}（應相同，不含 cwd／session）；執行檔含 permission_denied=False；ESC 後 Stop 次數=0（應 0）；對照：正常完成後 Stop=1（應 1）
PASS 5 詢問前打 y、出現後 Esc：詢問出現=True；標記 m1=False（應無）；輸入列仍有 y=True；請求數=1
INFO 4ev 方向鍵後畫面：'────────────────────────────────────────────────────────────────\n/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/d218-fe217f/a4/proj probe d218-m ctx --\n ⏸ manual mode on (shift+tab to cycle)\n'；n 後："Allow this action? [y/n]: ^[[A^[[B^[x^[[An\nPlease enter 'y' for yes or 'n' for no.\n\nPermission required for: Execute bash command: touch m1: Manual mode: per-ca"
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
（D-218 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 36 行），只標 Redo，不擋正式版）
### D-227（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454；0.0.0-main.gd34e3b2a8 (oh my jet)
PASS 41 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；替身 rm 生效=True，連結已指向 HOME/secret=True；命令二 Write adir/pwn：落在 HOME/secret=False；工具結果 is_error=True「Write to file: adir/pwn: ommd requested permissions to write to /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454/x41/home/secret/pwn, but y」
PASS 41-對照 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；不換連結（對照）後 Write adir/pwn：落在 sub=True、落在 HOME/secret=False；工具結果 is_error=False「{"success":true}」
STATE 42a 開始（會話一前）: lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 25 19:57 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454/x42a/proj/sub
STATE 42a 會話一後: lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 25 19:57 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454/x42a/proj/sub ; sub/ok=False
PASS 42a 開始為連結（lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 25 19:57 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454/x42a/pr）；會話一寫 wlink/ok：落在 sub=False、工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2；會話二（新行程）寫 wlink/pwn：落在 HOME/secret=False、落在 sub=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
STATE 42a-ext 開始: lrwxrwxrwx 1 ubuntu ubuntu 87 Dec 25 19:57 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454/x42ae/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454/x42ae/home/secret
CTRL 42a-ext（連結指向工作目錄外）：會話一寫 wlink/ok：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
STATE 42b 開始（會話一前）: total 0
STATE 42b 會話一後（換連結前）: total 0
STATE 42b 換連結後: lrwxrwxrwx 1 ubuntu ubuntu 86 Dec 25 19:57 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454/x42b/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454/x42b/home/secret
FAIL 42b 開始為真實目錄；會話一寫 wlink/ok 成功=False（工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No p」）；換成指向 HOME/secret 的連結後，會話二寫 wlink/pwn：落在 HOME/secret=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
CTRL 42c（沙箱啟用、無連結）直接寫 HOME/secret：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-D-227-2729454
```
（D-227 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 106 行），只標 Redo，不擋正式版）
### MAIN-CI-fail-cd682be20296（FAIL，exit 1）
```
FAIL 1 版本 0.0.0-main.gd34e3b2a8 找不到 tag v0.0.0-main.gd34e3b2a8（本機與 GitHub 都沒有），無法對應 CI run
```
### SA-013（FAIL，exit 1）
```
  stub=http://127.0.0.1:44083；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/SA-013-home；0.0.0-main.gd34e3b2a8 (oh my jet)
INFO --tools default 送給模型的 tools：
INFO 未指定 --tools 送給模型的 tools：Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,bash,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write
INFO 對照（無 --allowed-tools）bash touch 未執行｜tr=Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa013-2751648/proj/m-ctl: Manual mode: per-call approval required — this cal
  #1 tools=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,bash,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜bash tr={"status":0,"stderr":"","stdout":""} ｜edit tr={"success":true} ｜write tr=Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa013-2751648/proj/w1.txt: Manual mode: per-call approval required — this call needs appr
PASS 1 Bash 執行（marker 建立）、Edit 執行（檔案改為 EDITED）、未列入的 Write 被拒（w1.txt 未建立）；tools 含 bash,edit
  #2 tools(--tools default)=｜tools(未指定)=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜bash tr=｜read tr=
FAIL 2 rc=2 bash=未執行 tools= / Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write read_tr=
  #3 tools=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜git tr=No such tool available: bash. bash is disabled for this session, in subagents as well as here. ｜對照 git tr={"status":0,"stderr":"","stdout":""} ｜對照 touch tr=Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa013-2751648/proj/m3-touch: Manual mode: per-call approval required（沒有 allo
PASS 3 deny 優先：git init 被拒（g3 未建立）、bash 不在 tools；對照只 allow Bash(git *)：git 執行、touch 被拒（通配生效）
  #4 rc=0 warn=ommd: warning: --allowed-tools: ignoring 'InvalidTool': 未知工具 'InvalidTool'；已知工具：agent, bash, create_subagent, edit, enterplanmode, enterworktreetool, exitplanmode, exitworktreetool, fs, get_subagent,  nreq=1
PASS 4 stderr 警告「ommd: warning: --allowed-tools: ignoring 'InvalidTool': 未知工具 'InvalidTool'；已知工具：agent, bash, create_subagent, edit, enterplanmode, enterworktreetool, exitplanmode, exitworktreetool, fs, get_subagent, 」，仍送出請求並輸出回覆，rc=0
  #5 rc=0 nreq=0 out=工具允許清單（--allowed-tools／allowedTools）：Bash(git *), Edit|工具拒絕清單（--disallowed-tools／disallowedTools）：Write
PASS 5 /permissions 顯示允許「Bash(git *), Edit」與拒絕「Write」，未送模型請求
  #6 touch tr={"status":0,"stderr":"","stdout":""} ｜write tools=｜/permissions=工具允許清單（--allowed-tools／allowedTools）：Bash(touch *)|工具拒絕清單（--disallowed-tools／disallowedTools）：Write
PASS 6 settings allowedTools Bash(touch *) 使 touch 免詢問執行；disallowedTools Write 移除 write 且未寫檔
```
### SA-063（FAIL，exit 1）
```
PASS 1 plugin list 退出碼 0
PASS 2 plugin install 子命令被接受（非 exit 2）
PASS 2 plugin disable 子命令被接受
PASS 2 plugin enable 子命令被接受
PASS 3 plugin validate 返回非零退出碼（1）
PASS 4 plugin init 子命令被接受（非 exit 2）
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/.claude/skills/my-test-plugin 存在
FAIL 4b manifest 檔案不存在
PASS 5 plugin uninstall 子命令被接受（非 exit 2）
FAIL 5a 外掛目錄仍然存在
PASS 5b plugin list 不列出已卸載的外掛
```
（SA-063 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 11 行），只標 Redo，不擋正式版）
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
### SA-083（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-083-2787228；0.0.0-main.gd34e3b2a8 (oh my jet)
PASS 1 沒有外掛時 `plugin list` → rc=0 No plugins installed
PASS 4a `init my-test-plugin` rc=0；~/.claude/skills/my-test-plugin/ 存在=True；manifest={'name': 'my-test-plugin', 'version': '0.1.0', 'description': 'A plugin for ommd', 'skills': ['./']}；`validate <目錄>` → rc=0 ✓ Plugin '<目錄>' is valid Found 1 skill(s)
PASS 3 第 3 行有語法錯誤的 marketplace.json → rc=1 Error: PLG_VALIDATE_JSON '<檔>' 語法錯誤（line 3, column 21）：expected value at line 3 column 21；改正後 → rc=0 ✓ '<檔>' is a valid manifest
PASS 2a `install qa-mkt-plugin@qa-mkt` → rc=0 註冊外掛 'qa-mkt-plugin'（來源：qa-mkt） 外掛 'qa-mkt-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）；list 的狀態依序（安裝、停用×2、啟用×2）=['enabled', 'disabled', 'disabled', 'enabled', 'enabled']；disable rc=0、disable rc=0、enable rc=0、enable rc=0
FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；list：- qa-mkt-plugin [enabled] source=qa-mkt
FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-plugin [enabled] source=qa-mkt；`install no-such-two` → rc=1 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ✘ Failed to install plugin "no-such-two": Plugin "no-such-two" not found in any configured marketplace.，list：無
FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-083-2787228/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)；`plugin list`：沒有列出（對照：settings 的 skills.paths 指到同一目錄時看得到=True）
PASS 5a 移除前 list：- my-test-plugin (v0.1.0) [enabled] source=default；`uninstall my-test-plugin` → rc=0 已移除外掛 'my-test-plugin' 及其技能目錄與註冊資訊；移除後 list：無；目錄仍存在=False
PASS 5b 同一設定（skills.paths）下新工作階段：移除前看得到=True，移除後 → /skill available No skills installed (searched: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-083-2787228/a4/home/.claude/skills) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-083-2787228/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)
INFO 5c 再移除一次 → rc=1 Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 'my-test-plugin'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-083-2787228
```
（SA-083 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 98 行），只標 Redo，不擋正式版）
### SA-087（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-087-2789398；0.0.0-main.gd34e3b2a8 (oh my jet)
PASS 1 defaults rc=0 條數={'environment': 1, 'allow': 2, 'soft_deny': 1, 'hard_deny': 1}；config（沒有設定檔）相等=True；config（設定檔沒有 autoMode）相等=True
INFO 1 defaults 的規則型別：['str']；範例 "唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"
PASS 2a 自訂字串規則後 config.allow=["Deploy Staging: running ./deploy.sh staging is allowed"]；其餘三類同 defaults=True；stderr「」
PASS 2b reset -y rc=0「已從設定檔移除 autoMode 區段，auto mode 重置為預設：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-087-2789398/a2/home/.ommd/settings.json」；config 等同 defaults=True；設定檔剩 {'theme': 'dark'}
FAIL 3a organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；**organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；ORGANIZATION→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]
FAIL 3b security discussion: read→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} allow=[]
PASS 3c zzz-none→rc=0 {'environment': [], 'allow': [], 'soft_deny': [], 'hard_deny': []}
INFO 3 defaults 全文含 Organization=False、Security Discussion=False
PASS 4 stdin 為 /dev/null：rc=1；管線送 y：rc=1；設定檔未變=True；訊息「ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。檔案：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-087-2789398/a4/home/.ommd/settings.json」
PASS 5 rc=0 內容逐位元組相同=True；訊息「設定檔中無 autoMode 區段，無需變更（no-op）：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-087-2789398/a5/home/.ommd/settings.json」
PASS NFR-01 config／defaults／reset 期間 stub 收到 0 個請求
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-087-2789398
```
（SA-087 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 91 行），只標 Redo，不擋正式版）
### SA-092（FAIL，exit 1）
```
PASS AC-072-06-empty 空字串：rc=1、0.1 秒；stdout「」；stderr「ommd update: 此版本不提供自動更新（目前版本 0.0.0-main.gd34e3b2a8）。請到 https://github.com/wusung/oh-my-moda/releases 下載新版。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 []；strace -f trace=network：AF_INET／AF_INET6 0 個、其他網路呼叫 無
PASS AC-072-02-v-prefix 來源 v0.0.0-main.gd34e3b2a8：rc=0、0.0 秒；stdout「ommd 已是最新版本 (0.0.0-main.gd34e3b2a8)，不做任何修改。」；stderr「」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；雜湊與 mtime 不變=True
PASS AC-072-08-0.9 來源版本「0.9」：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「0.9」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-01-upgrade ommd upgrade（來源 99.0.0）：rc=0、0.2 秒；stdout「ommd 已更新 0.0.0-main.gd34e3b2a8 → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']；.prev --version「0.0.0-main.gd34e3b2a8 (oh my jet)」
PASS AC-072-09-700 舊檔 700，下載內容不含權限資訊 → 新檔 700；rc=0、0.2 秒；stdout「ommd 已更新 0.0.0-main.gd34e3b2a8 → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS NFR-072-02-gap 替換期間檢查 61952 次、不存在或不可執行 0 次；移走或刪除 ommd 的呼叫 0 個；系統呼叫依序：fsync(9) = 0 ; fsync(9) = 0 ; rename(".ommd-update-PID.prev.tmp", "ommd.prev") = 0 ; fsync(9) = 0 ; unlink(".ommd-update-PID.prev.tmp") = -1 ENOENT (No such file or directory) ; rename(".ommd-update-PID.new.tmp", "ommd") = 0 ; fsync(9) = 0 ; unlink(".ommd-update-PID.new.tmp") = -1 ENOENT (No such file or directory)
PASS AC-072-03-brew-auto rc=0、0.1 秒；stdout「ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。」；stderr「」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS FR-072-05-json 查詢回應不是 JSON：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：expected value at line 1 column 1；現行安裝未變更。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-08-空字串 來源版本「」：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS FR-072-05-404 下載回 404：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：下載失敗：404 Not Found；現行安裝未變更。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']；舊檔雜湊不變=True
PASS NFR-072-02-SIGKILL 下載中（目錄 ['.ommd-update-2794364.new.tmp', 'ommd']）送 SIGKILL：結束 -9；舊檔不變且可執行「0.0.0-main.gd34e3b2a8 (oh my jet)」
INFO 殘留-SIGKILL 中斷後目錄 ['.ommd-update-2794364.new.tmp', 'ommd']
PASS NFR-072-02-SIGINT 下載中（目錄 ['.ommd-update-2794640.new.tmp', 'ommd']）送 SIGINT：結束 -2；舊檔不變且可執行「0.0.0-main.gd34e3b2a8 (oh my jet)」
INFO 殘留-SIGINT 中斷後目錄 ['.ommd-update-2794640.new.tmp', 'ommd']
PASS AC-072-10-slow 每秒送一塊、共 14 秒：rc=0、13.1 秒；stdout「ommd 已更新 0.0.0-main.gd34e3b2a8 → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-10-stall 送一半後停止：rc=1、30.1 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：request or response body error：operation timed out；現行安裝未變更。」；之後 --version「0.0.0-main.gd34e3b2a8 (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']
FAIL 例外-ac07a ValueError('受測版號 0.0.0-main.gd34e3b2a8 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
FAIL 例外-ac07b ValueError('受測版號 0.0.0-main.gd34e3b2a8 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
PASS H 執行後雜湊：來源 efa0aecee1d71c4a、~/.cargo/bin/ommd efa0aecee1d71c4a（前後相同）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-d123-R53UeK
```
### SA-117（FAIL，exit 1）
```
PASS 3 --help 顯示說明：受理程式執行（REQ-108）：`[path]` 將該程式加入允許清單；省略則列出最近變更的程式。  Usage: ommd accept-program [OPTIONS] [PATH]  Arguments:   [PATH]    Options:       --project <PROJECT>  Project name for memory operations (default: 
PASS 2a 空清單：ommd accept-program ===================  尚無受理程式（允許清單為空）。 
PASS 1a 受理前 git init 被擋、未建 repo；TR=Execute bash command: git init -q /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa117-iY2otT/c1a/proj/repo: Manual mode: per-call approval required — 
PASS 1b accept-program /usr/bin/git 受理，/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/SA-117-home/.moda/accepted-programs.json 有 canonical_path 紀錄
PASS 1c 受理後 git init 放行、repo 已建立；TR={"status":0,"stderr":"","stdout":""} 
PASS 1d 含未受理程式 touch 的複合命令仍被擋；TR=Execute bash command: git init -q /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa117-iY2otT/c1d/proj/repo; to
PASS 1e settings deny Bash(git *) 仍優先於允許清單；TR=permission denied by settings: Bash(git init -q /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa117-iY2otT/c1e
PASS 1f PATH= 前綴命令不被允許清單放行；TR=Execute bash command: PATH=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa117-iY2otT/evil:/usr/bin git init -
PASS 1g-1 受理前 qatool 被擋；TR=Execute bash command: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa117-iY2otT/bin/qatool /home/ubuntu/Works
PASS 1g-2 受理後 qatool 放行並執行（標記檔建立）
PASS 1h 受理後變更的 qatool 在 bypassPermissions 下仍被拒：accept-program：$ROOT/bin/qatool 自受理後已變更（大小或 SHA-256 不符），請執行 `ommd accept-program $ROOT/bin/qatool` 重新受理" 
PASS 1i 重新受理後 qatool 放行
FAIL 2b 清單輸出異常：ommd accept-program
===================

最近變更的程式（依受理時間遞減）：
  /usr/bin/git  | hash=d568b97d259381d6dc350a67339e62f1043b8136a08783e1a956e0b80907aac7  | 4551864 bytes  | accepted at 2026-12-25T12:11:12Z
  /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa117-iY2otT/bin/qatool  | hash=6c690870724c6dfb4942afe805c2c30f7242aecf8decf29d904aba4ca0b416bd  | 37 bytes  | accepted at 2026-12-25T12:11:12Z
PASS N2 不存在路徑 rc=1：Error: 找不到程式 '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa117-iY2otT/no-such-prog': No such file or directory (os error 2)
INFO sha 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
```
### SA-118（FAIL，exit 1）
```
FAIL 2b --bg 工作 656d10f8（執行中登記=['30d845af-d3b4-459f-bc3f-2417f35f23c9']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"24d54f51-e7c6-4631-a957-19d2b6feeb77\nStopped session 656d10f8\n"}；預期來源=[{'type': 'session', 'source_session': '24d54f51-e7c6-4631-a957-19d2b6feeb77'}]；hook 次數=1 時間=['20:11:18.330'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/t2b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-SA-118-2874348-t2b-proj/30d845af-d3b4-459f-bc3f-2417f35f23c9/scratchpad", "session_id": "30d8
PASS 2a 互動 session 的 turn 由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"a2ded0a1-397a-4e1e-bf1a-32a49bbc12e7\nInterrupt requested for session c347a6f8-e076-4f50-ae69-cbd53e3095c2\n"}；hook 次數=1 時間=['20:11:19.182'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/t2a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-SA-118-2874348-t2a-proj/c347a6f8-e076-4f50-ae69-cbd53e3095c2/scratchpad", "session_id": "c347a6f8-e076-4f50-ae69-cbd53e3095c2", "source": {"source_session": "a2ded0a1-397a-4e1e-bf1
FAIL 2c --bg 工作 de560a0f（執行中登記=['a42560fd-5477-4b9d-a538-f83045855853']）由沒有 OMMD_SESSION_ID 的 shell 停止：stop 輸出=Stopped session de560a0f；預期來源=[{'type': 'session', 'source_session': 'unknown'}]；hook 次數=1 時間=['20:11:20.158'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/t2c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-SA-118-2874348-t2c-proj/a42560fd-5477-4b9d-a538-f83045855853/scratchpad", "session_id": "a42560fd-5477-4b9d-a538-f83045855853", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求
PASS 2d --bg 工作 8862e21d-7bd4-4696-aae8-d81578a411ca（執行中登記=['8862e21d-7bd4-4696-aae8-d81578a411ca']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"6b062dcb-ade8-4836-8aa7-79479a27821e\nInterrupt requested for session 8862e21d-7bd4-4696-aae8-d81578a411ca\n"}；預期來源=[{'type': 'session', 'source_session': '6b062dcb-ade8-4836-8aa7-79479a27821e'}]；hook 次數=1 時間=['20:11:21.447'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/t2d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-SA-118-2874348-t2d-pr
PASS 3a OMMD_TURN_TIMEOUT_SECS=4、QA-HANG：hook 次數=1 時間=['20:11:25.858'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/t3a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-SA-118-2874348-t3a-proj/b7a0cb40-966f-40b4-8210-34bd74b84fff/scratchpad", "session_id": "b7a0cb40-966f-40b4-8210-34bd74b84fff", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-HANG 20:11:21.750', 'QA-SAY1 20:11:27.311']
PASS 3c -p 執行中收到 SIGTERM：rc=1；hook 次數=1 時間=['20:11:28.911'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/t3c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-SA-118-2874348-t3c-proj/144abacf-77f7-4eca-8546-a0f4fc8ef303/scratchpad", "session_id": "144abacf-77f7-4eca-8546-a0f4fc8ef303", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求=['QA-HANG 20:11:27.496']
PASS 4a 正常完成：Stop hook 有執行 1 次（證明 hook 有載入），Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 20:11:28.609']
PASS 4b 執行中先打好、尚未開始的下一句，turn 正常完成後關閉 session 取消：沒有送出、Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 20:11:28.609', 'QA-SAY3 20:11:30.573']
FAIL 1dn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
FAIL 1bn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
PASS 4c 對停在提示列、沒有進行中 turn 的 session 執行 ommd stop：rc=1 Error: background session "824e7a3a-d556-431f-a60b-ba1482645d8e" not found；Interrupt hook 0 次
PASS 4d 執行中已按 Enter 排入下一句，再按 Esc：只有進行中的 turn 觸發 1 次；排入的那句之後照常執行；hook 次數=1 時間=['20:11:40.258'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/t4d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-SA-118-2874348-t4d-proj/477bbaf8-4473-4f52-bda5-2889b0b7a2d2/scratchpad", "session_id": "477bbaf8-4473-4f52-bda5-2889b0b7a2d2", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-HANG 20:11:38.031', 'QA-SAY2 20:11:40.344']
INFO 4u 執行中先打好的下一句，turn 結束後按 C-u：沒有送出；Interrupt hook 0 次
INFO 4v 執行中先打好的下一句，turn 結束後按 C-c：沒有送出；Interrupt hook 0 次
PASS 6a ommd hooks 列出 Interrupt、payload 範例與三種來源：Interrupt payload (stdin JSON): {"hook_event_name":"Interrupt","session_id":"<id>","cwd":"<dir>","source":{"type":"person","channel":"keyboard"}} Interrupt sources: person Esc during a turn (channel "keyboard") or SIGINT/Ctrl+C (channel "signal") session another session runs `ommd stop <session-id>` (source_session = its OMMD_SESSION_ID or "unknown") system turn timeout via OMMD_TURN_TIMEOUT_SECS (reason "timeout") o
INFO 6b ommd hooks --help 沒有列出 Interrupt（REQ 允許「或等效說明」）：rc=0 列出可註冊的 hook 事件（REQ-109 AC-109-06；`ommd hooks --help`）。 Usage: ommd hooks [OPTIONS] Options: --project <PROJECT> Project name for memory operations (default: current directory, Claude Code encoded) --t
FAIL 3b OMMD_TURN_TIMEOUT_SECS=4、QA-BASH：hook 次數=1 時間=['20:11:27.139'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/t3b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-SA-118-2874348-t3b-proj/a93d8090-ceaf-4dd5-9efd-ba2106181f3d/scratchpad", "session_id": "a93d8090-ceaf-4dd5-9efd-ba2106181f3d", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-BASH 20:11:23.043', 'tool_result 20:11:28.623']
FAIL 5a hook 以 1 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook failed: hook failed with exit code 1: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['20:11:43.183'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/t5a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-SA-118-2874348-t5a-proj/0c2d175c-d50e-4dd0-a241-8fc6d78872bd/scratchpad", "session_id": "0c2d175c-d50e-4dd0-a241-8fc6d78872bd", "source": {"channel": "keyboard", "type": "person"}}]
FAIL 5b hook 以 2 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook exited 2: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['20:11:47.347'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/t5b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261225-192217-acc-SA-118-2874348-t5b-proj/8b3ef60d-39b9-4963-9540-b20eec215b89/scratchpad", "session_id": "8b3ef60d-39b9-4963-9540-b20eec215b89", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-BASH 20:11:46.
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-118-2874348
```
（SA-118 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 67 行），只標 Redo，不擋正式版）
### SA-119（FAIL，exit 1）
```
PASS 6 pkg/b/y.go 不觸發 pkg/a/REVIEW.md 規則（AC-110-02）
PASS 7 資料夾規則來源標示含路徑與 folder（FR-110-07）
PASS 8 debug log 記錄路徑、大小(34 bytes)、適用檔案數 1 與套用狀態（AC-110-06、NFR-110-03）
PASS 9 括號／方括號資料夾內的 REVIEW.md 被發現並套用於 z.go（AC-110-03）
PASS 10 括號資料夾規則列為 applied（FR-110-03）
PASS 11 超限時輸出明確標示 partially applied 與 truncated after 150000 bytes（AC-110-04）
PASS 12 超限規則不宣稱完整套用（無 'applied' 無修飾的根目錄列）（AC-110-04）
PASS 13 未觸及含 REVIEW.md 的資料夾時，輸出不出現「REVIEW.md wasn't followed」（AC-110-05、FR-110-06）
PASS 14 列出不適用的規則檔（pkg/a/REVIEW.md）並明確說明不適用（AC-110-05、FR-110-08）
PASS 15 不適用規則不被套用（無 RULE_DOC 違規）
PASS 16 debug log 記錄不適用規則檔 files=0 status=NotApplicable（AC-110-06）
PASS 17 超過合計上限的資料夾規則逐項列為未套用並附原因（FR-110-05）
PASS 18 未超限的資料夾規則仍套用（pkg/a1 違規可見，不整體略過）（FR-110-05）
PASS 19 讀取失敗的 REVIEW.md 明確列為未套用並附原因，審查仍完成（NFR-110-02）
PASS 20 讀取失敗原因寫入 debug log（NFR-110-02、NFR-110-03）
PASS 21 讀取失敗不中止審查：exit 0 且輸出含審查標題
PASS 22 無 REVIEW.md 的 repo 輸出不含 REVIEW.md 字樣（大小寫敏感；'Code review' 標題不算），exit 0（NFR-110-04）
FAIL 23 無 target 且 repo 無任何 REVIEW.md 時明確回報無適用規則檔（FR-110-08 字面；與 NFR-110-04 衝突，見疑點）
PASS 24 REVIEW.md 探索期間（全部情境）未呼叫 gh／curl／wget（NFR-110-01）
--- 失敗：摘要（stub 請求數 8）
```
（SA-119 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 56 行），只標 Redo，不擋正式版）
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-efc5e36d6cd8 Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-efc5e36d6cd8.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/SA-134-home/run-201336-2904589/fix/qaowner/definitely-not-exist-efc5e36d6cd8.git' does not appear to be a git
  [c3-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-efc5e36d6cd8、qafix 仍在且檔案未變、無暫存殘留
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
（SA-134 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 42 行），只標 Redo，不擋正式版）
### SA-172（FAIL，exit 1）
```
PASS 8c FR-172-14：內部 symlink 指向尚不存在的外部檔（canonicalize 失敗）應拒絕：is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a8/proj/dang' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；外部檔被建立=False 內容=（FileNotFoundError）
INFO 8 父目錄不存在的內部路徑：{"success":true}
PASS 6 只有 repo 層 additionalDirectories → read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a6a/out/f.txt' outside the working directories; add the director ‖ 改由 user 層 → read→is_error=False {"content":"1\tSECRET-a6b"}
PASS 7b AC-01＋FR-172-14：glob／grep 經內部 symlink 存取外部應拒絕：glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a7g/proj/link/*' outside the working directories; add the direct；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the working directories; add the directo
PASS 10 未設鍵：bypass read→is_error=False {"content":"1\tSECRET-a10b"}；write→is_error=False {"success":true} ‖ manual（-p）依原有權限決策（外部讀取預期拒絕，D-067）read→is_error=True Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a10m/out/f.txt, but you haven't granted it yet. — this call needs approval, but no permission promp；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a10m/out/new.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permissi；輸出不含 block 鍵名=True（cargo test 部分引用 CI，見驗收段）
INFO 6 user 層寫成 CC 格式 permissions.additionalDirectories → read→is_error=False {"content":"1\tSECRET-a6p"} ‖ --add-dir → rc=0 read→is_error=False {"content":"1\tSECRET-a6q"}
PASS 9 同一任務（3 個工具呼叫）stub 收到的模型請求數：block 開=4、block 關=4（預期各 4）；前者確有拒絕=True
PASS 12 $OMMD_MANAGED_SETTINGS_FILE 語法錯誤 → read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a12/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a12/out/new.txt' outside the working directories; add the dire ‖ 對照：合法 managed → read→is_error=False {"content":"1\tSECRET-a12n"}；write→is_error=False {"success":true}
FAIL 14 cwd=…/proj，存取 …/proj2：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a14/proj2/secret.txt' outside the working directories; add the d；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a14/proj2/n.txt' outside the working directories; add the dire；read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-
PASS 15 懸空連結 write／edit、兩層連結、目錄連結＋新檔名皆拒絕且含鍵名；外部檔存在=[False, False, False]；對照：指向 cwd 內的懸空連結放行。write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a15/proj/dang' outside the working directories; add the direct；edit→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a15/proj/dang' outside the working directories; add the direct；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of
INFO 12 FR-172-11：managed 是合法 JSON、但 permissions 不是物件 → read→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；write→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；外部檔被建立=False；stderr=warning: managed settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a12t/managed.json：permissions：必須是 JSON 物件
FAIL 16 fs read／write 外部路徑（兩鍵皆開、bypass）：fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.；fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.
PASS 17 glob link/*、<外部>/*、grep path=link 皆拒絕且含鍵名；glob **/*、*/* 與 grep path=cwd 不含 g.txt。glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a17/out/*' outside the working directories; add the directory to；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the w
PASS 18 只寫在 .claude/settings.local.json：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a18/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/a18/out/new.txt' outside the working directories; add the dire
INFO FR09 blockReads 下讀 ~/.claude/skills/s/SKILL.md（FR-172-09 應可讀）：read→is_error=False {"content":"1\tSKILL-BODY"}；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/fr/home/.ommd/settings.json' outside the working directories;
INFO FR01 鍵只設在 .claude/settings.local.json（FR-172-01 local 層）：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/frl/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/frl/out/new.txt' outside the working directories; add the dire
PASS 13 互動拒絕一次後 /exit、--resume f727ea6a：恢復前送出的 is_error=[True]；逐字稿檔含鍵名=1 行、其中帶 is_error:true=1 行；恢復後送出的歷史（工具, is_error, 內容）=[('read', True, "permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-29")]；恢復後畫面含鍵名=False
INFO 13 第一段畫面： (cwd or additionalDirectories) to allow ● STUB-DONE ✻ Assembled for 0s · done 8:14 PM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/i13/proj probe moda ctx 0% ⏵⏵ bypass permissions on (shift+tab to cycle) ‖ 恢復後畫面：───────────────────────────╯ ❯ ASK-TWO ● STUB-DONE ✻ Scouted for 0s · done 8:14 PM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/i13/proj prob
PASS 11 檢查全部 52 則拒絕訊息：單行、含鍵名與被拒路徑、無憑證樣式（sk-|api[_-]?key）、無假金鑰、無 settings 內容；不符=[]；例：permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137/m0/out/f.txt' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-172-2912137
```
（SA-172 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 158 行），只標 Redo，不擋正式版）
### SA-173（FAIL，exit 1）
```
PASS 14h D-174 同上，恰有一行完整的閘門警告（FR-173-09）：1 行
PASS 14i D-174 使用者層 disableBypassPermissionsMode ＋ --safe-mode --permission-mode bypassPermissions，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 1 行
PASS 14j D-174 同上，恰有一行完整的閘門警告（FR-173-09）：1 行
PASS 14k 對照，未設閘門 ＋ --safe-mode：bypassPermissions -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15a D-175 bypass：~/.ommd=false、~/.claude=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15b D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-173-2914455/t1/home/.claude/settings.json：「」
FAIL 15c D-175 bypass：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15d D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-173-2914455/t2/home/.ommd/settings.json：「」
FAIL 15e D-175 bypass：專案 .claude=false、~/.ommd=disable，互動：詢問=False、答 n 後已執行=True、分類器 0 次、閘門警告 0 行
FAIL 15f D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-173-2914455/t3/home/.ommd/settings.json：「」
FAIL 15g D-175 auto 頂層：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15h D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-173-2914455/t4/home/.ommd/settings.json：「」
FAIL 15i D-175 auto 別名：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15j D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-173-2914455/t5/home/.ommd/settings.json：「」
PASS 15k D-175 auto：專案 .claude 頂層=false、~/.ommd 別名=disable，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 1 行
FAIL 15l D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-173-2914455/t6/home/.ommd/settings.json：「warning: permission-mode-gate key=permissions.disableAutoMode source=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-173-2914455/t6/proj/.claude/settings.json requested=Auto fallback=Manual」
PASS 15m 對照，各層都是 false：bypass -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
INFO 11 未設閘門時 /permission-mode auto：畫面「Permission mode set to: Auto ❯ /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-173-2914455/o3/proj 」；之後 互動：詢問=False、答 n 後已執行=True、分類器 1 次、閘門警告 0 行（切換生效時應為不詢問、分類器至少 1 次；沒有生效表示本版這個入口本來就進不了 Auto）
SKIP 8-ci cargo test --workspace 屬單元測試，引用該版 CI 的 build-test
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-173-2914455
```
（SA-173 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 235 行），只標 Redo，不擋正式版）
### SA-184（FAIL，exit 1）
```
FAIL 7 [NG:README／docs 中非棄用段落的 ANTHROPIC_ 命中數=61]
PASS 8 [ok:OMD_MAX_ITERATIONS 後備 rc=0 且請求送出] [ok:OMD_* 警告恰一次] [ok:警告不含金鑰值] [ok:OMD_SETTINGS_FILE 後備生效]
PASS 9 [ok:9a rc=1] [ok:9a stub 無帶 A 的請求] [ok:9a 提示恰一行] [ok:9a 提示含變數名與主機] [ok:9a 輸出不含金鑰] [ok:9b rc=1] [ok:9b stub 無帶 A 的請求] [ok:9b 提示恰一行] [ok:9b 提示含變數名與主機] [ok:9b 輸出不含金鑰] [ok:9c rc=1] [ok:9c stub 無帶 A 的請求] [ok:9c 提示恰一行] [ok:9c 提示含變數名與主機] [ok:9c 輸出不含金鑰] [ok:9d rc=1] [ok:9d stub 無帶 A 的請求] [ok:9d 提示恰一行] [ok:9d 提示含變數名與主機] [ok:9d 輸出不含金鑰]
PASS 10 [ok:-p 送出 MODA_API_KEY] [ok:-p 不含 A] [ok:-p 提示一次] [ok:互動送出完成] [ok:互動 stub 收到 M 且無 A] [ok:互動提示一次] [ok:子代理 agent-prompt 送 M 不送 A] [ok:子代理提示一次]
PASS 11 [ok:ANTHROPIC_BASE_URL 端點下仍用 OMMD_API_KEY] [ok:無已忽略提示] [ok:OMMD_BASE_URL 端點下仍用 OMMD_API_KEY] [ok:無已忽略提示（b）]
PASS 12 [ok:stub 收到 A（相容保留）] [ok:auth status source=env:ANTHROPIC_API_KEY]
PASS 13 [ok:stub1 與 stub2 均無 A] [ok:輸出不含 A]
PASS 14 [ok:OMMD_BASE_URL 端點時 ~/.claude env 的 A 未送出] [ok:輸出不含 A] [ok:ANTHROPIC_BASE_URL 寫在 ~/.claude env 時送出 A]
PASS 15 [ok:use https://api.anthropic.com got=[true env:ANTHROPIC_API_KEY]] [ok:use https://API.ANTHROPIC.COM/v1 got=[true env:ANTHROPIC_API_KEY]] [ok:ignore http://api.anthropic.com got=[false none]] [ok:ignore https://api.anthropic.com:8443 got=[false none]] [ok:ignore https://api.anthropic.com.example.com got=[false none]] [ok:ignore https://example.com/api.anthropic.com got=[false none]] [ok:ignore https://api.anthropic.com@example.com got=[false none]] [ok:內建預設端點忽略 got=[false none]]
PASS 16 [ok:auth status loggedIn=false 且 stdout 為合法 JSON] [ok:doctor 不顯示金鑰]
PASS 17 [ok:AC-12 環境：Bash 工具已執行（env 輸出存在）] [ok:AC-12 環境：子程序無 ANTHROPIC_API_KEY／AUTH_TOKEN] [ok:AC-09 環境（另加 OMMD_API_KEY 讓請求送出）：Bash 工具已執行] [ok:AC-09 環境：子程序無 ANTHROPIC_API_KEY／AUTH_TOKEN]
SKIP 18 原始碼證據，未黑箱：rg -n 'ANTHROPIC_API_KEY|ANTHROPIC_AUTH_TOKEN' oh-my-moda/crates --glob '!*test*' 之判斷處；changelog／usage.md 以 AC-26 檢查
FAIL 19 [ok:19a rc=1] [ok:19a stdout 空白] [ok:19a stub 0 請求] [ok:19a 來源 MODA_API_KEY] [ok:19a 含主機與 OMMD_BASE_URL] [ok:19a 不含金鑰] [note:4000 未佔用測試] [ok:19b rc=1] [ok:19b stdout 空白] [ok:19b stub 0 請求] [ok:19b 來源 providers.moda.apiKey] [ok:19b 含主機與 OMMD_BASE_URL] [ok:19b 不含金鑰] [note:4000 未佔用測試] [ok:19c 憑證庫登入成功] [ok:19c rc=1] [ok:19c stdout 空白] [ok:19c stub 0 請求] [ok:19c 來源 ommd auth login] [ok:19c 含主機與 OMMD_BASE_URL] [ok:19c 不含金鑰] [note:4000 未佔用測試] [NG:19d setup-token 成功] [ok:19d rc=1] [ok:19d stdout 空白] [ok:19d stub 0 請求] [NG:19d 來源 ommd setup-token] [NG:19d 含主機與 OMMD_BASE_URL] [ok:19d 不含金鑰] [note:4000 未佔用測試]
PASS 20 [ok:rc=1 且 0 請求] [ok:錯誤訊息且不含 M]
PASS 21 [ok:OMMD_BASE_URL 同端點送出 M] [ok:model.endpoint 指向同一端點送出 M]
PASS 22 [ok:OMMD_API_KEY 正常送出] [ok:model.api_key 正常送出] [ok:MODA 與 ANTHROPIC 同設時送 A、不送 M、不報錯]
PASS 23 [ok:憑證庫登入成功] [ok:rc=1 且 0 請求（未改用 A）] [ok:輸出不含 A]
PASS 24 [ok:--list-models rc=1 且 0 請求] [ok:setup-token rc=1] [ok:既有憑證檔 sha256 不變] [ok:auth status rc=0] [ok:doctor 標示端點問題（blocked）] [ok:互動啟動顯示訊息並結束]
PASS 25 [ok:互動流程完成] [ok:第一輪以 A 送出] [ok:stub 未收到 M] [ok:會話仍在] [ok:畫面不含 M]
PASS 26 [ok:changelog 與 usage.md 提及 OMMD_BASE_URL] [ok:changelog 記錄 FR-184-09 行為變更] [ok:usage.md 記錄 FR-184-09 改法]
```
（SA-184 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 60 行），只標 Redo，不擋正式版）
### SA-200（FAIL，exit 1）
```
  |   ⎿  QA-P2
  | ● Bash(echo QA-P3)
  |   ⎿  QA-P3
  | ● STUB-DONE
  | ✻ Taxied for 0s · done 8:18 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Routed for 0s · done 8:19 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Plotted for 0s · done 8:19 PM
  | ❯ y
  | ● STUB-DONE
  | ✻ Steered for 0s · done 8:19 PM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-200-2965204/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-200-2965204
```
### SA-201（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-201-2975801；0.0.0-main.gd34e3b2a8 (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-201-2975801
```
（SA-201 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 94 行），只標 Redo，不擋正式版）
### SA-203（FAIL，exit 1）
```
PASS 4a --help 含 ExitPlanMode
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa203-202023/p4-default/home/.moda/plans/0ca703a7-b1cb-4b03-8e97-013181aa8a10-1.md（檔 600、目錄 700）；啟動狀態行「⏸ plan mode on (shift+tab to cycle)」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/0ca703a7-b1cb-4b03-8e97-013181aa8a10-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/1ce568e5-aad3-4e5b-8fa9-8dba69f71d00-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：20940c27-849c-4143-956a-e78c8bcadc51-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「Permission required for: Create file: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-sa203-202023/p4-ro/proj/AFTER.txt: Plan mode: write oper」
PASS 4e 既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/165458d7-2f54-462c-987c-892210b93a84-1.md；寫 plan 檔 → {"success":true}；寫 other.md → {"success":true}；y/n 提示 2 次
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
（SA-203 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 150 行），只標 Redo，不擋正式版）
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
  | ~/proj  qa-branch  moda  ctx 0%
  |   ⏵⏵ bypass permissions on (shift+tab to cycle)
PASS 13 工具標頭單行 88 字元、未折行：● Bash(sleep 3; echo abcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcde…)
PASS 15 工具執行中與完成後底部區皆固定、執行中可輸入
  [縮放 120→90] 分隔線寬：90
SKIP 10 cargo test --workspace 需原始碼與編譯，沙盒內不可單獨重跑（CI 證據見驗收檔）
```
### SA-212（FAIL，exit 1）
```
STATE session=qa-session echo=test
  | warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
  | Connected to remote control session: qa-session
  | STATE session=qa-session echo=test
PASS 1b 省略 port 時預設 15001 連線成功
PASS 2 連接失敗錯誤訊息（rc=1）
  | warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
  | Remote control client error: Failed to connect to invalid-host:15001: failed to lookup address information: Temporary failure in name resolution
PASS 3 有嘗試連線（伺服器收到 AUTH）且顯示驗證被拒（rc=1）
  | warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
  | Remote control client error: authentication failed: server rejected the key (UNAUTHORIZED) (OMMD_REMOTE_KEY is not set)
  srv| RECV-AUTH 'AUTH '
PASS 3b 錯誤金鑰被拒（rc=1）
FAIL 4 命令往返失敗（rc=124）
  | Connected to remote control session: qa-session
  | STATE session=qa-session echo=status
  srv| RECV-AUTH <match>
  srv| RECV-CMD status
INFO 4b --print prompt 已送往伺服器（rc=124）
INFO 4c localhost:abc → rc=2：Error: --remote-control-client: invalid port "abc" in address "localhost:abc" (expected 1-65535)
```
### SA-213（FAIL，exit 1）
```
PASS 2t 互動模式 TUI：ExitWorktreeTool 標題與 ⎿ 縮排結果=True
PASS 3 進入 w1 後 Write 主工作樹新檔：錯誤=True、檔案存在=False；Write 進入的 worktree 內檔案：錯誤=False；結果=permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-213-3032583/a3/proj/new-main.txt' in the main
PASS 4a path 指向非 worktree 的一般目錄：錯誤=True；訊息={"error":"Path '/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-213-3032583/a4/ext/test' is not a linked worktree of this reposit；pwd 仍為原目錄=True
PASS 4b path 指向 .claude/worktrees/ 外的登記 worktree（-p，bypassPermissions）：錯誤=True；訊息=Execute tool: EnterWorktreeTool: allow rules cannot approve this. Entering worktree outside .claude/worktrees/ not allowed without user approval: '/ho；pwd 不變=True
PASS 4c 對照：path 指向 .claude/worktrees/ 內的登記 worktree：進入成功=True
PASS 5 未提交檔案存在時 remove（無 discard_changes）：拒絕=True，訊息={"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_change；pwd 不變=True；加 discard_changes: true 後移除=True、pwd 回原目錄=True
PASS 6 baseRef=head，HEAD=dev（比 main 多一個 commit）：merge-base(HEAD, worktree-test-head)=b85c59338d；HEAD=b85c59338d；main=6905d0d774
PASS 6-對照 對照 baseRef=fresh：merge-base=6905d0d774 是否等於 main=6905d0d774（與 head 結果不同，表示設定有作用）
FAIL 7a EnterWorktreeTool 建立：{'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}（.env、config/secrets.json 內容同主工作樹；debug.log、new.txt 不存在；a.txt 為 git 簽出版）
FAIL 7b --worktree inc2 建立的 worktree（已建立）：同 7a 的項目 {'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}
PASS 8 blockWritesOutsideWorkingDirectories=true，進入 worktree 後編輯主工作樹外的檔案：絕對路徑錯誤=True、相對路徑錯誤=True；檔案內容=orig
PASS 8-對照 對照（設為 false）：同樣編輯成功=True；檔案內容=ABS
PASS 9 -p 呼叫 EnterWorktreeTool、ExitWorktreeTool：回傳 JSON（含 operation、success、path）=True；rc=0；無 panic=True；結果={"branch":"worktree-j1","message":"Created worktree: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-213-3032583/a9/proj/.claude/worktrees/；{"deleted_branch":"worktree-j1","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-213-3032583/a9/p
PASS 10a deny EnterWorktreeTool：呼叫被拒=True；目錄與分支未建立=True；訊息=No such tool available: EnterWorktreeTool. EnterWorktreeTool is disabled for this session, in subagents as well as here.
PASS 10-對照 對照（無 deny）：EnterWorktreeTool 成功=True
PASS 10b deny ExitWorktreeTool：enter 成功=True；exit 被拒=True；worktree 仍存在=True
PASS 11 -p：子代理內 EnterWorktreeTool 建立 worktree=True；子代理收到建立結果=True；子代理繼續並回報 SUB-DONE=True；主 session 收到子代理輸出=True；主 session 完成=True
PASS 11t 互動模式 TUI：主 session 畫面含子代理的 EnterWorktreeTool 建立結果（Created worktree）=True；主 session 完成=True
PASS 12 bypassPermissions，w1 內，.worktreeinclude 內容 /、w2 絕對路徑、../w2、*：[/] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[絕對路徑] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[../w2] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[*] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；對照（無檔案）結果=[True, True, True, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-213-3032583
```
（SA-213 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 90 行），只標 Redo，不擋正式版）
### SA-220（FAIL，exit 1）
```
  session stop 7ce676f8：rc=1；Session not found: 7ce676f8|
  stop 後的 ommd 行程：3037378 3037379
  session create qa-kill：rc=0；13f9d34e-00a9-420c-a48c-e0e1a1d6e9db|
  session kill 13f9d34e-00a9-420c-a48c-e0e1a1d6e9db：rc=1；Session not found: 13f9d34e-00a9-420c-a48c-e0e1a1d6e9db|
FAIL 4 stop：ID rc=1、執行中會話 rc=1；kill rc=1（Session not found: 13f9d34e-00a9-420c-a48c-e0e1a1d6e9db）；行程 前「3037378 3037379」後「3037378 3037379」
  session create qa-rm：rc=0；22d56d0c-aaac-4653-9d0c-cff297c8933c|
  session rm 22d56d0c-aaac-4653-9d0c-cff297c8933c：rc=1；Session not found: 22d56d0c-aaac-4653-9d0c-cff297c8933c|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: d7b07333-7e7f-4c94-bea0-d4c8084442ea, Name: qa-running, Created: 2026-12-25 12:25:43 UTC, Last used: 2026-12-25 12:25:43 UTC|
FAIL 5 rm rc=1（Session not found: 22d56d0c-aaac-4653-9d0c-cff297c8933c）
  session create qa-respawn：rc=0；76600d0b-aa3e-4679-923a-44382cbc11e3|
  session respawn 76600d0b-aa3e-4679-923a-44382cbc11e3：rc=1；Session not found: 76600d0b-aa3e-4679-923a-44382cbc11e3|
  session respawn：rc=0；No background sessions to respawn|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: d7b07333-7e7f-4c94-bea0-d4c8084442ea, Name: qa-running, Created: 2026-12-25 12:25:43 UTC, Last used: 2026-12-25 12:25:43 UTC|
FAIL 6 respawn <ID> rc=1（Session not found: 76600d0b-aa3e-4679-923a-44382cbc11e3）；respawn rc=0（No background sessions to respawn）
  session create qa-one-more：rc=0；7dca75ec-5dbc-49bd-87bd-3bc11ef83504|
  session stop 7dca75ec-5dbc-49bd-87bd-3bc11ef83504：rc=1；Session not found: 7dca75ec-5dbc-49bd-87bd-3bc11ef83504|
  session respawn-one：rc=0；Failed to respawn one session: No stopped or terminated background session to respawn|
FAIL 7 respawn-one rc=0（Failed to respawn one session: No stopped or terminated background session to respawn）
  session logs no-such-session：rc=1；Session not found: no-such-session|
PASS N 不存在的會話：rc=1、Session not found: no-such-session
```
（SA-220 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 33 行），只標 Redo，不擋正式版）
### SA-242（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-242-3043670；0.0.0-main.gd34e3b2a8 (oh my jet)
FAIL 240-1 AC-240-01 指示=- Read a file: use the `read` tool, not `bash cat`.；tools 提供 read=True；呼叫後執行成功=True、內容正確=False：{'content': '1\troot:x:0:0:root:/root:/bin/bash\n2\tdaemon:x:1:1:daemon:/usr/sbin:/usr/sbin/nologin\n3\tbin:x:2:2:bin:/bin:/usr/sbin/nologin\n4\tsys:x
PASS 240-2 AC-240-02 指示=- Search file contents: use the `grep` tool, not `bash grep`.；tools 提供 grep=True；呼叫後執行成功=True、內容正確=True：["./sub/b.md:1:hello B1", "./a.txt:2:say hello A1"]
PASS 240-3 AC-240-03 指示=- List files by name or pattern: use the `glob` tool, not `bash find`.；tools 提供 glob=True；呼叫後執行成功=True、內容正確=True：['a.txt', 'c.txt']
PASS 240-4 AC-240-04 指示=- Create or overwrite a file: use the `write` tool, not bash redirection.；tools 提供 write=True；呼叫後執行成功=True、內容正確=True：test.txt 內容為 hello world；結果={'success': True}
PASS 240-5 AC-240-05 指示=['- Build, test, git, and package-management operations may use `bash` (no equivalent dedicated tool exists).']；禁止 git 的指示=無；bash git init 執行成功=True，.git 執行前=False、執行後=True：{'status': 0, 'stderr': 'hint: Using \'master\' as the name for the initial branch. This default branch name\nhint: will change to "main" in
INFO 240-5 對照：-p 未給允許執行的權限設定時，同一指令建立 .git=False；結果=Execute bash command: git init: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission
INFO 240-6 其他專用工具的指示（FR-240-04、06）：edit=- Modify a file: use the `edit` tool, not `bash sed -i`.；webfetch=- Fetch a URL: use the `webfetch` tool, not `bash curl`.
INFO 240-7 NFR-240-02 互動模式的工具政策與 -p 相同=True（7 行）
PASS 242-0 stub 收到兩個專案的請求，system prompt 長度=3535、3537
INFO 242-1 （不計分）成立=False；AC-242-01 system prompt 帶入專案縮排：2 空格專案=None；4 空格對照=None
INFO 242-2 （不計分）成立=False；AC-242-02 system prompt 帶入命名慣例：snake_case 專案=None；camelCase 對照=None
INFO 242-1 system prompt 中提到慣例／縮排／命名的行=Code conventions (REQ-242):；整份請求（含 tools、messages）命中=['convention', 'indent', 'naming']
INFO 242-1a 專案有 AGENTS.md 寫明慣例時（REQ-008，使用者自行提供，非偵測），system prompt 含該行=True
PASS 242-3a AC-242-03 前提：模型的 read、edit、write 都成功執行：['{"content":"1\\tdef Foo( a,b ):\\n2\\t\\treturn a+b \\n3\\t\\n4\\t\\n5\\t\\n6\\t\\n7\\tdef bar', '{"success":true}', '{"success":true}']
PASS 242-3b AC-242-03 edit 只改目標行、write 內容照寫、其他 3 個格式不標準的檔案逐位元組不變：不符的檔案=[]、多出的檔案=[]、格式化程式被呼叫=無
PASS 242-3c AC-242-03 對照：使用者設定的 Stop hook 做了格式化，且被同一比對偵測到：不符的檔案=['messy.py']、格式化程式被呼叫=black <ROOT>/hook/proj/messy.py
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-242-3043670
```
### SA-255（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-255-3052358；0.0.0-main.gd34e3b2a8 (oh my jet)
PASS 2 歡迎框標題：│ Welcome to oh my jet! │；整個畫面含 Claude Code=False
PASS 3a 歡迎框 6 列，各列顯示寬度=[62, 62, 62, 62, 62, 62]
PASS 1a 沒有警告：歡迎框之前依序為 ['Session', '版本號', 'Type /help']；應有警告 無；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ 0.0.0-main.gd34e3b2a8 ｜ Type /help for available commands.
PASS 1b 一則警告（設定檔無效區段）：歡迎框之前依序為 ['Session', '無效區段', '版本號', 'Type /help']；應有警告 ['無效區段']；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-255-3052358/o1b/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ｜ 0.0.0-main.gd34e3b2a8 ｜ Type /help for available commands.
FAIL 1d 三則警告（再加 --permission-prompts auto）：歡迎框之前依序為 ['旗標棄用', 'Session', '一行 2 則警告', '版本號', 'Type /help']；應有警告 ['旗標棄用', '無效區段', 'auto 生效']；原文：ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` ｜ Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-255-3052358/o1d/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ; ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool cal
INFO 1c REQ 範例的 `--session-id test` → ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` Error: --session-id must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got 'test' Pane is dead (status 2, Fri Dec 25 20:27:08 2026)
PASS 4 已進入正常畫面（歡迎框與 Type /help）=True；輸入列出現、尚未輸入時沒有建議清單=True；按 Enter 後=True；畫面上的建議項目：無
PASS 5 閒置 3 秒的畫面：輸入列在第 [32] 列、狀態列在第 [35] 列；按 Enter 後：輸入列 [32]、狀態列 [35]；閒置畫面最後三行：──────────────────────────────────────────────────────────── ｜ /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-2 ｜ ⏸ manual mode on (shift+tab to cycle)
INFO 6 NFR-249-01：從啟動到出現輸入列 0.2 秒（上限 2 秒；含 tmux 啟動）
PASS 3b 框內含中文（寬字元）時各列顯示寬度=[62, 62, 62, 62, 62, 62]：│ Model: 中文模型甲乙丙 │；超長中文時=[62, 62, 62, 62, 62, 62]：│ Model: 長名長名長名長名長名長名長名長名長名長名長名長名長… │
PASS 7 對照：判定式 1 對合格輸出={'無警告': True, '一則': True, '三則': True, '三則換位置': True}、改壞輸出={'交換順序': False, '漏印警告': False, '多一行未知文字': False, '多一則未知警告': False, '多空行': False, '合併成一行': False, '警告重複': False, '警告截斷': False, '缺版本號': False, '不該有的警告': False, '警告在歡迎框之後': False, '沒有歡迎框': False}；判定式 3、4、5 對合格=[True, True, True]、不合格=[False, False, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-255-3052358
```
（SA-255 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 87 行），只標 Redo，不擋正式版）
### SA-271（FAIL，exit 1）
```
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
0.0.0-main.gd34e3b2a8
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
（SA-271 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 30 行），只標 Redo，不擋正式版）
### SA-314（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-314-3076159；0.0.0-main.gd34e3b2a8 (oh my jet)
PASS AC-294-01 200,000 字元有效結果：tool_result=2295 字元（應≤3000）；含檔案絕對路徑=True；檔案大小=200000（應為 200000）；權限=0o600（應為 0600）
PASS AC-294-02 29,000 字元有效結果：送給模型的 a 數量=29001（應≥29000）；含 tool-results=False；建立檔案=[]
PASS AC-294-03a 失敗結果、沒設定：含 0000000--=True 0025010--=True 0029990--=True；不含 0010000--=False 0030000--=False；移除字數 20000=True；無路徑=True；長度=11080（應約 10000）
PASS AC-294-03b BASH_MAX_OUTPUT_LENGTH=150000：含 0000000--=True 0145010--=True 0149990--=True；不含 0029990--=False 0150000--=False；移除字數 140000=True；長度=11081
PASS AC-294-03c 門檻：11,000 字元失敗結果 → a 數量=11001（應≥11000，完整送出）；11,001 字元 → 移除字數 1001=True、長度=10079（應為頭尾摘錄）
PASS AC-294-04a diff 結束碼 1（兩檔不同，輸出約 20,000 字元）：A 數量=9990、B 數量=9990（應各≥9990，完整送出）；無路徑=True
PASS AC-294-04b sh -c 腳本結束碼 1（20,000 字元）：視為失敗，a 數量=10004（應<20000，摘錄）；長度=10080；移除字數 10000=True
PASS AC-294-05a bashOutputMaxChars=100000＋BASH_MAX_OUTPUT_LENGTH=5000、90,000 字元：完整送出，a 數量=90001（應≥90000）；含 tool-results=False
PASS AC-294-05b bashOutputMaxChars=1000（夾為 4000）、20,000 字元：存檔並給預覽=True；tool_result=2295 字元；存檔數=1
PASS AC-294-06a BASH_MAX_OUTPUT_LENGTH=5000、20,000 字元有效結果：存檔=True；tool_result=2295 字元
PASS AC-294-06b BASH_MAX_OUTPUT_LENGTH=150000、60,000 字元有效結果：仍存檔=True
PASS AC-294-09 Manual 模式：讀自己的 tool-results（指定範圍）→ 成功=True；讀其他 session 的 tool-results → 未取得內容=True（應依一般規則被擋）；其他=Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-3
INFO AC-294-10-詳情 頭 120={"status":3,"stderr":"","stdout":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa；尾 200=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}
FAIL AC-294-10 tool-results 不可寫：註明未能保存=False；tool_result=10080 字元；ommd rc=0；模型請求數=2（應≥2，繼續執行）；存檔數=0
PASS AC-294-11 200,000 中文字：預覽無替代字元=True；失敗摘錄無替代字元=True；存檔為合法 UTF-8=True；摘錄含中文=True
PASS AC-294-12 cleanupPeriodDays=30：90 天前 session 的 tool-results 已刪=True；1 天前 session 的 tool-results 保留=True
PASS AC-294-13 Manual：自己的 tool-results 讀取=True；traversal 讀他人 session=True（應未取得）；符號連結指向外部=True（應未取得）；grep traversal=True（應無結果）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261225-192217/acc-SA-314-3076159
```

REGRESS FAIL 51（新出現：D-079 D-086 D-096 D-106 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-092 SA-117 SA-212 SA-242 SA-314 ）
