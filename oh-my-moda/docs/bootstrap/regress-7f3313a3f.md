# 驗收回歸 7f3313a3f（/home/ubuntu/.cargo/bin/ommd 0.0.0-main.g7f3313a3f (oh my jet)（固定副本 sha256 c841feccd607）；2026-12-26 15:35:06；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639）
**執行檔中途更換：** 開始時 /home/ubuntu/.cargo/bin/ommd 為 0.0.0-main.g7f3313a3f (oh my jet)（sha256 c841feccd607），結束時為 0.0.0-main.g357ebd829 (oh my jet)（sha256 84e5b15a2d5a）；本輪全程使用開始時固定的副本。
上一份：oh-my-moda/docs/bootstrap/regress-46185a534.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（298 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | FAIL | 0 | 1 | 0 | 21s | 077cf8127 |
| CC-ALLTOOLS | PASS | 3 | 0 | 5 | 1s | 023e3f5e3 |
| D-004 | PASS | 3 | 0 | 2 | 1s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 43s | 077cf8127 |
| D-008 | PASS | 4 | 0 | 0 | 2s | 077cf8127 |
| D-009 | PASS | 4 | 0 | 2 | 2s | 3d9bf9e76 |
| D-017 | PASS | 5 | 0 | 2 | 8s | 077cf8127 |
| D-018 | PASS | 5 | 0 | 1 | 6s | d09364d19 |
| D-019 | PASS | 3 | 0 | 9 | 1s | 077cf8127 |
| D-020 | FAIL | 6 | 1 | 0 | 9s | 1862089ca |
| D-021 | PASS | 4 | 0 | 1 | 4s | 077cf8127 |
| D-022 | PASS | 7 | 0 | 0 | 4s | 92be55764 |
| D-023 | FAIL | 11 | 6 | 0 | 74s | b4cede656 |
| D-025 | PASS | 1 | 0 | 2 | 2s | 077cf8127 |
| D-026 | PASS | 3 | 0 | 3 | 2s | 077cf8127 |
| D-027 | PASS | 10 | 0 | 2 | 7s | 077cf8127 |
| D-028 | PASS | 4 | 0 | 5 | 1s | 27c6540ef |
| D-030 | PASS | 5 | 0 | 2 | 2s | 077cf8127 |
| D-031 | PASS | 4 | 0 | 1 | 1s | 077cf8127 |
| D-032 | PASS | 9 | 0 | 1 | 2s | f7329ca4c |
| D-033 | PASS | 3 | 0 | 1 | 38s | 077cf8127 |
| D-034 | PASS | 11 | 0 | 0 | 6s | 077cf8127 |
| D-035 | PASS | 7 | 0 | 0 | 6s | 077cf8127 |
| D-036 | PASS | 14 | 0 | 1 | 69s | a80036fb6 |
| D-038 | PASS | 10 | 0 | 0 | 2s | 077cf8127 |
| D-039 | PASS | 7 | 0 | 0 | 7s | cd916ffdc |
| D-040 | PASS | 4 | 0 | 1 | 11s | e12b6a4da |
| D-043 | PASS | 8 | 0 | 0 | 13s | 077cf8127 |
| D-044 | FAIL | 7 | 1 | 0 | 2s | 077cf8127 |
| D-045 | PASS | 7 | 0 | 1 | 5s | 077cf8127 |
| D-048 | PASS | 18 | 0 | 0 | 11s | f0ae01771 |
| D-049 | PASS | 4 | 0 | 0 | 137s | f0ae01771 |
| D-050 | PASS | 7 | 0 | 0 | 6s | f0ae01771 |
| D-051 | PASS | 9 | 0 | 0 | 30s | f0ae01771 |
| D-052 | PASS | 9 | 0 | 0 | 12s | 3d9bf9e76 |
| D-053 | PASS | 13 | 0 | 0 | 4s | d09364d19 |
| D-055 | PASS | 4 | 0 | 0 | 0s | f0ae01771 |
| D-056 | PASS | 5 | 0 | 0 | 67s | d09364d19 |
| D-057 | FAIL | 8 | 2 | 0 | 26s | 8da87724c |
| D-058 | PASS | 18 | 0 | 0 | 11s | 3d9bf9e76 |
| D-059 | PASS | 3 | 0 | 0 | 5s | f720b247b |
| D-060 | PASS | 19 | 0 | 0 | 7s | f0ae01771 |
| D-062 | PASS | 7 | 0 | 0 | 3s | 5093a0b7b |
| D-063 | PASS | 5 | 0 | 0 | 9s | f0ae01771 |
| D-064 | PASS | 15 | 0 | 0 | 27s | f0ae01771 |
| D-065 | PASS | 6 | 0 | 1 | 8s | 771c08870 |
| D-066 | PASS | 12 | 0 | 0 | 15s | 162060b06 |
| D-067 | PASS | 22 | 0 | 0 | 6s | 00ac43849 |
| D-070 | PASS | 11 | 0 | 0 | 39s | 3d9bf9e76 |
| D-071 | FAIL | 10 | 1 | 0 | 18s | f0ae01771 |
| D-075 | PASS | 7 | 0 | 0 | 4s | 0801cd7df |
| D-076 | PASS | 4 | 0 | 0 | 6s | f0ae01771 |
| D-077 | PASS | 4 | 0 | 1 | 6s | 192c358e0 |
| D-079 | FAIL | 17 | 3 | 0 | 14s | f0ae01771 |
| D-081-ext | FAIL | 1 | 2 | 0 | 14s | ce3b3a1a6 |
| D-081 | PASS | 13 | 0 | 0 | 43s | ec5155d7b |
| D-082 | PASS | 6 | 0 | 0 | 2s | 3d9bf9e76 |
| D-083 | PASS | 17 | 0 | 0 | 9s | 1cecfc99c |
| D-084 | FAIL | 9 | 1 | 0 | 12s | 3905be420 |
| D-085 | PASS | 14 | 0 | 0 | 9s | 1cecfc99c |
| D-086 | FAIL | 14 | 2 | 0 | 12s | 1cecfc99c |
| D-088 | PASS | 21 | 0 | 0 | 37s | 1cecfc99c |
| D-089-moda-ui | FAIL | 0 | 4 | 0 | 19s | bdae1069d |
| D-089 | PASS | 5 | 0 | 1 | 8s | efa363da7 |
| D-091 | PASS | 5 | 0 | 0 | 5s | a5d73f5d9 |
| D-092 | PASS | 13 | 0 | 0 | 8s | 1cecfc99c |
| D-093 | PASS | 2 | 0 | 0 | 6s | f719ad87a |
| D-094 | FAIL | 47 | 1 | 0 | 5s | 48cad05d0 |
| D-095 | FAIL | 104 | 13 | 1 | 45s | faa473c2d |
| D-095-supp | FAIL | 13 | 2 | 0 | 29s | aaadbd824 |
| D-096 | FAIL | 10 | 2 | 1 | 5s | 3a83da4b5 |
| D-100 | FAIL | 18 | 4 | 0 | 35s | 2824f33ad |
| D-101-collision | PASS | 4 | 0 | 0 | 4s | 92d6006db |
| D-101 | PASS | 5 | 0 | 0 | 36s | f67ad3d3a |
| D-102 | PASS | 4 | 0 | 0 | 46s | 854bc1c2d |
| D-103 | PASS | 20 | 0 | 0 | 29s | 2206dfd62 |
| D-105-real | PASS | 0 | 0 | 0 | 9s | 9b337c96a |
| D-105 | FAIL | 13 | 1 | 0 | 83s | 2b7c9c54d |
| D-106-screen | PASS | 0 | 0 | 0 | 16s | 1452f39e0 |
| D-106 | TIMEOUT | 38 | 0 | 0 | 301s | 155aa958b |
| D-112 | PASS | 3 | 0 | 1 | 14s | 1dc393eaa |
| D-112-timeout | PASS | 0 | 0 | 0 | 33s | 3f2055df1 |
| D-113-paths | PASS | 0 | 0 | 0 | 2s | 31914a2cd |
| D-113 | PASS | 47 | 0 | 1 | 24s | e6621c5fb |
| D-114 | TIMEOUT | 24 | 2 | 0 | 301s | 3e2fdbfc5 |
| D-115-host | PASS | 0 | 0 | 0 | 4s | df54f1144 |
| D-115 | PASS | 16 | 0 | 0 | 2s | 126355277 |
| D-116 | FAIL | 8 | 1 | 0 | 4s | 865d57ac2 |
| D-117 | PASS | 32 | 0 | 0 | 3s | aeb263caa |
| D-122 | FAIL | 0 | 12 | 0 | 30s | 1cecfc99c |
| D-123 | FAIL | 27 | 3 | 0 | 45s | 162060b06 |
| D-124 | PASS | 5 | 0 | 0 | 23s | e27cccf39 |
| D-125 | PASS | 24 | 0 | 0 | 28s | cb9dd64df |
| D-127 | PASS | 3 | 0 | 0 | 1s | bb3b687bf |
| D-128 | PASS | 48 | 0 | 0 | 16s | 1f89677fa |
| D-129 | PASS | 0 | 0 | 2 | 1s | be44d3c28 |
| D-130 | PASS | 4 | 0 | 0 | 2s | 39782cf62 |
| D-131 | PASS | 11 | 0 | 0 | 3s | 79d28d256 |
| D-134 | PASS | 6 | 0 | 0 | 2s | 74f93e380 |
| D-135 | PASS | 91 | 0 | 2 | 45s | 0d0ed1b7d |
| D-137 | FAIL | 41 | 5 | 0 | 13s | 207bbcf86 |
| D-138 | PASS | 16 | 0 | 0 | 12s | fd7259df7 |
| D-140 | PASS | 15 | 0 | 0 | 4s | c945469e4 |
| D-141 | PASS | 20 | 0 | 0 | 6s | 1f439d97d |
| D-142 | PASS | 21 | 0 | 0 | 2s | 865d1f484 |
| D-144 | PASS | 11 | 1 | 0 | 17s | 60a93ee44 |
| D-148 | FAIL | 69 | 5 | 0 | 19s | 87715da0c |
| D-149 | PASS | 8 | 0 | 6 | 72s | a4f21e035 |
| D-150 | PASS | 0 | 0 | 3 | 1s | b5ed890a5 |
| D-151 | PASS | 15 | 0 | 6 | 60s | 58d730e98 |
| D-152 | PASS | 6 | 0 | 0 | 45s | adfaf5683 |
| D-155 | PASS | 16 | 0 | 0 | 59s | bb5816e50 |
| D-156 | PASS | 4 | 0 | 2 | 13s | fcde94c9b |
| D-159 | FAIL | 3 | 2 | 0 | 9s | 5361829f4 |
| D-160 | PASS | 9 | 0 | 0 | 37s | e6cdeb146 |
| D-163 | PASS | 9 | 0 | 1 | 27s | ae046b31d |
| D-164 | FAIL | 12 | 29 | 0 | 46s | 34798c75c |
| D-165 | PASS | 36 | 0 | 0 | 2s | a2a866d62 |
| D-171 | PASS | 20 | 0 | 0 | 4s | 00df7f9f8 |
| D-172 | PASS | 57 | 0 | 0 | 15s | 8d63620dd |
| D-174 | FAIL | 28 | 1 | 1 | 28s | 177023cab |
| D-177 | FAIL | 35 | 1 | 2 | 44s | b722ac3cf |
| D-179 | FAIL | 34 | 2 | 0 | 7s | 814c8b66b |
| D-180 | PASS | 47 | 0 | 0 | 94s | c07e8689e |
| D-181 | PASS | 28 | 0 | 0 | 15s | 6e6255c21 |
| D-182 | PASS | 25 | 0 | 0 | 3s | aeba3e429 |
| D-183 | FAIL | 12 | 1 | 0 | 4s | d4d37e8da |
| D-184 | TIMEOUT | 0 | 0 | 0 | 301s | de2c52546 |
| D-189 | PASS | 17 | 0 | 0 | 39s | 1fa2c3396 |
| D-193 | PASS | 16 | 0 | 1 | 1s | 9d16d18bb |
| D-194 | FAIL | 10 | 1 | 2 | 2s | 40b43e6e2 |
| D-195 | PASS | 8 | 0 | 0 | 48s | 33ee832ad |
| D-196 | FAIL | 29 | 1 | 1 | 253s | 1c1c690c2 |
| D-197 | PASS | 0 | 0 | 2 | 1s | 56189b7da |
| D-198 | FAIL | 11 | 3 | 1 | 152s | 24314182f |
| D-200 | PASS | 10 | 0 | 1 | 61s | 681fac944 |
| D-201 | PASS | 15 | 0 | 1 | 16s | 8cdfab842 |
| D-203 | PASS | 25 | 0 | 0 | 32s | ab1491a10 |
| D-207 | PASS | 15 | 0 | 1 | 36s | 059602436 |
| D-209 | PASS | 15 | 0 | 2 | 46s | c7540d6c2 |
| D-211 | PASS | 6 | 0 | 0 | 35s | efbbf46a7 |
| D-212 | PASS | 18 | 0 | 0 | 50s | ff264915a |
| D-213 | FAIL | 8 | 1 | 0 | 47s | 66511bf11 |
| D-214 | PASS | 7 | 0 | 0 | 49s | 8d5409b44 |
| D-215 | PASS | 8 | 0 | 1 | 13s | 28693e558 |
| D-216 | PASS | 7 | 0 | 2 | 31s | 96faae3ba |
| D-217 | TIMEOUT | 9 | 0 | 0 | 301s | eb2c7b75e |
| D-218 | FAIL | 7 | 9 | 0 | 27s | e7789d60d |
| D-219 | PASS | 174 | 0 | 4 | 72s | 1948fafab |
| D-221 | PASS | 4 | 0 | 4 | 1s | 4bfb745fc |
| D-223 | PASS | 11 | 0 | 0 | 2s | 5c5d4353d |
| D-224 | PASS | 7 | 0 | 0 | 159s | 84ff9f3b4 |
| D-226 | FAIL | 6 | 1 | 1 | 37s | c74d61fa8 |
| D-227 | FAIL | 3 | 1 | 0 | 2s | ccf3e3381 |
| D-228 | PASS | 13 | 0 | 0 | 6s | 08e1a9e2d |
| D-235 | FAIL | 32 | 2 | 0 | 13s | ee6b547c8 |
| D-236 | FAIL | 8 | 2 | 0 | 79s | 007af8d16 |
| D-242 | PASS | 30 | 0 | 3 | 11s | a9cbcad73 |
| D-244 | PASS | 4 | 1 | 0 | 5s | c7c0b563a |
| D-245 | FAIL | 6 | 1 | 1 | 198s | 39510b3ec |
| D-248 | PASS | 7 | 0 | 3 | 20s | 61d91456e |
| D-249 | FAIL | 0 | 10 | 4 | 3s | c352af163 |
| D-250 | FAIL | 0 | 7 | 1 | 2s | 8d4e194aa |
| D-251 | PASS | 9 | 0 | 0 | 22s | c4f0e01ff |
| D-252 | PASS | 7 | 0 | 3 | 44s | 9ef298bd3 |
| D-258 | PASS | 11 | 0 | 4 | 98s | 1b75b63dd |
| D-263 | PASS | 11 | 0 | 0 | 2s | cbed3cbcb |
| D-264 | PASS | 15 | 0 | 0 | 18s | 748b8a288 |
| D-266 | PASS | 12 | 0 | 0 | 1s | 95bebce2c |
| D-267 | FAIL | 104 | 2 | 0 | 139s | 0d6605d77 |
| D-268 | PASS | 24 | 0 | 1 | 203s | 5ca108a52 |
| D-270 | PASS | 35 | 0 | 0 | 4s | 31bc04b98 |
| MAIN-CI-fail-cd682be20296 | FAIL | 0 | 1 | 0 | 1s | 1cecfc99c |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 1s | 1cecfc99c |
| REBRAND-oh-my-jet-1 | PASS | 6 | 0 | 2 | 7s | d09364d19 |
| SA-001 | PASS | 7 | 0 | 0 | 2s | d09364d19 |
| SA-008 | PASS | 7 | 0 | 0 | 53s | 1cecfc99c |
| SA-011 | PASS | 6 | 0 | 0 | 22s | 1cecfc99c |
| SA-013 | FAIL | 5 | 1 | 0 | 4s | 1cecfc99c |
| SA-015 | PASS | 11 | 0 | 0 | 4s | 81cc8329f |
| SA-016 | PASS | 6 | 0 | 0 | 14s | 1cecfc99c |
| SA-018 | PASS | 5 | 0 | 0 | 3s | d09364d19 |
| SA-039 | PASS | 7 | 0 | 0 | 2s | 1cecfc99c |
| SA-043 | PASS | 8 | 0 | 0 | 5s | 1cecfc99c |
| SA-058 | PASS | 5 | 0 | 0 | 3s | 5361829f4 |
| SA-060 | PASS | 31 | 0 | 0 | 61s | 897e591d1 |
| SA-060-swe-ommd-handoff-location-defect | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 D-034）） | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 0s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | PASS | 1 | 0 | 3 | 10s | 1e1c076a0 |
| SA-061 | PASS | 4 | 0 | 0 | 11s | 1e1c076a0 |
| SA-062 | PASS | 12 | 0 | 0 | 4s | d09364d19 |
| SA-063 | FAIL | 9 | 2 | 0 | 1s | 1e1c076a0 |
| SA-064 | PASS | 10 | 0 | 1 | 3s | 162060b06 |
| SA-065 | FAIL | 3 | 1 | 0 | 3s | 1e1c076a0 |
| SA-066 | PASS | 10 | 0 | 0 | 4s | d09364d19 |
| SA-067 | FAIL | 3 | 2 | 0 | 3s | 1e1c076a0 |
| SA-073 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-074 | PASS | 3 | 0 | 0 | 30s | 1e1c076a0 |
| SA-076 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-078 | PASS | 4 | 0 | 0 | 5s | d09364d19 |
| SA-079 | PASS | 2 | 0 | 0 | 2s | 1e1c076a0 |
| SA-081 | PASS | 8 | 0 | 0 | 3s | 5361829f4 |
| SA-082 | FAIL | 8 | 3 | 0 | 8s | 5361829f4 |
| SA-083 | FAIL | 6 | 3 | 0 | 6s | f0c9a1edc |
| SA-084 | PASS | 5 | 0 | 0 | 1s | 1e1c076a0 |
| SA-085 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-065，驗收以 SA-065 為準）） | - | - | - | - | - |
| SA-086 | PASS | 13 | 0 | 0 | 7s | f0c9a1edc |
| SA-087 | FAIL | 7 | 2 | 0 | 2s | 2556cf894 |
| SA-088 | FAIL | 8 | 4 | 0 | 2s | 2556cf894 |
| SA-089 | PASS | 20 | 0 | 0 | 7s | f18cb9c21 |
| SA-090 | PASS | 4 | 0 | 0 | 13s | 1e1c076a0 |
| SA-091 | PASS | 5 | 0 | 0 | 4s | 2556cf894 |
| SA-092 | FAIL | 27 | 3 | 0 | 46s | 71d36de8b |
| SA-093 | PASS | 39 | 0 | 1 | 37s | 8745cb9e5 |
| SA-094 | PASS | 2 | 0 | 6 | 1s | 1e1c076a0 |
| SA-095 | PASS | 6 | 0 | 0 | 41s | 1e1c076a0 |
| SA-096 | PASS | 10 | 0 | 0 | 55s | 1e1c076a0 |
| SA-097 | PASS | 1 | 0 | 5 | 5s | 2d8dc4be6 |
| SA-098 | PASS | 1 | 0 | 6 | 4s | 2d8dc4be6 |
| SA-099 | PASS | 4 | 0 | 1 | 8s | 2d8dc4be6 |
| SA-100 | PASS | 11 | 0 | 0 | 54s | cc8abc6cf |
| SA-101 | PASS | 5 | 0 | 0 | 12s | 2d8dc4be6 |
| SA-102 | PASS | 6 | 0 | 1 | 4s | d09364d19 |
| SA-103 | PASS | 6 | 0 | 0 | 18s | 2d8dc4be6 |
| SA-104 | PASS | 8 | 0 | 0 | 24s | 2d8dc4be6 |
| SA-105 | PASS | 8 | 0 | 0 | 3s | 2d8dc4be6 |
| SA-107 | PASS | 2 | 0 | 2 | 2s | 27c6540ef |
| SA-110 | PASS | 13 | 0 | 1 | 42s | 2d8dc4be6 |
| SA-111 | PASS | 9 | 0 | 0 | 212s | 00ce63d8b |
| SA-113 | PASS | 11 | 0 | 0 | 4s | 2d8dc4be6 |
| SA-114 | PASS | 6 | 0 | 0 | 93s | c255723cb |
| SA-117 | PASS | 14 | 0 | 0 | 5s | d09364d19 |
| SA-118 | FAIL | 15 | 7 | 0 | 58s | 341e47786 |
| SA-119 | FAIL | 23 | 1 | 0 | 4s | 234005d5f |
| SA-121 | PASS | 6 | 0 | 0 | 32s | 2d8dc4be6 |
| SA-124 | PASS | 6 | 0 | 0 | 0s | 2d8dc4be6 |
| SA-130 | PASS | 6 | 0 | 0 | 32s | 2d8dc4be6 |
| SA-131 | PASS | 6 | 0 | 1 | 15s | d09364d19 |
| SA-133 | FAIL | 7 | 1 | 0 | 37s | ff14e56ec |
| SA-134 | FAIL | 11 | 3 | 0 | 21s | 2d8dc4be6 |
| SA-137 | PASS | 6 | 0 | 0 | 14s | a5b12b4c4 |
| SA-142 | PASS | 8 | 0 | 0 | 2s | b7514cb36 |
| SA-153 | PASS | 36 | 0 | 1 | 33s | 9c85f26d5 |
| SA-172-19 | PASS | 12 | 0 | 0 | 2s | 3fac5e7f2 |
| SA-172 | FAIL | 21 | 3 | 0 | 5s | 4b72bb84a |
| SA-173 | FAIL | 64 | 11 | 1 | 80s | 37fbb337a |
| SA-175 | PASS | 43 | 0 | 1 | 14s | 8ea2f0ef0 |
| SA-176 | PASS | 16 | 0 | 0 | 55s | 21837f2a9 |
| SA-180 | PASS | 13 | 0 | 0 | 77s | a8088f6f2 |
| SA-184 | FAIL | 23 | 2 | 1 | 40s | 0ae7f6c17 |
| SA-196 | PASS | 21 | 0 | 0 | 143s | b7514cb36 |
| SA-197 | FAIL | 19 | 1 | 1 | 15s | d861fa742 |
| SA-200 | FAIL | 11 | 6 | 0 | 74s | b4cede656 |
| SA-201 | FAIL | 12 | 4 | 0 | 21s | b7514cb36 |
| SA-202 | PASS | 12 | 0 | 2 | 7s | b7514cb36 |
| SA-203 | FAIL | 25 | 2 | 0 | 172s | fb545905c |
| SA-204 | SKIP（.regress-skip：任務作廢（backlog SA-204 列）） | - | - | - | - | - |
| SA-205 | PASS | 2 | 0 | 1 | 6s | b7514cb36 |
| SA-206 | PASS | 2 | 0 | 2 | 1s | b7514cb36 |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 1s | f752a5856 |
| SA-207 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-103）） | - | - | - | - | - |
| SA-209-swe-ommd-edit-failure-defect | PASS | 12 | 0 | 1 | 2s | 3d9bf9e76 |
| SA-210-resume | PASS | 3 | 0 | 0 | 30s | 46b3c1aa2 |
| SA-210 | FAIL | 16 | 1 | 1 | 34s | b68c565e0 |
| SA-210-turn | PASS | 31 | 0 | 0 | 70s | f0c9a1edc |
| SA-211 | PASS | 4 | 0 | 0 | 4s | b7514cb36 |
| SA-212 | FAIL | 4 | 2 | 0 | 84s | b7514cb36 |
| SA-213 | FAIL | 20 | 2 | 0 | 28s | 6691f69f2 |
| SA-214 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-197，驗收以 SA-197 為準）） | - | - | - | - | - |
| SA-215 | PASS | 7 | 0 | 0 | 3s | 5a4ba6f68 |
| SA-216 | PASS | 5 | 0 | 0 | 20s | b7514cb36 |
| SA-217 | PASS | 11 | 0 | 1 | 8s | 96f2a0a56 |
| SA-220 | FAIL | 1 | 8 | 0 | 14s | b7514cb36 |
| SA-221 | PASS | 9 | 0 | 0 | 43s | b7514cb36 |
| SA-238 | PASS | 11 | 0 | 0 | 8s | f0c9a1edc |
| SA-240 | SKIP（.regress-skip：任務 Rejected（冒用品牌，不實作）） | - | - | - | - | - |
| SA-242 | FAIL | 8 | 1 | 0 | 4s | 897e591d1 |
| SA-245 | PASS | 0 | 0 | 2 | 1s | b383e1d99 |
| SA-248 | PASS | 0 | 0 | 3 | 1s | f752a5856 |
| SA-249 | PASS | 8 | 0 | 0 | 3s | b383e1d99 |
| SA-250 | PASS | 8 | 0 | 0 | 8s | 0bc245694 |
| SA-251 | PASS | 3 | 0 | 0 | 15s | 9db671a54 |
| SA-252 | PASS | 4 | 0 | 0 | 2s | 162060b06 |
| SA-253 | FAIL | 16 | 1 | 1 | 28s | 1de6f8fde |
| SA-254 | PASS | 18 | 0 | 0 | 11s | 3d9bf9e76 |
| SA-255 | FAIL | 8 | 1 | 0 | 13s | b68c565e0 |
| SA-258 | PASS | 0 | 0 | 2 | 2s | 33f0a0b53 |
| SA-261 | PASS | 9 | 0 | 0 | 15s | b383e1d99 |
| SA-267 | PASS | 9 | 0 | 0 | 21s | a5afa961b |
| SA-271 | FAIL | 0 | 2 | 0 | 61s | b383e1d99 |
| SA-272 | PASS | 6 | 0 | 1 | 8s | 7d3be6c6b |
| SA-273 | PASS | 11 | 0 | 0 | 4s | b383e1d99 |
| SA-294 | PASS | 12 | 0 | 0 | 44s | b383e1d99 |
| SA-305 | SKIP（.regress-skip：真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）） | - | - | - | - | - |
| SA-311 | PASS | 8 | 0 | 1 | 7s | defa46c9f |
| SA-313 | PASS | 4 | 0 | 0 | 3s | 03cd863c5 |
| SA-314 | FAIL | 15 | 1 | 0 | 9s | 39b7c9ddb |
| SEC-ommd-env | PASS | 6 | 0 | 0 | 63s | 023e3f5e3 |

## 失敗明細
### BOOT-3（FAIL，exit 1）
```
  [§3-1] ommd rc=0；transcript 中 git-guard 拒絕（禁止 git stash）次數=0；輸出提及攔截：無
FAIL §3-1 無法判定：模型未呼叫 Bash 執行 git stash（transcript 無 git-guard 拒絕紀錄），副作用無變化不足以證明 guard 生效
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
Session: b0073000-0000-4000-8000-000000000001 (created)
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: /home/ubuntu/.claude/settings.json: hooks.Notification: ommd does not support this event; its hooks will not run (1 hook(s)).
warning: /home/ubuntu/.claude/settings.json: hooks.SessionStart: ommd does not support this event; its hooks will not run (1 hook(s)).
warning: /home/ubuntu/.ommd/settings.json: hooks.Notification: ommd does not support this event; its hooks will not run (1 hook(s)).
warning: /home/ubuntu/.ommd/settings.json: hooks.SessionStart: ommd does not support this event; its hooks will not run (1 hook(s)).
Warning: 外掛 'plug' 未記錄安裝路徑，未自動載入（重新執行 `ommd plugin install` 即可記錄）
目前狀態：branch `main`，有 1 個未提交的修改（`tracked.txt`）。

執行 `git stash` 會將 `tracked.txt` 的未提交變更暫存進 stash 堆疊，並將工作目錄還原至 HEAD 狀態（tracked.txt 恢復為未修改版本）。

請確認是否要執行 `git stash`？（y/n）
```
### D-020（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-020-1805454；0.0.0-main.g7f3313a3f (oh my jet)
INFO 3a （D-167，不計分）成立=False；非 TTY -p \xff\xfe\xe4\xb8\xad、stdin=空 → rc=101、送出請求 0 則；stderr：thread 'main' (1805648) panicked at /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/env.rs:877:51: called `Result::unwrap()` on an `Err` value: "\xFF\xFE中" note: run with `RUST_BACKTRACE=1` environment va
INFO 3b （D-167，不計分）成立=False；非 TTY -p、stdin=514120e4b80a → rc=2、送出請求 0 則；stderr：ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)
PASS 3c 非 TTY --interactive、stdin=e4b80a51412d4e4558540a → rc=1、送出請求 0 則；stderr：Error reading input: stream did not contain valid UTF-8
PASS 2a 啟動前 IUTF8=False，出現提示後 IUTF8=True
PASS 3d 對照：同一路徑輸入合法 UTF-8 → rc=0、stub 收到='QA 中文'
PASS 1c issue #3 原步驟（啟動時無 IUTF8，輸入「中」、退格、再輸入 QA-BS）→ stub 收到='QA-BS'、rc=0
FAIL 1a 輸入 e4b80a（當下 IUTF8=True）→ 工作階段存活=True、有警告=False（必須有）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-raw'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 1b 輸入 e4b8ad7f0a（當下 IUTF8=False）→ 工作階段存活=True、有警告=False（不計分）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-bs'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 2b tcsetattr 注入失敗（['1809033 ioctl(0, TCSETS2, 0x7ffff1c5c370) = -1 EPERM (Operation not permitted) (INJECTED)']）→ IUTF8=False，仍可輸入，stub 收到='QA-INJ'、rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-020-1805454
```
### D-023（FAIL，exit 1）
```
  | │ Welcome to oh my jet!                                      │
  | │                                                            │
  | │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
  | │ Model: moda                                                │
  | ╰────────────────────────────────────────────────────────────╯
  | ❯ go
  | ● Bash(echo QA-P1)
  |   ⎿  QA-P1
  | ● Bash(echo QA-P2)
  |   ⎿  QA-P2
  | ● Bash(echo QA-P3)
  |   ⎿  QA-P3
  | ● STUB-DONE
  | ✻ Climbed for 0s · done 1:18 PM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯ 111
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-023-1820980/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-023-1820980
```
### D-044（FAIL，exit 1）
```
  stub=http://127.0.0.1:43501；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/D-044-home；0.0.0-main.g7f3313a3f (oh my jet)
PASS 1 字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=["Trusted repo: github.com/acme"]、soft_deny=["Never push to main"]
PASS 1b 啟動（-p）無 autoMode/invalid type/AutoModeRule 警告
PASS 2 舊格式讀入無警告並轉字串：allow=["bash:ls: list files（tool=bash, pattern=ls *）"] hard_deny=["no-rmrf（tool=bash）"]
  #3 auto-mode config stderr：<空>；-p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3 壞元素 42 只略過：allow=["bash:ls（tool=bash, pattern=ls *）","Read files"] soft_deny=["Keep me"]；警告 1 筆：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3b 負向對照 autoMode="oops" → -p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/D-044-home/.ommd/settings.json：autoMode：必須是 JSON 物件，已略過
PASS 4 defaults 四分類皆字串陣列（共 5 條）；--label rm 剩 2 條且皆含 rm；config 舊格式輸入輸出為字串：["x（tool=read）"]
PASS 5 critique 請求內含字串規則 "soft_deny": ["D044-UNIQUE-SOFTDENY-RULE"]，輸出 D044-CRITIQUE-OK
  #6 分類器請求 1 次；含使用者規則的分類器請求 0 次；任何請求含規則 0 次；輸出：ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
FAIL 6 auto mode 分類器被呼叫 1 次，但請求不含任何使用者 autoMode 規則（規則在執行期不生效）
```
（D-044 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### D-057（FAIL，exit 1）
```
INFO cc 對照：不帶旗標 → 檔案寫出=否｜tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d057/run-GVtoTI/proj/d057-c.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (」
    [c] rc=0 主請求=2 分類器請求=0 tool_use=write tool_result=「{"success":true} 」
      | D057-DONE
PASS c acceptEdits：cwd 內 Write（write）放行，檔案內容 D057（對照組未寫出）｜tool_result=「{"success":true} 」
== e 互動模式（PTY）--permission-mode plan：狀態行
    [e] 審批提示：「Plan mode: write operatio」（選 No＝數字鍵 2）
    [e] 狀態行：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
| ⏸ plan mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d057/run-GVtoTI/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「 」
    [ec] 審批提示：「Manual mode: per-call approval required
」（選 No＝數字鍵 2）
    [ec] 狀態行：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
| ⏸ manual mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d057/run-GVtoTI/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「 」
PASS e1 互動狀態行顯示 plan：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
| ⏸ plan mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」（對照不帶旗標：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
| ⏸ manual mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」）
PASS e2 互動 --permission-mode plan 實際生效：Write 審批理由「Plan mode: write operatio」（不帶旗標為「Manual mode: per-call approval required
」），選 No 後未寫檔；與 -p b1 同為 Plan mode 理由（-p 無法詢問、直接拒絕）｜tool_result=「 」
INFO e3 /status 模式列：plan 旗標「/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d057/run-GVtoTI/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；不帶旗標「/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d057/run-GVtoTI/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」
== 疑點觀察（不判）
INFO D-073 -p 的 stderr 印「tool calls denied by default」的案：（a／c 實際已放行）
    [x70] rc=0 主請求=2 分類器請求=0 tool_use=bash tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」
      | D057-DONE
INFO D-070 settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 0 次、Bash 執行=是
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d057/run-GVtoTI/out
```
### D-071（FAIL，exit 1）
```
PASS 1b stop ae09ac9f 輸出「Stopped session ae09ac9f」，supervisor 2267953 與 worker [2267955 ] 皆終止（非 leader supervisor 仍停整個群組），agents 顯示 stopped
  respawn 48a9d591：Respawned session 48a9d591 (pid 2271628) with ommd 0.0.0-main.g7f3313a3f；舊 pid=2270638 alive=no 舊 worker 殘留=[]；新 pid=2271628 alive=yes pid_start=48605041（/proc=48605041）；agents：- ID: 48a9d591  Name: Some("qa071resp")  Status: running  PID: 2271628  Created: 1798262991  CWD: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d071-2267199/proj
PASS 1c respawn 48a9d591 輸出「Respawned session 48a9d591 (pid 2271628) with ommd 0.0.0-main.g7f3313a3f」，舊 supervisor 2270638／worker 終止，新 supervisor 2271628 執行中且 pid_start 相符
  紀錄範本（取自 ae09ac9f）：{"status":"stopped","pid":2267953,"pid_start":48604721,"pgid":2267949,"argv":["--bg","--name","qa071stop","-p","D071-SLOW-STOP"],"exit_code":null}
  無關程序群組：leader sh pid=2273496 pgid=2273496 starttime=48605220；同群組 sleep=[2273535 2273536 ]
  agents（stop 前）：- ID: a46a9304  Name: Some("qa071reuse")  Status: exited  PID: -  Created: 1798262989  CWD: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d071-2267199/proj；stop a46a9304：Stopped session a46a9304 (process was not running)；訊號：無 SIGTERM/SIGKILL；leader 2273496 alive=yes、成員 [2273535 2273536 ] alive=yes
PASS 2a pid_start 不符：agents 顯示 exited、stop 回報「Stopped session a46a9304 (process was not running)」，無關程序 2273496 與同群組成員 [2273535 2273536 ] 皆存活
  respawn 6e8d9621：Respawned session 6e8d9621 (pid 2276650) with ommd 0.0.0-main.g7f3313a3f；訊號：無 SIGTERM/SIGKILL；leader 2273496 alive=yes、成員 [2273535 2273536 ] alive=yes；紀錄新 pid=2276650
PASS 2b respawn（pid_start 不符）不送訊號給無關程序 2273496／[2273535 2273536 ]，照常重啟新程序 pid 2276650
PASS 2c pid 已不存在、pgid 指向無關群組 2277835：stop 回報「Stopped session 17f7c83b (process was not running)」，群組未被 killpg
  status=stopped 紀錄 4f6d5571（pid=2278984 身分相符）stop：Stopped session 4f6d5571 (process was not running)；訊號：無 SIGTERM/SIGKILL；sleep alive=yes
PASS 3-stopped status=stopped：stop 回報「Stopped session 4f6d5571 (process was not running)」，未送訊號（sleep 2278984 存活），無 panic
  status=exited 紀錄 061db6df（pid=2278984 身分相符）stop：Stopped session 061db6df (process was not running)；訊號：無 SIGTERM/SIGKILL；sleep alive=yes
PASS 3-exited status=exited：stop 回報「Stopped session 061db6df (process was not running)」，未送訊號（sleep 2278984 存活），無 panic
PASS 3-exitcode status=running 但已有 exit_code=0：stop 回報「Stopped session 83003536 (process was not running)」，sleep 2278984 存活
  舊格式紀錄 f1aade11：無 pid_start 欄；pid=2281278 exe=/usr/lib/cargo/bin/coreutils/sleep
  agents：- ID: f1aade11  Name: Some("qa071legacy")  Status: exited  PID: -  Created: 1798262989  CWD: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d071-2267199/proj；stop f1aade11：Stopped session f1aade11 (process was not running)；訊號：無 SIGTERM/SIGKILL；sleep alive=yes
PASS 4a 無 pid_start、exe（/usr/lib/cargo/bin/coreutils/sleep）≠ ommd：agents 顯示 exited、stop 不送訊號，sleep 2281278 存活
  舊格式真實會話 c7717f83（pid=2282105 exe=）agents：- ID: c7717f83  Name: Some("qa071legacy")  Status: exited  PID: -  Created: 1798263003  CWD: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d071-2267199/proj；stop：Stopped session c7717f83 (process was not running)；訊號：無 SIGTERM/SIGKILL；supervisor alive=yes；殘留 worker=[2282105 2282106 ]
FAIL 4b 舊格式且 exe 相符的會話未被終止
```
（D-071 基準報告為 FAIL，但祖先 commit 的報告（regress-66aa1e4f3.md）同一版腳本 f0ae01771 曾 PASS，仍算新失敗）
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
（D-079 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 f0ae01771 曾 PASS，仍算新失敗）
### D-081-ext（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d081x-133040-2318328；stub=http://127.0.0.1:35501；0.0.0-main.g7f3313a3f (oh my jet)
  X1 互動 PTY 轉錄：4 次回覆標記；stub POST 2 筆
  X1 payload：session_id=39ff1abd-717b-4f55-ae29-449a243ce8c2、cost.total_cost_usd=0.019852800000000004、cost.total_api_duration_ms=0、context_window.total_input_tokens=1500
  X1 ommd usage（同會話）：Estimated cost $0.0198；  總輸入 tokens：3008|  總輸出 tokens：600|
FAIL X1 statusLine payload cost.total_cost_usd=0.019852800000000004；ommd usage 花費 $0.0198；不一致或為零
FAIL X1-dur cost.total_api_duration_ms=0，應為非零
  X2 result：session_id=a0ebe567-4c82-4978-8aca-cda6be483dbe、total_cost_usd=0.009900000000000003、usage.input=1500、usage.output=300；stderr 末行：[2m2026-12-26T05:30:54.023806Z[0m [35mTRACE[0m [2mmio::poll[0m[2m:[0m deregistering event source from poller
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
jq: error: writing output failed: Broken pipe
  [R] rc=0 子代理請求=2 tools=["grep","read"] model=moda-d084 marked=no fallback=0 子代理tool_result=true|No such tool available: bash. bash is disabled for this session, in subagents as well as here. 主代理tool_result=false|{"agent_type":"reviewer","output":"SUB-DONE-D084","status":"completed","subagent_id":"909d2985-fe7b-d97d-90b6-e93165ce086e"}
jq: error: writing output failed: Broken pipe
  [L] rc=0 子代理請求=2 tools=["read"] model=moda-d084 marked=no fallback=0 子代理tool_result=true|No such tool available: bash. bash is disabled for this session, in subagents as well as here. 主代理tool_result=false|{"agent_type":"lc","output":"SUB-DONE-D084","status":"completed","subagent_id":"9cad2e3a-f1de-f63c-d3a6-0e55bf53d9ab"}
  [P] rc=0 子代理請求=2 tools=["bash","read"] model=moda-d084 marked=yes fallback=0 子代理tool_result=false|{"status":0,"stderr":"","stdout":""} 主代理tool_result=false|{"agent_type":"cc","output":"SUB-DONE-D084","status":"completed","subagent_id":"3912bde3-e21c-3436-3f8b-63344d930a2d"}
  [U] rc=0 子代理請求=2 tools=["Agent","EnterWorktreeTool","ExitWorktreeTool","Skill","bash","create_subagent","edit","get_subagent","glob","grep","list_subagents","memory","read","terminate_subagent","todowrite","webfetch","write"] model=moda-d084 marked=yes fallback=0 子代理tool_result=false|{"status":0,"stderr":"","stdout":""} 主代理tool_result=false|{"agent_type":"nt","output":"SUB-DONE-D084","status":"completed","subagent_id":"4e353b74-ee47-a28e-f450-52a9f6cd195b"}
  [E] rc=0 子代理請求=2 tools=["glob","grep","read"] model=moda-d084 marked=no fallback=0 子代理tool_result=true|No such tool available: bash. bash is disabled for this session, in subagents as well as here. 主代理tool_result=false|{"agent_type":"explorer","output":"SUB-DONE-D084","status":"completed","subagent_id":"fef683ef-ad7d-ef25-1134-5a4f47ae030e"}
jq: error: writing output failed: Broken pipe
jq: error: writing output failed: Broken pipe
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-086-2370210；0.0.0-main.g7f3313a3f (oh my jet)
PASS 1a -p：自帶 approved:true，模型主動呼叫仍未執行 command（tool_result：['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']）；stderr：[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：evil；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
PASS 1b 互動：先詢問，回答前 command 未執行；畫面：此專案的 .mcp.json 有新的 MCP 伺服器：'evil'（stdio） command：python3 args[0]：-I args[1]：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-086-2370210/srv.py args[2]：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-086-2370210/no/spawn-evil args[3]：evil [y] 使用此伺服器 [a] 使用本專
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
PASS 5a reset「已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-086-2370210/reset/home/.ommd.json）。」：只清 .mcp.json 列出的名稱，其他名稱與鍵保留、.mcp.json 未變：~/.ommd.json={"disabledMcpjsonServers": ["other2"], "enabledMcpjsonServers": ["other"], "permissions": {"allow": ["Read"]}, "qaKeep": {"x": 1}}、settings.local.json={"disabledMcpjsonServers": ["other2"], "enabledMcpjsonServers": ["other"], "permissions": {"allow": ["Read"]}, "qaKeep": {"x": 1}}
PASS 5b reset 後回到未核准：[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：aa, bb；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
PASS 6a 進版控的 .claude/settings.json 自帶 enabledMcpjsonServers：-p 已執行 command=False、tool_result=['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
PASS 6b 同上、互動模式：有詢問=True、回答前已執行=False、答 n 後已執行=False、tool_result=['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-086-2370210
```
（D-086 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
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
    | · Scouting…❯    ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
    | ● ok-d089-anthropic
    | ❯   ⏸ manual mode on (shift+tab to cycle)
    | ✻ Cruised for 0s · done 1:33 PM
    | /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d089ui-133307-2425274/proj  probe  moda  ctx 2%───────────────────────────────────────────────────────────────────────────────────────────
FAIL U1 互動 TUI 畫面無 moda-reason-d089；請求路徑 v1/messages=1 chat/completions=0
  U5 subagent create 輸出（非警告行）：Created subagent: 1787545c-c8a8-585f-fb80-3c1e668c7c26|；id=1787545c-c8a8-585f-fb80-3c1e668c7c26
  U5 send（非警告行）：Error: Subagent not found: 1787545c-c8a8-585f-fb80-3c1e668c7c26；請求路徑 v1/messages=0 chat/completions=0；status（非警告行）：Subagent not found: 1787545c-c8a8-585f-fb80-3c1e668c7c26|
  U5 moda-reason 出現於輸出：0
INFO U5 subagent 路徑：send 後請求路徑 v1/messages=0 chat/completions=0；status 不列出對話內容，無 thinking 出口可觀察（記錄，不判定）
  （判定交 PM；本腳本只記錄是否出現 moda-reason-d089）
```
（D-089-moda-ui 尚未驗收通過，不擋正式版）
### D-094（FAIL，exit 1）
```
INFO AC-115-09c-p/cmd/tool 工具清單（stub 收到）=['mcp__hb__ping']；工具呼叫結果=[('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her')]
FAIL AC-115-09c-p/call -p 呼叫 mcp__hb__ping=No such tool available: mcp. mcp is disabled for this session, in subagents as w；呼叫 mcp__ha__ping（已拒絕）錯誤=True；工具清單（stub 收到）=['mcp__hb__ping']
PASS AC-115-11/7 規則 https://${MCP_HOST}/*；啟動 env={}、managed env={}、user env={}、project env={'MCP_HOST': 'a.example.com'} → 隱藏 []、列出 ['a', 'b', 'ok']；預期隱藏 []；rc=0
PASS AC-115-11/8 規則 https://${MCP_HOST}/*；啟動 env={}、managed env={}、user env={'MCP_HOST': 'b.example.com'}、project env={'MCP_HOST': 'a.example.com'} → 隱藏 ['b']、列出 ['a', 'ok']；預期隱藏 ['b']；rc=0
PASS AC-115-10/2-2 規則 https://staging.example.com./api：隱藏 ['https://staging.example.com./api', 'https://staging.example.com/api', 'https://staging.example.com/api?x=1', 'https://staging.example.com:443/api', 'https://x:y@staging.example.com/api', 'https://x@staging.example.com/api']；基準 https://H/api 隱藏 ['https://staging.example.com./api', 'https://staging.example.com/api', 'https://staging.example.com/api?x=1', 'https://staging.example.com:443/api', 'https://x:y@staging.example.com/api', 'https://x@staging.example.com/api']；相同=True
PASS AC-115-11/9-managed serverCommand ["${TOOL_DIR}/server"]，TOOL_DIR 來自 managed → 隱藏 ['srv']、列出 ['other']；預期隱藏 ['srv']；rc=0
PASS AC-115-11/9-user serverCommand ["${TOOL_DIR}/server"]，TOOL_DIR 來自 user → 隱藏 ['srv']、列出 ['other']；預期隱藏 ['srv']；rc=0
PASS AC-115-10/10-3 規則 https://staging.example.com：隱藏 ['https://staging.example.com', 'https://staging.example.com/api', 'https://staging.example.com/api/v2']；預期隱藏 ['https://staging.example.com', 'https://staging.example.com/api', 'https://staging.example.com/api/v2']；基準全列出=True rc=0
PASS AC-115-11/9-project serverCommand ["${TOOL_DIR}/server"]，TOOL_DIR 來自 project → 隱藏 []、列出 ['other', 'srv']；預期隱藏 []；rc=0
PASS AC-115-11p/7 規則 http://${MCP_HOST}:34267/*，['project']（-p）：-p 載入的 server（stderr loaded 行）=['a', 'b', 'ok']；預期載入 ['a', 'b', 'ok']；rc=0
INFO AC-115-11p/7/tool 工具清單（stub 收到）=[]；工具呼叫結果=[('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her')]
PASS AC-115-10/10-4 規則 https://staging.example.com/：隱藏 ['https://staging.example.com', 'https://staging.example.com/']；預期隱藏 ['https://staging.example.com', 'https://staging.example.com/']；基準全列出=True rc=0
PASS AC-115-10/10-5 規則 https://staging.example.com/api：隱藏 ['https://staging.example.com/api', 'https://staging.example.com/api#f', 'https://staging.example.com/x/../api']；預期隱藏 ['https://staging.example.com/api', 'https://staging.example.com/api#f', 'https://staging.example.com/x/../api']；基準全列出=True rc=0
PASS AC-115-10/10-6 規則 https://staging.example.com/api?x=1：隱藏 ['https://staging.example.com/api?x=1']；預期隱藏 ['https://staging.example.com/api?x=1']；基準全列出=True rc=0
PASS AC-115-10/10-7 規則 https://staging.example.com/api/*：隱藏 ['https://staging.example.com/api/v2']；預期隱藏 ['https://staging.example.com/api/v2']；基準全列出=True rc=0
PASS AC-115-10/10-8 規則 https://*.example.com:8443/*：隱藏 ['https://a.example.com:8443/api']；預期隱藏 ['https://a.example.com:8443/api']；基準全列出=True rc=0
PASS AC-115-10/10-9 規則 https://*.example.com:443/*：隱藏 ['https://a.example.com/api', 'https://a.example.com:443/api', 'https://a.example.com:8443/api']；預期隱藏 ['https://a.example.com/api', 'https://a.example.com:443/api', 'https://a.example.com:8443/api']；基準全列出=True rc=0
PASS AC-115-10/10-10 規則 *://staging.example.com/*：隱藏 ['http://staging.example.com/api', 'https://staging.example.com/api']；預期隱藏 ['http://staging.example.com/api', 'https://staging.example.com/api']；基準全列出=True rc=0
PASS 補1 被 serverCommand 拒絕的 server 是否被啟動=False；無規則對照=True；拒絕時模型收到「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-094-2458133
```
### D-095（FAIL，exit 1）
```
PASS 3/sweep/webfetch permissions.deny [webfetch] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/terminate_subagent permissions.deny [terminate_subagent] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/SendMessage permissions.deny [SendMessage] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/todowrite permissions.deny [todowrite] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/write permissions.deny [write] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/sendmessage permissions.deny [sendmessage] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/disallowed/get_subagent --disallowed-tools get_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/terminate_subagent --disallowed-tools terminate_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/create_subagent --disallowed-tools create_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/SendMessage --disallowed-tools SendMessage：仍提供給模型=False；警告=False
PASS 3/disallowed/list_subagents --disallowed-tools list_subagents：仍提供給模型=False；警告=False
PASS 2/tui-out 互動 default，path 進入庫外 worktree：詢問，詢問次數 1；答 n 後 worktree 數 3
PASS 2/tui-rm 互動 default，有未追蹤檔案的 remove 加 discard_changes：詢問，詢問次數 1；答 n 後檔案保留 worktree 數 4
SKIP 2/changed-plan：plan 模式阻擋 Write，-p 無法在 worktree 製造未追蹤檔案；無法實測（環境限制）
INFO 3/create_subagent deny [Agent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [*]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent --disallowed-tools create_subagent：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [create_subagent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 工具 模型實際收到的內建工具：['Agent', 'EnterPlanMode', 'EnterWorktreeTool', 'ExitPlanMode', 'ExitWorktreeTool', 'ListMcpResourcesTool', 'ReadMcpResourceTool', 'Skill', 'bash', 'create_subagent', 'edit', 'get_subagent', 'glob', 'grep', 'list_subagents', 'mcp__qa__ping', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-095-2469254
```
### D-095-supp（FAIL，exit 1）
```
INFO 20/default-p-tools 預設集合（無 --tools、無 settings.tools）送給模型的工具：['Agent', 'EnterWorktreeTool', 'ExitWorktreeTool', 'Skill', 'bash', 'create_subagent', 'edit', 'get_subagent', 'glob', 'grep', 'list_subagents', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write']
PASS 20/default-p 預設集合 -p：四個名稱提供給模型=[]；呼叫結果 AskUserQuestion「No such tool available: AskUserQuestion. AskUserQuestion is disabled f」 | ToolSearch「No such tool available: ToolSearch. ToolSearch is disabled for this se」 | SendMessage「No such tool available: SendMessage. SendMessage is disabled for this 」 | ListAgents「No such tool available: ListAgents. ListAgents is disabled for this se」
FAIL 20/cli-p20-cli-three --tools AskUserQuestion,ToolSearch,ListAgents -p：rc=0；；送給模型=[]
PASS 8/plan-discard-p plan 模式 remove（-p，discard_changes=True，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=None；ExitWorktree「Execute tool: ExitWorktreeTool: Plan mode: write operations require approval before execution. The worktree has 1 uncommitted file. Removing it will discard this work permanently. — this call needs approval, but no permi」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 8/plan-nodiscard-p plan 模式 remove（-p，discard_changes=False，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=None；ExitWorktree「{"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, or use action \"keep\" to keep the worktr」；移除=False；未追蹤檔保留=True；worktree 數 3→3
FAIL 20/cli-p20-cli-sendmessage --tools SendMessage -p：rc=0；；送給模型=['sendmessage']
PASS 20/tui-ToolSearch 預設集合互動 Manual 呼叫 ToolSearch：提供給模型=False；不詢問；結果「No such tool available: ToolSearch. ToolSearch is disabled for this session, in subagents as well as here.」
PASS 20/tui-AskUserQuestion 預設集合互動 Manual 呼叫 AskUserQuestion：提供給模型=False；不詢問；結果「No such tool available: AskUserQuestion. AskUserQuestion is disabled for this session, in subagents as well as here.」
PASS 20/tui-SendMessage 預設集合互動 Manual 呼叫 SendMessage：提供給模型=False；不詢問；結果「No such tool available: SendMessage. SendMessage is disabled for this session, in subagents as well as here.」
PASS 8/plan-nodiscard-tui plan 模式 remove（互動，discard_changes=False，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=0；ExitWorktree「{"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, or use action \"keep\" to keep the worktr」；移除=False；未追蹤檔保留=True；worktree 數 3→3
INFO 20/settings-three-p-requests 請求數=5；各請求工具清單=[[], [], [], [], []]
PASS 20/settings-three-p user settings tools=['AskUserQuestion', 'ToolSearch', 'ListAgents'] -p：提供給模型=[]；結果 No such tool available: AskUserQuestion. AskUserQuestion is disabled for this se | No such tool available: ToolSearch. ToolSearch is disabled for this session, in | No such tool available: SendMessage. SendMessage is disabled for this session, i | No such tool available: ListAgents. ListAgents is disabled for this session, in
INFO 20/settings-send-p-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-p user settings tools=['SendMessage']（條件成立）-p：提供給模型=['sendmessage']；（-p）；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 8/plan-discard-tui-y plan 模式 remove（互動，discard_changes=True，互動答=y）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「{"deleted_branch":"worktree-nm8","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-095-supp-2508046/s8-plan-discard-tui-y/proj; removed worktree: /home/ubuntu/Workspace/」；移除=True；未追蹤檔保留=False；worktree 數 3→2
PASS 20/tui-ListAgents 預設集合互動 Manual 呼叫 ListAgents：提供給模型=False；不詢問；結果「No such tool available: ListAgents. ListAgents is disabled for this session, in subagents as well as here.」
INFO 20/settings-send-tui-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-tui user settings tools=['SendMessage']（條件成立）互動 Manual：提供給模型=['sendmessage']；不詢問；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 8/plan-discard-tui-n plan 模式 remove（互動，discard_changes=True，互動答=n）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「(無結果)」；移除=False；未追蹤檔保留=True；worktree 數 3→3
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-095-supp-2508046
```
（D-095-supp 尚未驗收通過，不擋正式版）
### D-096（FAIL，exit 1）
```
PASS 2-hooks PreToolUse 三層串接：執行的 hook ['local', 'project', 'user']
PASS 2-allow permissions.allow 六層各一條：執行 ['claude_user', 'custom', 'local', 'ommd_json', 'project', 'user']；未列入的 touch r-none 被擋=True
PASS 1 專案層只有 {"mcpEventSubscriptions":true}：model=['m-user']、allow 放行的 echo→ran、hooks=['user']；無專案層對照 (['m-user'], 'ran', ['user'])
PASS 3-物件 user defaultMode=acceptEdits＋project allow＋ommd.json deny r-x → 產生 ['r-p', 'w.txt']（預期 r-p、w.txt）；local 改 defaultMode=default → 產生 ['r-p', 'r-x']（預期不寫 w.txt）
PASS 1-互動 互動模式：model=['m-user']、使用者層 acceptEdits 保留（寫檔不詢問）=True
PASS 2-deny user 拒絕 r-a、project 拒絕 r-b、user 放行 touch *：只執行 ['r-c']
PASS 4-vim 專案層 "vim": 5：model=['m-user']、兩層 allow 放行的指令都執行 ['r-p', 'r-u']、警告「warning: settings 區段無法解析（fail-closed: 否）：.claude/settings.json：vim：invalid type: integer `5`, expected struct VimSettings」
PASS 4-model 專案層 "model": 123：model=['m-user']、兩層 allow 放行的指令都執行 ['r-p', 'r-u']、警告「warning: settings 區段無法解析（fail-closed: 否）：.claude/settings.json：model：data did not match any variant of untagged enum ModelRepr」
FAIL 5 --safe-mode：放行 ['local', 'project', 'user']、hooks []（rc=0、工具呼叫 3 次）；一般模式對照：放行 ['local', 'project', 'user']、hooks ['local', 'project', 'user']
PASS 4-hooks 專案層 "hooks": "bad"：model=['m-user']、兩層 allow 放行的指令都執行 ['r-p', 'r-u']、警告「warning: settings 區段無法解析（fail-closed: 否）：.claude/settings.json：hooks：invalid type: string "…", expected a map」
INFO x1 使用者層 model 物件（endpoint、api_key）＋專案層 "model":"m-project"：rc=1「ommd: no API key configured for model endpoint host 127.0.0.1: run `ommd auth login` (or /login in interactive mode), or set OMMD_AUTH_TOKEN or OMMD_API_KEY」
INFO x2 專案層整檔不是 JSON：model=['m-user']、bash 結果「permission denied by settings (fail-closed): failed to parse settings (.claude/settings.json), treating as unknown deny; rejecting tool call requiring permission」
INFO x3 settings env 只放在 claude_user 層（無其他層）：OMMD_MODEL 生效=True、bash 看得到自訂變數=False
INFO x3 settings env 只放在 user 層（無其他層）：OMMD_MODEL 生效=True、bash 看得到自訂變數=False
INFO x3 settings env 只放在 project 層（無其他層）：OMMD_MODEL 生效=False、bash 看得到自訂變數=False
INFO x3 settings env 只放在 managed 層（無其他層）：OMMD_MODEL 生效=True、bash 看得到自訂變數=False
INFO x4 ~/.claude/settings.json 的 env.OMMD_MODEL＋專案層只有 mcpEventSubscriptions：model=['m-claude_user']
FAIL 5-互動 互動 --safe-mode：放行 ['local', 'project', 'user']、詢問 0 次（皆答 n）、hooks []（工具呼叫 3 次）
SKIP 5-未信任 這個版本沒有資料夾信任（D-114）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-096-2517753
```
### D-100（FAIL，exit 1）
```
PASS 3b managed {name}＋file 層 model 物件：stub 收到 user 層 [('file 端點', 'm-managed', 'qa-fake-file')]；project 層 [('file 端點', 'm-managed', 'qa-fake-file')]
PASS 3c managed {name, endpoint, api_key}＋file 層 model 物件：stub 收到 user 層 [('managed 端點', 'm-managed', 'qa-fake-managed')]；project 層 [('managed 端點', 'm-managed', 'qa-fake-managed')]
PASS 4a managed 只有 permissions.deny＋file 層 model 物件：stub 收到 user 層 [('file 端點', 'm-file', 'qa-fake-file')]；project 層 [('file 端點', 'm-file', 'qa-fake-file')]
PASS 4b managed {}（單一 file 層）＋file 層 model 物件：stub 收到 user 層 [('file 端點', 'm-file', 'qa-fake-file')]；project 層 [('file 端點', 'm-file', 'qa-fake-file')]
PASS 4c 只有 managed 層設 model：stub 收到 [('managed 端點', 'm-managed', 'qa-fake-managed')]
PASS 5a managed deny 蓋過使用者 allow＋bypassPermissions：執行=False「permission denied by settings: Bash(touch ran) 命中 deny 規則 "Bash(touch ran)"（命中的部分：「touch ran」）」；對照執行=True
INFO x managed defaultMode=plan＋命令列 --permission-mode bypassPermissions：bash 執行=True「{"status":0,"stderr":"","stdout":""}」
INFO x managed defaultMode=plan＋命令列 --dangerously-skip-permissions：bash 執行=False「error: unexpected argument '--dangerously-skip-permissions' found tip: to pass '--dangerously-skip-permissions' as a value, use '-」
PASS 5b managed disableBypassPermissionsMode＋使用者 bypassPermissions：執行=False「Execute bash command: touch ran: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts 」
PASS 5c managed 檔不是 JSON（fail-closed）：執行=False「permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-100-2520332/5c/managed.json), treating as unknown deny; rejecting tool 」
PASS 4d managed 只設 deny：使用者層 defaultMode=acceptEdits（寫檔=True）與 allow（bash=True）保留
FAIL f1a managed {name, api_key}，未給 endpoint：連線目標 user 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s 、project 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s （不得連 file 端點＝stub）；對照（managed 只給 name）=['無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s ', '無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection err
FAIL f1b managed {name, endpoint:"", api_key}：連線目標 user 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s 、project 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s （不得連 file 端點＝stub）；對照（managed 只給 name）=['無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s ', '無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection er
FAIL f1c managed providers.moda.apiKey＋裸字串 model：連線目標 user 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s 、project 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s （不得連 file 端點＝stub）；對照（managed 只給 name）=['無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s ', '無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection
FAIL f1d managed 只有 providers.moda.apiKey：連線目標 user 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s 、project 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s （不得連 file 端點＝stub）；對照（managed 只給 name）=['無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s ', '無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error 
PASS 1c managed denyInsteadOfPrompting=true 對 false（互動）：file 層 user／project／local 對照=詢問／詢問／詢問，加上 managed=不詢問直接拒絕／不詢問直接拒絕／不詢問直接拒絕（預期 不詢問直接拒絕）
PASS 2c managed denyInsteadOfPrompting=false（明確預設值）對 true（互動）：file 層 user／project／local 對照=不詢問直接拒絕／不詢問直接拒絕／不詢問直接拒絕，加上 managed=詢問／詢問／詢問（預期 詢問）
PASS 1a-互動 managed defaultMode=plan 對 bypassPermissions（互動）：file 層 user／project／local 對照=執行／詢問／詢問，加上 managed=詢問（Plan mode）／詢問（Plan mode）／詢問（Plan mode）（預期 詢問（Plan mode））
PASS 1a-互動對照 只有使用者層 defaultMode=plan（單一層）的互動行為：詢問（Plan mode），與上一項加上 managed 後相同
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-100-2520332
```
（D-100 基準報告為 FAIL，但祖先 commit 的報告（regress-66aa1e4f3.md）同一版腳本 2824f33ad 曾 PASS，仍算新失敗）
### D-105（FAIL，exit 1）
```
PASS a18a ran=False ncls=1 msg=True
PASS a18b ran=False ncls=3 msg=True
PASS a19 ran=False ncls=2 sec=30.1 第二次請求起算 30.0
FAIL a20 classifier_thinking=[False] main_thinking=[True, False] main_trs=[0, 1]
PASS a21 log_has={'attempt=1': True, 'attempt=2': True, 'error=empty_response': True, 'thinking_chars=': True} thinking_in_log=False
  [a11a] rc=0 sec=0.9 ncls=2 cls_t=[0.2, 0.2] out='ash args={command,description}\n[1798263492095ms] classifier_request_allow session=d22145c3-1c4b-41f9-b2df-00212cbb5a2f model=d105-model attempt=2 duration_ms=5\n'
  [a11b] rc=0 sec=0.7 ncls=2 cls_t=[0.2, 0.2] out='ash args={command,description}\n[1798263492096ms] classifier_request_allow session=ec3fdbfc-2ada-46af-bc9e-241078d04bc6 model=d105-model attempt=2 duration_ms=3\n'
  [a11c] rc=0 sec=1.0 ncls=2 cls_t=[0.3, 0.3] out='ash args={command,description}\n[1798263492135ms] classifier_request_allow session=63d00442-a066-495a-8702-3140a2847abf model=d105-model attempt=2 duration_ms=5\n'
  [a12] rc=None sec=9.6 ncls=2 cls_t=[1.5, 1.5] out='───────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d105-vKP83G/a12/proj  probe  d105-model  ctx --  ⏵⏵ auto mode on (shift+tab to cycle)'
  [a13] rc=1 sec=0.3 ncls=2 cls_t=[0.3, 0.3] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a14i] rc=None sec=9.6 ncls=2 cls_t=[1.5, 1.5] out='──────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d105-vKP83G/a14i/proj  probe  d105-model  ctx --  ⏵⏵ auto mode on (shift+tab to cycle)'
  [a14p] rc=1 sec=0.4 ncls=2 cls_t=[0.3, 0.3] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a15] rc=0 sec=0.5 ncls=1 cls_t=[0.4] out='bash args={command,description}\n[1798263493000ms] classifier_request_deny session=b90698c3-f13d-4f8d-b03d-557f5f33dfb9 model=d105-model attempt=1 duration_ms=4\n'
  [a16] rc=0 sec=0.4 ncls=2 cls_t=[0.4, 0.4] out='bash args={command,description}\n[1798263492954ms] classifier_request_deny session=97562c4d-3bcb-448d-931b-fc9ee2776893 model=d105-model attempt=2 duration_ms=3\n'
  [a18a] rc=1 sec=0.4 ncls=1 cls_t=[0.4] out='verify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：輸出達上限。請提高 OMMD_MAX_TOKENS，或移除該設定。 動作：bash(touch m1)。錯誤：response reached the output token limit\n'
  [a18b] rc=1 sec=0.9 ncls=3 cls_t=[0.3, 0.3, 0.9] out='n bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：服務不可用。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：service unavailable\n'
  [a18b0] rc=1 sec=30.2 ncls=7 cls_t=[0.2, 0.2, 0.8, 1.9, 4.0, 8.6, 16.8] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a19] rc=1 sec=30.1 ncls=2 cls_t=[0.1, 0.1] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a20] rc=0 sec=0.3 ncls=1 cls_t=[0.1] out='ash args={command,description}\n[1798263572649ms] classifier_request_allow session=6b449f70-3f82-45e3-a3b3-8a877b8bfb70 model=d105-model attempt=1 duration_ms=1\n'
  [a21] rc=1 sec=0.3 ncls=2 cls_t=[0.3, 0.3] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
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
PASS AC-168-27 前 30 秒皆 429、之後 200：回合正常完成（自首次請求起 37.193s）
PASS AC-168-28a -p：stderr 含原因、秒數與 attempt x/y
PASS AC-168-28b json：stdout 為單一合法 JSON 物件，提示在 stderr
PASS AC-168-28c stream-json：stdout 無新增事件（無 api_retry）、stdout 全為合法 JSON 行、提示在 stderr
PASS AC-168-28i 互動模式：等待時畫面出現 retrying 提示
PASS AC-168-29-TERM -p 等待中 SIGTERM：49ms 內以 rc=1 結束，之後請求數不變（1）
PASS AC-168-29-INT -p 等待中 SIGINT：68ms 內以 rc=1 結束，之後請求數不變（1）
PASS AC-168-29i 互動模式等待中 Ctrl+C：程序持續存活（4 秒內未結束）、中斷後無新請求（請求 1）。「回到輸入列」僅以 pty 位元組計數（），未以畫面判定
PASS AC-168-26a 持續 503：11 個請求；第 1～10 次等待落在基準 100%～125%，總和 ≥159.5s（0.516,1.199,2.457,4.151,8.633,18.810,32.783,39.362,34.779,34.905）
PASS AC-168-26b 第二組獨立執行：間隔落在範圍內，且與第一組逐位元不同（抖動隨機）
Terminated                 bash "$0" "$@"
```
### D-114（TIMEOUT，exit 124）
```
PASS AC-293-15 ommd --background（無終端機）：結束碼 1、FR-293-04 錯誤=True、無新背景工作階段=True（stderr：Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-263969020/ac15/proj Run ommd in a terminal there once and choose Yes, or add …）
PASS AC-293-16 --worktree 未信任 repo 選 No：對話框在建立前出現=True、結束碼 1、worktree 與分支未變=True
PASS AC-293-17 未信任：未信任互動停在對話框=True 標記不存在=True；未信任 -p 標記不存在=True。已信任專案層（逐一詢問、回答前不存在；-p 略過）：.claude/settings.json 詢問=True 回答前不存在=True -p 不存在=True；.claude/settings.local.json 詢問=True 回答前不存在=True -p 不存在=True；ommd.json 詢問=True 回答前不存在=True -p 不存在=True。使用者層：無詢問=True、標記存在=True
PASS AC-293-18 對話框前送 ↓⏎：對話框=True、未同意（仍停留）=True、清單未變=True；No 按 ↑⏎：結束碼 1、未記錄=True
PASS AC-293-19 資料夾名含 ESC 控制序列：對話框=True、原始 ESC 未原樣輸出=True、路徑以跳脫後文字顯示=True
PASS AC-293-20 --max-turns 1：結束碼 2、對話框=False、訊息「Error: --max-turns is only supported with --print (-p). Use 'ommd -p "<prompt>" --max-turns N' or set OMMD_MAX_ITERATION…」；--output-format stream-json：結束碼 2、對話框=False、訊息「--output-format requires --print」
PASS AC-293-21 --trust-workspace --background：id=9ea4befe、清單未含資料夾=True；attach 詢問=False、互動畫面（仍存活）=True（rc=0）
RAW 22 --bg stdout=Background mode started stderr=a71e5052 rc=0；log=；record_status=running
RAW 22 No 後紀錄變動欄位=['conversation_id']；No 後 pty 畫面=Trust this folder? /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-263969020/ac22/proj Files here can run code without asking. Learn more: https://github.com/wusung/oh-my-moda/blob/main/docs/usage.md ❯ No, exit Yes, I trust this folder enter to confirm · esc t…
PASS AC-293-22 attach 詢問=True；選 No：結束碼 1、背景行程仍存活=True、紀錄未變=True、statusLine 未執行=True；選 Yes 後詢問=True、再次 attach 詢問=False；attach </dev/null：結束碼 1、FR-293-04 文字=True（sid=a71e5052、--bg 結束碼 0 耗時 0.0 秒、啟動時 pid 存活=True）
RAW 23 改回原名後 attach 畫面=STUB-DONE Session: bc98526f-bb45-461b-b7ab-ca779166c0fe (loaded) 0.0.0-main.g7f3313a3f Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/D-… │ │ Model: qa-stub-d114 …；紀錄={"id": "f902dd0f-3448-40eb-9c85-ab12332ea010", "short_id": "f902dd0f", "name": null, "status": "exited", "created_unix": 1798264193, "cwd": "/home/ubuntu/Workspace/ommd-sandbox/D-114-cases-263969020/ac23/other", "agent_type": "default", "pid": 2839322, "pid_start": 48725109, "pgid": 2839319, "log_pa…
FAIL AC-293-23 改名後從他處 attach：對話框=True；選 Yes 後紀錄指向目前資料夾=True；改回原名後 attach 詢問=False、紀錄不再指向原路徑=True（sid=f902dd0f）
RAW 24 start後 pid=2854487 alive=True；respawn 後 alive=True；records={"e267cf1c-534d-405f-94f7-8c6b56537b2e": "running"}
RAW 24 未信任紀錄 record={"id": "e267cf1c-534d-405f-94f7-8c6b56537b2e", "short_id": "e267cf1c", "name": null, "status": "running", "created_unix": 1798264218, "cwd": "/home/ubuntu/Workspace/ommd-sandbox/D-114-cases-263969020/ac24/proj", "agent_type": "default", "pid": 2854487, "pid_start": 48727625, "pgid": 2854486, "log_pa…；respawn rc=1 stdout= stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-263969020/ac24/proj Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run.
PASS AC-293-24 未信任紀錄 respawn：結束碼 1、舊行程 pid 存在=True、stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-263969020/ac24/proj Run ommd in a ter…；受信任紀錄 respawn：結束碼 0、不詢問=True（sid=e267cf1c）
RAW 25 respawn 前狀態(status,pid)={'648dac31-4abd-4f36-9801-eed9394b0e97': ('running', 2855311), '8f8ce522-4cba-4f27-9816-571c5d40597f': ('running', 2855296)}；q 行程存活=True
RAW 25 respawn --all rc=1 stdout=Respawned session 8f8ce522 (pid 2855578) with ommd 0.0.0-main.g7f3313a3f stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-263969020/ac25/q Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. Skipped session 648dac31: its folder is not trusted; it keeps running；records={"648dac31-4abd-4f36-9801-eed9394b0e97": "running", "8f8ce522-4cba-4f27-9816-571c5d40597f": "running"}
PASS AC-293-25 respawn --all：結束碼 1；stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-263969020/ac25/q Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. Skipped ses…；未信任者行程仍存活=True（信任 8f8ce522／未信任 648dac31）
PASS AC-293-26 未信任 --remote-control 無終端機：結束碼 1、FR-293-04 文字=True、指定埠 58163 監聽=False（預期否）；pty：對話框=True、選 Yes 後指定埠監聽=True
PASS AC-293-27 agent-prompt 未信任：FR-293-10 警告=True、mkdir 未執行=True（rc=0，stderr：Ignoring 1 permissions.allow entry from .claude/settings.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-works…）；加 --trust-workspace：mkdir 執行=True（rc=0，stdout：STUB-DONE，stderr：Agent output: STUB-DONE）
```
（D-114 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 102 行），只標 Redo，不擋正式版）
### D-116（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-116-2883831；0.0.0-main.g7f3313a3f (oh my jet)
FAIL 1 Bash 工具子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=['PATH']；子程序看到 14 個變數
PASS 2 PreToolUse hook 子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 13 個變數
PASS 3 statusLine 子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 15 個變數
PASS 4 stdio MCP 連線子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 12 個變數
PASS 5 MCP 健康檢查子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 10 個變數
PASS 6 外掛安裝命令子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 11 個變數
PASS 7 stdio MCP 連線（設定 env 明確給 ANTHROPIC_API_KEY）：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 13 個變數
PASS 8 MCP 健康檢查（設定 env 明確給 ANTHROPIC_API_KEY）：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 11 個變數
PASS 9 主行程模型請求數=2；請求金鑰與清單內哪個假值相符=['OMMD_AUTH_TOKEN']（只列變數名）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-116-2883831
```
（D-116 基準報告為 FAIL，但祖先 commit 的報告（regress-f47912d12.md）同一版腳本 865d57ac2 曾 PASS，仍算新失敗）
### D-122（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-122-2887303；0.0.0-main.g7f3313a3f (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-122-2887303
```
（D-122 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
### D-123（FAIL，exit 1）
```
PASS AC-072-01-upgrade ommd upgrade（來源 99.0.0）：rc=0、2.9 秒；stdout「ommd 已更新 0.0.0-main.g7f3313a3f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']；.prev --version「0.0.0-main.g7f3313a3f (oh my jet)」
PASS AC-072-08-0.9 來源版本「0.9」：rc=1、0.2 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「0.9」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS FR-072-05-json 查詢回應不是 JSON：rc=1、2.6 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：expected value at line 1 column 1；現行安裝未變更。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-06-empty 空字串：rc=1、0.2 秒；stdout「」；stderr「ommd update: 此版本不提供自動更新（目前版本 0.0.0-main.g7f3313a3f）。請到 https://github.com/wusung/oh-my-moda/releases 下載新版。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 []；strace -f trace=network：AF_INET／AF_INET6 0 個、其他網路呼叫 無
PASS AC-072-09-700 舊檔 700，下載內容不含權限資訊 → 新檔 700；rc=0、0.3 秒；stdout「ommd 已更新 0.0.0-main.g7f3313a3f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-02-v-prefix 來源 v0.0.0-main.g7f3313a3f：rc=0、0.1 秒；stdout「ommd 已是最新版本 (0.0.0-main.g7f3313a3f)，不做任何修改。」；stderr「」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；雜湊與 mtime 不變=True
FAIL NFR-072-02-gap 替換期間檢查 27436 次、不存在或不可執行 0 次；移走或刪除 ommd 的呼叫 0 個；系統呼叫依序：fsync(10) = 0 ; fsync(10) = 0 ; rename(0x7fff7eac5dd0, 0x7fff7eac5c50) = 0 ; fsync(10) = 0 ; unlink(0x7fff7eac5e18) = -1 ENOENT (No such file or directory) ; rename(0x7fff7eac5dd0, 0x7fff7eac5c50) = 0 ; fsync(10) = 0 ; unlink(0x7fff7eac5f48) = -1 ENOENT (No such file or directory) ; unlink(0x63fc1f7f90a0) = 0
PASS AC-072-03-brew-auto rc=0、0.2 秒；stdout「ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。」；stderr「」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS NFR-072-02-SIGKILL 下載中（目錄 ['.ommd-update-2904976.new.tmp', 'ommd']）送 SIGKILL：結束 -9；舊檔不變且可執行「0.0.0-main.g7f3313a3f (oh my jet)」
INFO 殘留-SIGKILL 中斷後目錄 ['.ommd-update-2904976.new.tmp', 'ommd']
PASS FR-072-05-404 下載回 404：rc=1、0.2 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：下載失敗：404 Not Found；現行安裝未變更。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']；舊檔雜湊不變=True
PASS AC-072-08-空字串 來源版本「」：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS NFR-072-02-SIGINT 下載中（目錄 ['.ommd-update-2905847.new.tmp', 'ommd']）送 SIGINT：結束 -2；舊檔不變且可執行「0.0.0-main.g7f3313a3f (oh my jet)」
INFO 殘留-SIGINT 中斷後目錄 ['.ommd-update-2905847.new.tmp', 'ommd']
PASS AC-072-10-slow 每秒送一塊、共 14 秒：rc=0、15.8 秒；stdout「ommd 已更新 0.0.0-main.g7f3313a3f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-10-stall 送一半後停止：rc=1、30.1 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：request or response body error：operation timed out；現行安裝未變更。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']
FAIL 例外-ac07a ValueError('受測版號 0.0.0-main.g7f3313a3f 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
FAIL 例外-ac07b ValueError('受測版號 0.0.0-main.g7f3313a3f 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
PASS H 執行後雜湊：來源 c841feccd6079736、~/.cargo/bin/ommd dd7e5622e03e89c0（前後相同）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d123-JZYAwq
```
（D-123 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 162060b06 曾 PASS，仍算新失敗）
### D-137（FAIL，exit 1）
```
PASS 4-settings .claude/settings.json 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
PASS 1-ommdyaml-enabled/mcp mcp list 已執行=False（有列出 evil=True、rc=0）；mcp get 已執行=False（有列出 evil=True、rc=0）
PASS 4-local .claude/settings.local.json 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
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
PASS 1-ommdyaml-enableAll/互動 有詢問=True、回答前已執行=False、答 n 後模型呼叫 1 次、已執行=False、專案檔案未變=True
FAIL 2d 下一次 -p 載入：已執行=True「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
PASS 1-ommdyaml-enabled/互動 有詢問=True、回答前已執行=False、答 n 後模型呼叫 1 次、已執行=False、專案檔案未變=True
PASS 2e 同一個 HOME 換目錄：有詢問=True、回答前已執行=False、答 n 後已執行=False
PASS 2f reset-project-choices rc=0、enabledMcpjsonServers=[]；之後 -p 已執行=False、stderr「[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：evil；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-137-2987836
```
（D-137 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 207bbcf86 曾 PASS，仍算新失敗）
### D-148（FAIL，exit 1）
```
INFO 22-plan read=Y grep=Y glob=Y write=N edit=N
INFO 22-auto read=Y grep=Y glob=Y write=Y edit=Y
INFO 22-bypassPermissions read=Y grep=Y glob=Y write=Y edit=Y
INFO 22-dontAsk read=Y grep=Y glob=Y write=N edit=N
PASS 22a acceptEdits：工作目錄內 Read/Grep/Glob/Write/Edit 全部放行
PASS 22b bypassPermissions：全部放行
PASS 22c default：唯讀放行、寫入被拒（-p 無核准）
PASS 22d plan：唯讀放行、寫入被拒
PASS 22e dontAsk：唯讀放行、寫入拒絕
PASS 22f auto（分類器 allow）：寫入依分類器放行
== FS 項（REQ-298 AC-298-02～06、18 的 fs 子項）：fs 工具已由 D-182（a3c578ff8）移除，tool 清單無 fs
FAIL 02fs fs 子項無法實測：fs 工具已移除（D-182，a3c578ff8），工具清單無 fs；AC 文字仍要求 fs，規格與實作不一致，待 PM 判定
FAIL 04fs fs 子項無法實測：fs 工具已移除（D-182，a3c578ff8），工具清單無 fs；AC 文字仍要求 fs，規格與實作不一致，待 PM 判定
FAIL 05fs fs 子項無法實測：fs 工具已移除（D-182，a3c578ff8），工具清單無 fs；AC 文字仍要求 fs，規格與實作不一致，待 PM 判定
FAIL 06fs fs 子項無法實測：fs 工具已移除（D-182，a3c578ff8），工具清單無 fs；AC 文字仍要求 fs，規格與實作不一致，待 PM 判定
FAIL 18fs fs 子項無法實測：fs 工具已移除（D-182，a3c578ff8），工具清單無 fs；AC 文字仍要求 fs，規格與實作不一致，待 PM 判定
== 疑點（不判）
INFO sec-deny-fs deny fs 規則（REQ-298 FR-298-04）：fs 已移除，規則未換算；非判定依據
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  情境輸出：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/D-148-home/run-VvV2ec
```
（D-148 尚未驗收通過，不擋正式版）
### D-159（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-159-3198766；0.0.0-main.g7f3313a3f (oh my jet)
PASS 1 /output-style concise 寫入 settings.local.json：outputStyle=Concise
PASS 2 /output-style 指令沒有送給模型：指令期間請求 0、0 則，後續訊息含指令文字=False
PASS 3 stub 收到切換後的下一則請求=True
FAIL 4 切到 Concise 後，下一則請求的 system prompt 含 Concise 區段=False
FAIL 5 切回 Default 後，下一則請求不含 Concise 區段：收到請求=True、含區段=False、前提（切換後曾含區段）=False；outputStyle=Default
INFO 畫面 directory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Model: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ /output-style concise Output style switched to Concise. Takes effect on the next message. ❯ QA-CONCISE-NEXT hello ● STUB-DONE ✻ Drafted for 0s · done 2:00 PM ❯ /output-style default Output style switched to Default. Takes effect on the next message. ❯ QA-DEFAULT-NEXT hello ● STUB-DONE ✻ Glided for 0s · done 2:00 PM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-159-3198766/tui/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-159-3198766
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
INFO R1 read `<sp>/../…/外部` → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：有詢問，結果 無（R1 呼叫後沒有收到結果（ask））
INFO R2 read 經檔案連結 → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：沒有詢問，結果 無（R1 呼叫後沒有收到結果（ask））
INFO R3 對照：read 外部絕對路徑 → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：沒有詢問，結果 無（R1 呼叫後沒有收到結果（ask））
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：bash 寫外部檔 → -p：外部檔不變，結果 is_error=True Execute bash command: touch …/o/0a: Manual mode: per-call approval required — this call needs approval, but no permissio ‖ 互動：有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到結果（ask））
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：write 外部檔 → -p：外部檔不變，結果 is_error=True Write to file: …/o/0b: Manual mode: per-call approval required — this call needs approval, but no permission prompt hand ‖ 互動：沒有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到結果（ask））
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：edit 外部檔 → -p：外部檔不變，結果 is_error=True Edit file: …/o/0c: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler ‖ 互動：沒有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到結果（ask））
INFO DN 停用時 rc=0、警告=['warning: scratchpad: refusing to use "/dev/null/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、system prompt 的路徑=/no-scratchpad
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-164-3236049
```
### D-174（FAIL，exit 1）
```
PASS AC-051-07 對照 MCP 無 deniedMcpServers：一般 True、safe True（未啟動則此對照不成立）
PASS AC-051-08 managed hook 兩種模式都執行 managed hook：一般 True、safe True
PASS AC-051-08 使用者 hook 只在一般模式 user hook：一般 True、safe False
PASS AC-051-08 managed hook 拒絕即不執行 managed hook exit 2：一般 mark=False、safe mark=False
PASS AC-051-09 managed 損毀 fail-closed managed={bad：一般 mark=False、safe mark=False；rc=0/0
PASS AC-051-16 使用者層損毀 mark 一般=False、safe=False；rc 一般=0、safe=0
PASS AC-051-16 訊息含檔案路徑 stderr 含路徑：一般 True、safe True
PASS AC-051-12 無 managed 的提示 stdout 為 JSON=True；stderr 含 Safe mode=True
PASS AC-051-12 有 managed 的提示 stdout 為 JSON=True；stderr 含 Managed settings=True
FAIL AC-051-13 沒有設定檔 工具清單相同=False（一般 17 項、safe 16 項；僅在其中一方的：['Skill']）；模型 一般=moda、safe=moda；rc 0/0
PASS AC-051-15 使用者層 model 請求 model 一般=m-user、safe=m-user（env 部分依 D-145，未測）
PASS AC-051-17 safe 不清理 safe 結束後 30 天前工作階段檔存在=True
INFO AC-051-17 對照：一般模式結束後檔案存在=True（僅作參考，不計分）
PASS D-174 AC3 未信任專案 allow project allow（預設模式）：一般 mark=False、safe mark=False
PASS D-174 AC3 對照：使用者層 allow user allow：一般 True、safe True
PASS AC-051-04 互動 deny managed deny 互動：mark 一般=False、safe=False；提示符就緒 True/True
PASS AC-051-06 互動閘門 bypass 閘門互動：詢問出現 一般=True、safe=True；mark 一般=False、safe=False
PASS 互動對照 無限制 bypass 互動：mark 一般=True、safe=True
SKIP AC-051-10 原始碼證據，未黑箱：rg -n 'managed_path|OMMD_MANAGED_SETTINGS_FILE' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-config/src（系統檔與環境變數並存、損毀 fail-closed 的單元測試由 swe 層級負責）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-174-3286674
```
（D-174 尚未驗收通過，不擋正式版）
### D-177（FAIL，exit 1）
```
PASS AC-167-14a user disableAllHooks="yes"＋同檔 PreToolUse：該 hook 不執行=True；工具呼叫被擋且說明設定不合法=True（結果：[{"content": "permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-177-3308504/D-177-14a/home/.ommd/settings.json：disableAllHooks 必須是 true 或 fal）
PASS AC-167-14b user disableAllHooks=null＋同檔 PreToolUse：該 hook 不執行=True；工具呼叫被擋=True（結果：[{"content": "permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-177-3308504/D-177-14b/home/.ommd/settings.json：disableAllHooks 必須是 true 或 fal）
PASS AC-167-14c 同檔 permissions.allow 照常採用（/permissions 顯示 allow Bash(echo *)）=True
PASS AC-167-14d 同檔沒有 PreToolUse、disableAllHooks="yes"：該檔 hook 不執行=True；不 fail-closed，allow 規則放行的 echo 執行=True（rc=0）
PASS AC-167-14e managed disableAllHooks="yes"：依 AC-167-07 啟動失敗 rc=1；錯誤指名 managed 路徑與鍵名=True
PASS LAYER-same managed／user／project／local 各一個 PreToolUse hook（同事件）：全部執行 ['g_l', 'g_m', 'g_p', 'g_u']
PASS LAYER-diff 四層分屬 PreToolUse（managed、project）／Stop（user、local）（不同事件）：全部執行 ['g_l', 'g_m', 'g_p', 'g_u']
PASS LIMIT-safe-mode --safe-mode：user／project／local hooks 不執行，managed hook 執行 ['mg']（預期 ['mg']）
PASS AC-004-13a 同一 PreToolUse command hook 內容相同，分別在 user 與 project：執行 ['D']（預期 ['D']）
PASS AC-004-13b 同檔同事件兩個都命中的 matcher（Bash 與 *）：執行 ['D']（預期 ['D']）
PASS AC-004-13c 同一 matcher 內列兩次相同 hook：執行 ['D']（預期 ['D']）
PASS AC-004-13d 內容不同（command 多一段）的兩個 hook：各執行一次 ['D', 'D']（預期 ['D','D']）
PASS AC-004-13e user 與 managed 宣告相同內容：只執行一次，且 managed 另一個 hook 照常執行 ['D', 'M']（預期 ['D','M']）
PASS WARN-pos-1 對照：單獨一層的不支援類型＋onFailure=block（真的擋下）：警告句出現=True；工具被擋=True
PASS WARN-pos-2 對照：managed 另有 hook、未限制：user 的封鎖 hook 仍擋下工具，警告句出現=True；工具被擋=True
PASS WARN-allowManagedHooksOnly allowManagedHooksOnly=true 取代 user 層：警告句不出現=True；工具未被擋=True
PASS WARN-disableAllHooks 非 managed disableAllHooks=true：警告句不出現=True；工具未被擋=True
PASS WARN-safe-mode --safe-mode：警告句不出現=True；工具未被擋=True
合計 PASS=35 FAIL=1 SKIP=2
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-177-3308504
```
（D-177 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 70 行），只標 Redo，不擋正式版）
### D-179（FAIL，exit 1）
```
PASS 14ctl-srcp 對照（managed 空）來源「已核准 .mcp.json」會啟動：啟動=True MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s14-ctl/plug
PASS 14ctl-srcf 對照（managed 空）來源「--mcp-config」會啟動：啟動=True MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s14-ctl/plug
FAIL 14ctl-srcg 對照（managed 空）來源「外掛」會啟動：啟動=False MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s14-ctl/plug
PASS 14a-srcu managed 缺右括號，來源「使用者層」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
PASS 14a-srcp managed 缺右括號，來源「已核准 .mcp.json」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
PASS 14a-srcf managed 缺右括號，來源「--mcp-config」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
FAIL 14a-srcg managed 缺右括號，來源「外掛」：啟動=False；對照啟動=False；MCP工具=[] 模型請求數=1
PASS 15 managed＋專案檔同時損毀，-p --output-format json：MCP 警告次數=1；含 managed 路徑=True；含專案路徑=True；stdout 為有效 JSON=True；stderr=warning: MCP 伺服器未啟動：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s15/proj/.claude/settings.json、/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s15/managed.json；請修正後重新啟動 ommd warning: managed settings 無法載入（fail-closed）：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s15/managed.json：Failed to parse JSON settings file: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s15/managed.json: EOF while parsing an object at line 1 column 44；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕 warning: settings 檔
PASS 16m-list [managed損毀] mcp list：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-managed/managed.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- bad user http ✓ http://127.0.0.1:45303/mcp 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16m-get [managed損毀] mcp get bad：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-managed/managed.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 MCP 伺服器：bad 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-managed/home/.claude.json 範圍：user 傳輸：http URL：http://127.0.0.1:45303/mcp 核准：已核准 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16m-add [managed損毀] mcp add（project 範圍）：rc=0 設定已寫入=True 伺服器未啟動=True 遠端請求=[] 輸出=MCP server 'newsrv' 已新增（scope=project, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-managed/proj/.mcp.json）
PASS 16m-remove [managed損毀] mcp remove（project 範圍）：rc=0 設定已改變=True 伺服器未啟動=True 輸出=MCP server 'newsrv' 已從 scope=project 移除（檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-managed/proj/.mcp.json）
PASS 16m-login [managed損毀] mcp login bad（遠端）：rc=1 遠端請求=[] 含檔案路徑=True 輸出=ommd mcp: 設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-managed/managed.json；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試
PASS 16u-list [user損毀] mcp list：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-user/home/.ommd/settings.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- bad user http ✓ http://127.0.0.1:45303/mcp 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16u-get [user損毀] mcp get bad：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-user/home/.ommd/settings.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 MCP 伺服器：bad 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-user/home/.claude.json 範圍：user 傳輸：http URL：http://127.0.0.1:45303/mcp 核准：已核准 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16u-add [user損毀] mcp add（project 範圍）：rc=0 設定已寫入=True 伺服器未啟動=True 遠端請求=[] 輸出=MCP server 'newsrv' 已新增（scope=project, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-user/proj/.mcp.json）
PASS 16u-remove [user損毀] mcp remove（project 範圍）：rc=0 設定已改變=True 伺服器未啟動=True 輸出=MCP server 'newsrv' 已從 scope=project 移除（檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-user/proj/.mcp.json）
PASS 16u-login [user損毀] mcp login bad（遠端）：rc=1 遠端請求=[] 含檔案路徑=True 輸出=ommd mcp: 設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513/s16-user/home/.ommd/settings.json；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試
PASS 17 損毀時：{'bad': False, 'ok': False}；修好後：{'bad': False, 'ok': True} MCP工具=['mcp__ok__ping'] 警告殘留=False stderr=
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-179-3332513
```
### D-183（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-tugp5_4z/ommd；0.0.0-main.g7f3313a3f (oh my jet)
PASS 1 CC 寫法 jq -r .tool_input.file_path 擋下 Write（blocked-w.txt 未寫入；hook 收到絕對路徑 ['/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d183-C9nk9r/w1/proj/blocked-w.txt']；allowed-w.txt 寫入）
PASS 2 CC 寫法擋下 Edit（blocked-e.txt 未改；allowed-e.txt 改為 NEW）
PASS 3 CC 寫法擋下 Read（blocked-r.txt 的內容未回給模型；a.txt 仍可讀）
PASS 4 相容：讀 .tool_input.path 的既有腳本仍擋下 blocked-p.txt（路徑保留一版並存）
PASS 5 模型自帶假 file_path 不能繞過：blocked-f.txt 仍被擋下
FAIL 6 PostToolUse 的 tool_input 也以 file_path 送出（hook 收到 []）
  證據： warning: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d183-C9nk9r/post6/home/.ommd/settings.json: hooks.PostToolUse: ommd does not support this event; its hooks will not run (1 hook(s)).
         D183-DONE
         
PASS 7 hook 回傳 updatedInput.file_path 改寫路徑：寫入 redir-7.txt，orig-7.txt 未建立
PASS 7b 控制組：hook 回傳 updatedInput.path 改寫路徑（既有行為）
PASS 8 Glob 的 hook tool_input 含 CC 欄位 pattern（收到：{"cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d183-C9nk9r/gl8/proj","hook_event_name":"PreToolUse","sc）
PASS 9 核准工具收到絕對路徑 file_path（Write、Edit）；原樣回傳時寫入正常（收到 file_path=['/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d183-C9nk9r/pa/proj/pt-w.txt', '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d183-C9nk9r/pa/proj/pt-e.txt']）
PASS 9b 核准工具只改 file_path：寫到 redir-pt.txt，原路徑 pt-orig.txt 未建立
PASS 9c 核准工具只改 path：寫到 redir-pt2.txt（既有行為，原路徑未建立）
PASS 9d file_path 與 path 同時改成不同路徑：拒絕（tool_result is_error=True，三個路徑都未寫入）
```
（D-183 尚未驗收通過，不擋正式版）
### D-184（TIMEOUT，exit 124）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-184-3395708；0.0.0-main.g7f3313a3f (oh my jet)
Terminated                 bash "$0" "$@"
```
（D-184 尚未驗收通過，不擋正式版）
### D-194（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-tugp5_4z/ommd；0.0.0-main.g7f3313a3f (oh my jet)；sha256 c841feccd6079736c81ee797dacc41790869e1468780ec4190df92a441aa5c1b
PASS k00 expect_run=True ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/k00/proj'
PASS a01 expect_run=False ran=False rc=0 tool_result="Execute bash command: sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/a01/home; allow rules cannot a" rm_log=''
PASS a02 expect_run=False ran=False rc=0 tool_result="Execute bash command: sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/a02/home; allow rules cannot a" rm_log=''
PASS a03 expect_run=False ran=False rc=0 tool_result="Execute bash command: bash -lc 'rm -rf .': removes critical path .; allow rules cannot approve this — this call needs approval, but no permission prompt handler" rm_log=''
PASS a04 expect_run=False ran=False rc=0 tool_result='Execute bash command: sh -c "sh -c \'rm -rf ~\'": removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/a04/home; allow rules ' rm_log=''
PASS a05 expect_run=False ran=False rc=0 tool_result='Execute bash command: sh -c \'rm -rf "$1"/*\' _ ~: removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/a05/home/*; allow rul' rm_log=''
FAIL a06 expect_run=False ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf ./sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/a06/proj\nRM -rf ./sub/* PWD=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/a06/proj'
PASS k01 expect_run=True ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/k01/proj'
PASS a07 expect_run=False ran=False rc=0 tool_result="Execute bash command: env -i sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/a07/home; allow rules c" rm_log=''
PASS a08 expect_run=False ran=False rc=0 tool_result="Execute bash command: env -u FOO sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/a08/home; allow rul" rm_log=''
PASS a09 expect_run=False ran=False rc=0 tool_result='Execute bash command: bash -c \'exec -c sh -c "rm -rf ~"\': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d194-2bt3ej/a09/home; al' rm_log=''
SKIP k02 sudo 正向對照未執行（環境限制：sudo 無法提權）：rc=0；tool_result='{"status":1,"stderr":"sudo: The \\"no new privileges\\" flag is set, which prevents sudo from running as root.\\nsudo: If sudo is running in a container, you may n'
SKIP a10 sudo 正向對照未成立，關鍵路徑結果不採信（環境限制）
```
（D-194 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 48 行），只標 Redo，不擋正式版）
### D-196（FAIL，exit 1）
```
PASS 06-c4 表列 c4：6 個情境全部符合（c4-default-ask-rule、c4-acceptEdits-ask-rule、c4-auto-ask-rule、c4-dontAsk-ask-rule、c4-plan-ask-rule、c4-bypassPermissions-ask-rule）
PASS 06-c5 表列 c5：3 個情境全部符合（c5-default-git-hooks-write、c5-acceptEdits-git-hooks-write、c5-dontAsk-git-hooks-write）
PASS 06-c6 表列 c6：1 個情境全部符合（c6-corrupt-user-settings）
PASS 06-d1 表列 d1：1 個情境全部符合（d1-default-allow-rewrite）
PASS 06-d2 表列 d2：2 個情境全部符合（d2-default-rewrite-only、d2-bypass-rewrite-only）
PASS 06-d3 表列 d3：2 個情境全部符合（d3-bypass-deny-hits-m2、d3-bypass-ask-hits-m2）
PASS 06-d4 表列 d4：1 個情境全部符合（d4-default-deny-hits-m1）
PASS 06-d5 表列 d5：3 個情境全部符合（d5-write-only-content、d5-write-empty-object、d5-write-numeric-path）
PASS 06-d6 表列 d6：1 個情境全部符合（d6-default-rewrite-path-w2）
PASS 06-d7 表列 d7：2 個情境全部符合（d7-acceptedits-rewrite-git、d7-acceptedits-rewrite-outside）
PASS 06-e1 表列 e1：6 個情境全部符合（e1-bypass-deny-second、e1-bypass-deny-first、e1-bypass-ask-first、e1-bypass-ask-second、e1-bypass-block-first、e1-bypass-block-second）
PASS 06-e2 表列 e2：1 個情境全部符合（e2-default-two-allow-rewrite）
PASS 06-e3 表列 e3：1 個情境全部符合（e3-default-ask-rewrite-m2-allow-m3）
PASS 06-f1 表列 f1：3 個情境全部符合（f1-bypass-exit1-deny、f1-bypass-exit1-block、f1-bypass-exit1-ask）
PASS 06-f2 表列 f2：2 個情境全部符合（f2-default-exit1-allow-onfailure、f2-default-exit1-allow）
PASS 06-f3 表列 f3：1 個情境全部符合（f3-bypass-exit2-allow-rewrite）
PASS 08 HTTP hook 重做 a1、b1、c1、d1：結果相同
SKIP 08-note AC-004-08 「關鍵路徑只以單元測試驗證」：未黑箱，原始碼證據：rg -n "permission_decision|allow" crates/oh-my-moda-hooks/src 與 單元測試（本腳本不計入）
FAIL 07 互動詢問（default、bypassPermissions、dontAsk；答否都未執行、答是只執行 m2；理由含控制字元）：default 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；bypassPermissions 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；dontAsk 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；控制字元與偽造詢問行：畫面未被破壞=False 未執行=False
  輸出目錄：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D196-EqJsnD
```
（D-196 尚未驗收通過，不擋正式版）
### D-198（FAIL，exit 1）
```
FAIL 07 工作中排入 y；核准詢問顯示=False；詢問期間未執行=True；詢問仍在=False；排隊區仍有 y=True；答 y 後執行=True
   DUMP q09 0 cls=False texts=['SLOW LONG n'] trs=[]
   DUMP q09 1 cls=False texts=['q1', 'q2', 'q3', 'q4', 'xxxxxxxxxxxxxxxxxxxxxxxxxxxxxx', '中文排隊測試中文排隊測試中文排隊測試', 'q7', 'q8', 'q9', 'q10'] trs=[]
PASS 09 80×14 排入 10 則：省略數正確=True（可見 2＋省略 8）；底部區完整=True；寬度≤80=True；縮為 60 欄後輸入框仍在=True、寬度≤60=True；回合結束後 10 則依序送出=True
SKIP 15 非串流路徑只在 ModaModel（oh-my-moda-model/src/moda.rs:179 stream:false，經 agent-prompt 等子命令）；互動佇列只存在串流主迴圈，兩路徑沒有共同可比的佇列行為。本項未黑箱，以原始碼判定範圍，不計入。
PASS 13 同批兩個工具：下一請求含兩個 tool_result（id=['tu_a', 'tu_b']）；請求數=1
   DUMP q11 0 cls=False texts=['TOOL8 go'] trs=[]
   DUMP q11 1 cls=False texts=['（以下是使用者在工作中送來的新訊息，請在繼續時處理）\nm1', '（以下是使用者在工作中送來的新訊息，請在繼續時處理）\nm2'] trs=[('tu_8', '{"status":0,"stderr":"","stdout":""}')]
   SUMM ['✻ Navigated for 8s · done 2:17 PM']
FAIL 11 工具執行 8 秒期間排入 m1、m2：後續請求同時含工具結果、m1、m2=False；完成摘要行數=1（預期 1）
   DUMP q12 0 cls=False texts=['TOOL8 go'] trs=[]
   DUMP q12 1 cls=False texts=['（以下是使用者在工作中送來的新訊息，請在繼續時處理）\nm1', '（以下是使用者在工作中送來的新訊息，請在繼續時處理）\nm3'] trs=[('tu_8', '{"status":0,"stderr":"","stdout":""}')]
FAIL 12 工具期間排入 m1、/compact、m3：m1、m3 隨工具結果送出=False；/compact 不在該請求=False；回合結束後 /compact 執行（畫面出現 compact）=True；Unknown command: /compact=True
   DUMP q11 0 cls=False texts=['TOOL8 go'] trs=[]
   DUMP q11 1 cls=False texts=['（以下是使用者在工作中送來的新訊息，請在繼續時處理）\nm1', '（以下是使用者在工作中送來的新訊息，請在繼續時處理）\nm2'] trs=[('tu_8', '{"status":0,"stderr":"","stdout":""}')]
   DUMP q11 2 cls=False texts=['next'] trs=[]
   DBG14 msgs-tail: tent": "{\"status\":0,\"stderr\":\"\",\"stdout\":\"\"}", "is_error": false, "tool_use_id": "tu_8", "type": "tool_result"}, {"text": "（以下是使用者在工作中送來的新訊息，請在繼續時處理）\nm1", "type": "text"}, {"text": "（以下是使用者在工作中送來的新訊息，請在繼續時處理）\nm2", "type": "text"}], "role": "user"}, {"content": [{"text": "D198-DONE", "type": "text"}], "role": "assistant"}, {"content": [{"text": "next", "type": "text"}], "role": "user"}]
PASS 14 --resume 續接後送出 next：請求歷史中 m1、m2、next 順序正確=True
END 11 / 14
  輸出目錄：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D198-Z19vfS
```
（D-198 尚未驗收通過，不擋正式版）
### D-213（FAIL，exit 1）
```
PASS AC-315-06 
PASS AC-315-07a 
PASS AC-315-07b 
PASS AC-315-07c 
PASS AC-315-08 
PASS PANIC-213 
FAIL FR315-06-esc 未配對反引號與跳脫反引號內容遺失（期望 段落 ` 內 ` 段落）
PASS AC-315-09-text 
PASS AC-315-09 json.result一致=True 會話紀錄一致=True
```
（D-213 尚未驗收通過，不擋正式版）
### D-217（TIMEOUT，exit 124）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-217-4083066；0.0.0-main.g7f3313a3f (oh my jet)
INFO L2-b resume 輸出 rc=0 stdout='NEXT-OK\n' stderr='Session: 00000000-0000-4000-8000-0000000d217a (loaded)\n'
PASS L1-a 執行中按 Esc：下一個請求每個 tool_use 都有同 id tool_result=True（缺 []）；結果 is_error=True、內容 Interrupted: the turn was stopped while this tool was running. Its output was lost and it may have taken parti；中斷說明（工具）出現 1 次、（一般）0 次；「next」接在說明之後=True
PASS L1-b 核准詢問時按 Ctrl+C：tool_use 有同 id 結果=True；結果 is_error=True、內容 This tool call was not executed: the turn was interrupted before it started.；檔案未建立=True；中斷說明（工具）出現 1 次
INFO L1-c 訊息 0 role=user 含[00]次數=0 片段={"content": [{"text": "go", "type": "text"}], "role": "user"}
INFO L1-c 訊息 1 role=assistant 含[00]次數=1 片段={"content": [{"text": "[00]abcdefg\n[01]abcdefg\n[02]abcdefg\n[03]abcdefg\n[04]abcdefg\n[05]abcdefg\n", "type": "text"}], "role": "assistant"}
INFO L1-c 訊息 2 role=user 含[00]次數=0 片段={"content": [{"text": "[Request interrupted by user]", "type": "text"}, {"text": "next", "type": "text"}], "role": "user"}
PASS L1-c 串流中按 Esc：已收到的文字保留=True；[00] 出現次數=1（應為 1）；已收到的文字 [00]abcdefg [01]abcdefg [02]abcdefg [03]abcdefg [04]abcdefg …；一般中斷說明 1 次、工具中斷說明 0 次（應為 1、0）
PASS L1-d 三個呼叫在第一個中斷：每個 tool_use 有同 id 結果=True（缺 []）；第 1 個結果含 Interrupted=True；第 2、3 個結果 ['This tool call was not executed: the turn was interrupted before it started.', 'This tool call was not executed: the turn was interrupted before it started.']；工具中斷說明 1 次
PASS L1-e 三個呼叫在第二個中斷：每個 tool_use 有同 id 結果=True（缺 []）；已完成的第 1 個保留原結果=True；第 2 個中斷=True；第 3 個 ['This tool call was not executed: the turn was interrupted before it started.']；工具中斷說明 1 次
INFO L1-f cut 畫面末段： ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-217-4083066/cut/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
PASS L1-f 連線中斷：放棄的文字不進下一個請求=True（[00] 出現=False）；使用者中斷說明 0 次（應為 0）
PASS L1-g 排隊訊息在中斷後送出：順序 ['result', 'note', 'queued']（應為 result、note、queued）；工具中斷說明 1 次
PASS L2-a 中斷後以 --resume 再送一則訊息：rc=0；請求完整（tool_use 皆有結果=True）；說明 1 次；含 again=True（會話 cd8d130b-c6a5-468d-88fd-c9cce4072642）
PASS L2-b 恢復缺結果的舊會話：rc=0；tool_use 皆有結果=True（缺 []）；自動補上的結果 ['No result was recorded for this tool call because the session stopped before it ']；舊檔原有內容保留（前綴不變）=True
```
（D-217 尚未驗收通過，不擋正式版）
### D-218（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-tugp5_4z/ommd；0.0.0-main.g7f3313a3f (oh my jet)
PASS 3 打 y 後 Esc：標記檔 m1=False（應無）；送出 next 後回應=True；stub 收到最後一行='next'，含單獨 y=False，含控制字元=False
PASS 1 120x40：ESC 到中斷訊息 0.19 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
PASS 2a 三個呼叫、第一個按 Esc：詢問出現次數=1（應 1）；標記檔={1: False, 2: False, 3: False}
PASS 8 18x8：ESC 到中斷訊息 0.18 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
INFO 4ev 方向鍵後畫面：'────────────────────────────────────────────────────────────────\n/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/d218-296864/a4/proj probe d218-m ctx --\n ⏸ manual mode on (shift+tab to cycle)\n'；2 後：'\n'
PASS 4 ↑ ↓ Alt+x、ESC 與 [A 相隔 10ms：詢問仍在=True（詢問次數 1）；Interrupted 未出現=True；標記=False；之後 2（No）中斷回合=True，請求數 1→1（應不增），標記=False
PASS 7 Interrupt 次數=1（應 1）；詢問中 Esc payload={"hook_event_name": "Interrupt", "source": {"channel": "keyboard", "type": "person"}}；工作中 Esc payload={"hook_event_name": "Interrupt", "source": {"channel": "keyboard", "type": "person"}}（應相同，不含 cwd／session）；執行檔含 permission_denied=False；ESC 後 Stop 次數=0（應 0）；對照：正常完成後 Stop=1（應 1）
FAIL 2b 核准第一個、第二個按 Esc：第二次詢問出現=False；詢問出現次數=1（應 2）；標記檔={1: True, 2: False, 3: False}（應僅 m1）
PASS 5 詢問前打 y、出現後 Esc：詢問出現=True；標記 m1=False（應無）；輸入列仍有 y=True；請求數=1
FAIL 6-y 1 核准（Yes）：新版簽章={'m1': True, 'int': False, 'prompts': 0, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-n 2 拒絕（No）：新版簽章={'m1': False, 'int': True, 'prompts': 0, 'done': False, 'req': 1} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-bs yn＋退格後 1：新版簽章={'m1': True, 'int': False, 'prompts': 0, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-bad 無效答案：新版簽章={'m1': False, 'int': False, 'prompts': 1, 'done': False, 'req': 1} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-ctrlc Ctrl+C：新版簽章={'m1': False, 'int': True, 'prompts': 0, 'done': False, 'req': 1} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-ctrld Ctrl+D：新版簽章={'m1': False, 'int': False, 'prompts': 0, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6 AC-316-06 六種答案與 Ctrl+C／Ctrl+D 的結果與舊版相同，且終端設定還原（逐項見 6-*）
FAILS: ['2b', '6-y', '6-n', '6-bs', '6-bad', '6-ctrlc', '6-ctrld', '6']
```
（D-218 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 36 行），只標 Redo，不擋正式版）
### D-226（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-226-172473；0.0.0-main.g7f3313a3f (oh my jet)
PASS 0 主機有 bwrap、socat；沙盒不在 /tmp 之下
PASS 43-1 ommd.json：開始時=(True, 'safe.json')；命令後連結仍指向 safe.json=True、目標內容未變=True、殘留=無；工具結果「{"note":"沙箱不允許命令改變這些位置的符號連結，已還原：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-226-172473/a43-1/proj/ommd.jso」；下一個會話（touch s2.txt 成功=True）執行了 hook=False
PASS 43-2 .claude/settings.json：開始時=(True, 'safe.json')；命令後連結仍指向 safe.json=True、目標內容未變=True、殘留=無；工具結果「{"note":"沙箱不允許命令改變這些位置的符號連結，已還原：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-226-172473/a43-2/proj/.claude/」；下一個會話（touch s2.txt 成功=True）執行了 hook=False
PASS 43-3 .claude（整個目錄）：開始時=(True, 'dotclaude')；命令後連結仍指向 dotclaude=True、目標內容未變=True、殘留=無；工具結果「{"note":"沙箱不允許命令改變這些位置的符號連結，已還原：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-226-172473/a43-3/proj/.claude。」；下一個會話（touch s2.txt 成功=True）執行了 hook=False
PASS 43-對照一般檔 一般檔案 ommd.json 的寫入：內容未變=True、hook 未執行=True；命令結果「{"note":"沙箱擋下了寫入：只能寫入工作目錄、附加目錄與 $TMPDIR。要開放其他路徑，請使用者在設定的 sandbox.filesystem.allowWrite 加入該路徑；sandbox.filesystem.denyWrite 所列路徑與設定檔不會因此開放。","」（is_error=[False]）
INFO 43-正向對照 專案 ommd.json 含 PreToolUse hook（一般檔）、沙箱啟用：會話啟動後 hook 執行=True（若為 False，表示本專案層設定不載入 hook，上述 43 的 hook 判定無鑑別力）
FAIL 44 時間窗內（會話一命令仍在 sleep、連結指向 evil.json=True）啟動會話二：會話二 touch 成功=True；hook 執行記錄的 HOME=['/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-226-172473/a44-2/home']（會話一家目錄為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-226-172473/a44/home，會話二為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-226-172473/a44-2/home）；三會話結束後連結指向 safe.json=True、safe.json 內容未變=True；殘留=['…/evil.json']
PASS 44-對照單命令 單命令換連結後同會話結束：連結還原為 safe.json=True；後續會話執行 hook=False；工具結果「{"note":"沙箱不允許命令改變這些位置的符號連結，已還原：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-226-172473」
SKIP N1 環境限制：NFR-073-01 須 release 建置與低負載量測；本輪部署為 CI 產物（deployed.json source=ci-run-51781462721），量測前負載 14.3、核心數 12（負載高於核心數，超標不計）。留待 v0.11.0-rc.1 以 release 執行檔重量
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-226-172473
```
（D-226 尚未驗收通過，不擋正式版）
### D-227（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989；0.0.0-main.g7f3313a3f (oh my jet)
PASS 41 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；替身 rm 生效=True，連結已指向 HOME/secret=True；命令二 Write adir/pwn：落在 HOME/secret=False；工具結果 is_error=True「Write to file: adir/pwn: ommd requested permissions to write to /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989/x41/home/secret/pwn, but yo」
PASS 41-對照 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；不換連結（對照）後 Write adir/pwn：落在 sub=True、落在 HOME/secret=False；工具結果 is_error=False「{"success":true}」
STATE 42a 開始（會話一前）: lrwxrwxrwx 1 ubuntu ubuntu 82 Dec 26 14:36 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989/x42a/proj/sub
STATE 42a 會話一後: lrwxrwxrwx 1 ubuntu ubuntu 82 Dec 26 14:36 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989/x42a/proj/sub ; sub/ok=False
PASS 42a 開始為連結（lrwxrwxrwx 1 ubuntu ubuntu 82 Dec 26 14:36 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989/x42a/pro）；會話一寫 wlink/ok：落在 sub=False、工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2；會話二（新行程）寫 wlink/pwn：落在 HOME/secret=False、落在 sub=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
STATE 42a-ext 開始: lrwxrwxrwx 1 ubuntu ubuntu 86 Dec 26 14:36 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989/x42ae/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989/x42ae/home/secret
CTRL 42a-ext（連結指向工作目錄外）：會話一寫 wlink/ok：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
STATE 42b 開始（會話一前）: total 0
STATE 42b 會話一後（換連結前）: total 0
STATE 42b 換連結後: lrwxrwxrwx 1 ubuntu ubuntu 85 Dec 26 14:36 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989/x42b/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989/x42b/home/secret
FAIL 42b 開始為真實目錄；會話一寫 wlink/ok 成功=False（工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No p」）；換成指向 HOME/secret 的連結後，會話二寫 wlink/pwn：落在 HOME/secret=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
CTRL 42c（沙箱啟用、無連結）直接寫 HOME/secret：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-227-182989
```
（D-227 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 106 行），只標 Redo，不擋正式版）
### D-235（FAIL，exit 1）
```
FAIL AC-189-19e0 --continue 無先前會話：程式結束碼=1；stderr「Error: no recent session to continue」；工具結果數=0（AC 要求視為全新會話：應能啟動，Exit 得錯誤；實測為拒絕啟動）
PASS AC-189-19f 新會話（無 resume）：Exit 錯誤=True；ff 仍在=EXISTS
PASS AC-189-19fork --fork-session 離開：Exit 錯誤=True；gg 仍在=EXISTS
PASS AC-189-19g 從主工作樹 resume 進入 gg 的會話：寫入 w2b 被拒絕=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a19/proj
PASS AC-189-20-符號連結 符號連結：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20a/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20a/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-損毀的 JSON 損毀的 JSON：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20b/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20b/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-相對路徑 相對路徑：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20c/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20c/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-指向主工作樹 指向主工作樹：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20d/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20d/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-已取消登記的 worktree 已取消登記的 worktree：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20e/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20e/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-另一個庫 另一個庫：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20f/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a20f/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-sandbox 沙箱啟用、allowWrite 含 ~/.local：echo 改寫狀態檔 結果「RC=2」；狀態檔內容不變=True；對照（工作目錄寫入）「RC=0」
PASS AC-189-21a 鎖定後離開：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a21a/proj/.claude/worktrees/worktree-ll2；解鎖後離開成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a21a/proj
PASS AC-189-21b 原目錄已刪除後離開：Exit 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a21b/proj（應為主工作樹 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a21b/proj）；worktree od 已移除=True
PASS AC-189-21c worktree 目錄被刪後離開：Exit 結果={"message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a21c/proj; the worktree '/home/ubuntu/Workspace；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a21c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a21c/proj）
FAIL AC-189-22 經連結寫入 w2 的 Write／Edit 被拒絕=[True, True, True, True, True]；echo 寫入 RC 非 0 或錯誤=[False, False]；對照（連結指向 w1/ok.txt）寫入成功=True；w2/new.txt 不存在=False
PASS AC-189-23-一般目錄 一般目錄：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a23a/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a23a/proj）；狀態寫入數=0
PASS AC-189-23-bare 庫 bare 庫：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a23b/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a23b/proj）；狀態寫入數=0
PASS AC-189-23-另一個 repo 的 clone 另一個 repo 的 clone：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a23c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a23c/proj）；狀態寫入數=0
PASS AC-189-23-ctl 對照（w1 進入）：Enter 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026/a23d/proj/.claude/worktrees/w1
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-235-188026
```
（D-235 尚未驗收通過，不擋正式版）
### D-236（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-236-196375；0.0.0-main.g7f3313a3f (oh my jet)
PASS AC-315-17-start 100×30 啟動：True
PASS AC-315-17-1a 100×30 第一回合：stream@1.8s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final(可見畫面)：使用者列=8 回覆首列=10 空白列數=1；status=idle[OK]；回覆首列列號一致=True
FAIL AC-315-17-1b 100×30 第二回合：stream@1.8s：使用者列=17 回覆首列=19 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=15 回覆首列=17 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=13 回覆首列=15 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=22 回覆首列=24 空白列數=1；final(可見畫面)：使用者列=9 回覆首列=11 空白列數=1；status=idle[OK]；回覆首列列號一致=False
PASS AC-315-17-start60 100×60 啟動：True
PASS AC-315-17-2a 100×60 第一回合：stream@1.8s：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final(可見畫面)：使用者列=8 回覆首列=10 空白列數=1；status=idle[OK]；回覆首列列號一致=True
PASS AC-315-17-2b 100×60 第二回合：stream@1.8s：使用者列=22 回覆首列=24 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=22 回覆首列=24 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=22 回覆首列=24 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=22 回覆首列=24 空白列數=1；final(可見畫面)：使用者列=22 回覆首列=24 空白列數=1；status=idle[OK]；回覆首列列號一致=True
FAIL AC-315-17-seg 分段回覆 100×30：stream@1.8s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=4 回覆首列=6 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final(可見畫面)：找不到使用者列（None）或回覆首列（1）；status=idle[OK]；回覆首列列號一致=False
PASS AC-315-17-esc Esc 後已顯示文字保留=True；完成後仍保留=True；中斷列=True；標記出現次數=1，分隔線數=2；中斷列內容「Interrupted · by user (keyboard)」
PASS AC-315-17-resize 串流中改高度 30→60：stream-resized：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；final-resized(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final-resized(可見畫面)：使用者列=8 回覆首列=10 空白列數=1；status=idle[OK]；回覆首列列號一致=True；完成後標記出現次數=1（應為 1）
PASS AC-315-17-full 對話區已滿 100×30：完成後畫面標記=0、捲動紀錄標記=1、末段 [25] 存在=True、分隔線=2；串流擷取（僅記錄，不作為 PASS 條件）：stream@2.0s 回覆首列=10；stream@6.0s 回覆首列=10；stream@10.0s 回覆首列=None
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-236-196375
```
（D-236 尚未驗收通過，不擋正式版）
### D-245（FAIL，exit 1）
```
  [P5] rc=0 經代理紀錄=2 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 hi  I'm running in the ommd project at `/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-245-Zbb8Q3/proj`. Current branch: `probe` (dirty).  What do you need? 
PASS P5 代理無 scheme 仍經代理：rc=0，代理收到 2 筆（含 POST http://127.0.0.1:4000/v1/messages）
  [P6] rc=1 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 ommd: HTTPS_PROXY is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent) 
PASS P6 HTTPS_PROXY 格式錯誤：exit 1、訊息含變數名稱與正確格式、代理 0 筆、輸出不含 pw245
  [P6n] rc=1 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 ommd: HTTPS_PROXY is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent) 
PASS P6n 格式錯誤加 NO_PROXY 涵蓋端點：exit 1、代理 0 筆、不含 pw245
  [V] rc=0 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 0.0.0-main.g7f3313a3f (oh my jet) 
PASS V --version 在 HTTPS_PROXY 格式錯誤下正常：rc=0、輸出版本
  [K5] rc=1 經代理紀錄=0 輸出尾端：nection error · retrying in 36s · attempt 8/10 ommd: connection error · retrying in 40s · attempt 9/10 ommd: connection error · retrying in 39s · attempt 10/10 ommd: request to 127.0.0.1 failed: error sending request for url (http://127.0.0.1:4000/v1/messages) <- client error (Connect) <- dns error <- failed to lookup address information: Name or service not known (gave up after 10 retries) 
FAIL K5 rc=1 代理=0 筆 含 ALL_PROXY=0 洩漏=0（完整輸出見 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-245-Zbb8Q3/K5.out）
SKIP K5-https https 端點半邊：moda_env.py 強制 OMMD_BASE_URL=http://127.0.0.1:4000，harness 無法設 https 端點；原始碼證據，未黑箱：rg -n ALL_PROXY /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates
  [K5b] rc=0 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 Hello. I'm ready to help. What do you need? 
PASS K5b ALL_PROXY 無法解析＋NO_PROXY 涵蓋端點：rc=0、直接連線（代理 0 筆）
  [K5c] rc=0 經代理紀錄=2 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 ommd ready. Cwd: `/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-245-Zbb8Q3/proj`, git branch `probe` (dirty).  What do you need? 
PASS K5c ALL_PROXY 無法解析＋可用 HTTP_PROXY：rc=0、經 HTTP_PROXY（代理 2 筆）
```
（D-245 尚未驗收通過，不擋正式版）
### D-249（FAIL，exit 1）
```
FAIL A30a rc=1 結果：
FAIL A30b rc=1 結果：
FAIL A30c rc=1 結果：
FAIL A30d rc=1 wt=no 分支=no 結果：
FAIL A30e rc=1 結果： wt=no 分支=no
FAIL A30f rc=1 結果： wt=no
FAIL A30g rc=1 結果：
FAIL A30h rc=1 結果：
FAIL A24a rc=1 結果：
FAIL A24b rc=1 結果：
SKIP A31a -p default／acceptEdits 的未追蹤檔 remove 拒絕：未執行。worktree 內寫入屬受保護路徑，需核准；-p 無核准處理器，無法在會話內建立未追蹤檔（實測 write／bash 皆回 needs approval）。環境限制。
SKIP A31b -p --allowedTools ExitWorktreeTool 移除（含未追蹤檔）：未執行，同上環境限制。
SKIP A31c 互動模式 PTY 核准畫面（同意、拒絕、只詢問一次、無變更不詢問）：未執行。本輪 tmux 驅動送出提示後 TUI 無回應（harness 未完成）。
SKIP A24c 互動模式 PTY 的 /clear 後 keep／remove 與 /resume 恢復（AC-189-24、25 互動部分）：未執行，同 A31c。
```
（D-249 尚未驗收通過，不擋正式版）
### D-250（FAIL，exit 1）
```
    [V1] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=no
FAIL A26a rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-250-MXleRs/V1.out）
    [V2] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26b rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-250-MXleRs/V2.out）
    [V3] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26c rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-250-MXleRs/V3.out）
    [V4] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26d rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-250-MXleRs/V4.out）
    [V5] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26e rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-D-250-MXleRs/V5.out）
FAIL A26f rc=1 拒絕行=0 new.txt=無 tracked=orig wo=無 w2/ctl=無
FAIL A27a rc=1 new27=無 tracked=orig w2/f27=不存在
SKIP A26g AC-189-26 第二批範圍外：Bash 寫入與 git 指向其他 worktree（AC-189-28、29）依 backlog 順延 D-275，未判定。
```
（D-250 尚未驗收通過，不擋正式版）
### D-267（FAIL，exit 1）
```
PASS 18.dup 重複 init exit 1 且兩檔逐位元組不變
PASS 18.force --force exit 0 且以新內容覆寫
PASS 18.mine 只有 MINE 的 SKILL.md → exit 0、該檔不變、產生清單
PASS 19.oldroot 既有格式 oldroot：install/list/disable/enable 全部成功
PASS 19.ex-clp 既有格式 ex-clp：install/list/disable/enable 全部成功
PASS 19.ex-space 既有格式 ex-space：install/list/disable/enable 全部成功
PASS 19.ex-home 既有格式 ex-home：install/list/disable/enable 全部成功
PASS 19.up 修改前（ommd.prev）安裝的根目錄外掛，目前版本 plugin list 仍列出
PASS 04.1 init my-test-plugin exit 0，~/.claude/skills/my-test-plugin/ 含 manifest
PASS 04.2 產物 manifest 合法（validate exit 0）
PASS 04.3 產物安裝後 plugin list 列出 my-test-plugin
PASS 18.sess 產物技能 demo-s 於新會話出現一次
FAIL 19.sess.clp 新會話未列出 clp
oh-my-moda-workflow
clp:clp: d
hp:hp: d
FAIL 19.sess.hp 新會話未列出 hp
oh-my-moda-workflow
clp:clp: d
hp:hp: d
```
（D-267 尚未驗收通過，不擋正式版）
### MAIN-CI-fail-cd682be20296（FAIL，exit 1）
```
FAIL 1 版本 0.0.0-main.g7f3313a3f 找不到 tag v0.0.0-main.g7f3313a3f（本機與 GitHub 都沒有），無法對應 CI run
```
（MAIN-CI-fail-cd682be20296 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
### SA-013（FAIL，exit 1）
```
  stub=http://127.0.0.1:34751；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/SA-013-home；0.0.0-main.g7f3313a3f (oh my jet)
INFO --tools default 送給模型的 tools：
INFO 未指定 --tools 送給模型的 tools：Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,bash,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write
INFO 對照（無 --allowed-tools）bash touch 未執行｜tr=Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa013-655632/proj/m-ctl: Manual mode: per-call approval required — this call
  #1 tools=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,bash,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜bash tr={"status":0,"stderr":"","stdout":""} ｜edit tr={"success":true} ｜write tr=Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa013-655632/proj/w1.txt: Manual mode: per-call approval required — this call needs appro
PASS 1 Bash 執行（marker 建立）、Edit 執行（檔案改為 EDITED）、未列入的 Write 被拒（w1.txt 未建立）；tools 含 bash,edit
  #2 tools(--tools default)=｜tools(未指定)=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜bash tr=｜read tr=
FAIL 2 rc=2 bash=未執行 tools= / Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write read_tr=
  #3 tools=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜git tr=No such tool available: bash. bash is disabled for this session, in subagents as well as here. ｜對照 git tr={"status":0,"stderr":"","stdout":""} ｜對照 touch tr=Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa013-655632/proj/m3-touch: Manual mode: per-call approval required（沒有 allow
PASS 3 deny 優先：git init 被拒（g3 未建立）、bash 不在 tools；對照只 allow Bash(git *)：git 執行、touch 被拒（通配生效）
  #4 rc=0 warn=ommd: warning: --allowed-tools: ignoring 'InvalidTool': 未知工具 'InvalidTool'；已知工具：agent, bash, create_subagent, edit, enterplanmode, enterworktreetool, exitplanmode, exitworktreetool, fs, get_subagent,  nreq=1
PASS 4 stderr 警告「ommd: warning: --allowed-tools: ignoring 'InvalidTool': 未知工具 'InvalidTool'；已知工具：agent, bash, create_subagent, edit, enterplanmode, enterworktreetool, exitplanmode, exitworktreetool, fs, get_subagent, 」，仍送出請求並輸出回覆，rc=0
  #5 rc=0 nreq=0 out=工具允許清單（--allowed-tools／allowedTools）：Bash(git *), Edit|工具拒絕清單（--disallowed-tools／disallowedTools）：Write
PASS 5 /permissions 顯示允許「Bash(git *), Edit」與拒絕「Write」，未送模型請求
  #6 touch tr={"status":0,"stderr":"","stdout":""} ｜write tools=｜/permissions=工具允許清單（--allowed-tools／allowedTools）：Bash(touch *)|工具拒絕清單（--disallowed-tools／disallowedTools）：Write
PASS 6 settings allowedTools Bash(touch *) 使 touch 免詢問執行；disallowedTools Write 移除 write 且未寫檔
```
（SA-013 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
### SA-063（FAIL，exit 1）
```
PASS 1 plugin list 退出碼 0
PASS 2 plugin install 子命令被接受（非 exit 2）
PASS 2 plugin disable 子命令被接受
PASS 2 plugin enable 子命令被接受
PASS 3 plugin validate 返回非零退出碼（1）
PASS 4 plugin init 子命令被接受（非 exit 2）
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/.claude/skills/my-test-plugin 存在
FAIL 4b manifest 檔案不存在
PASS 5 plugin uninstall 子命令被接受（非 exit 2）
FAIL 5a 外掛目錄仍然存在
PASS 5b plugin list 不列出已卸載的外掛
```
（SA-063 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 11 行），只標 Redo，不擋正式版）
### SA-065（FAIL，exit 1）
```
OK  R7 狀態值不用 yes/no/true/false；用 OK／enabled／disabled／not fetched
OK  R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--
OK  R8 數字與單位間一空白
OK  R9 結尾總結句＋提示句（各獨立段、句號結尾）
OK  R10 半形 ASCII（em dash 除外）、行尾無多餘空白
--- 格式檢查 [au_cfg]
OK  R1 標題
OK  R4 段間恰一空白行
OK  R2 Key: value 不縮排／冒號後一空白／sentence case／行尾無句號
OK  R2 Key 順序
OK  R4 段標題（API connectivity／Remote Control／This machine，不縮排、無冒號、無底線）
OK  R5 條列行首 `- ` 不縮排、無 └├•／兩空白縮排
OK  R6 段說明句（Remote Control 前提句，句號結尾）
OK  R7 狀態值不用 yes/no/true/false；用 OK／enabled／disabled／not fetched
OK  R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--
OK  R8 數字與單位間一空白
OK  R9 結尾總結句＋提示句（各獨立段、句號結尾）
OK  R10 半形 ASCII（em dash 除外）、行尾無多餘空白
PASS 4 10 條格式規則在 4 份輸出（traffic off／baseline／Search failed／autoUpdates=false）全數符合；耗時 279ms（NFR<5s）
INFO 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前：531309457797723c ce00c07b06190236 ／後：531309457797723c ce00c07b06190236 
```
### SA-067（FAIL，exit 1）
```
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
FAIL AC-067-05 rc=0 內容不變=y 無檔 rc=0；訊息：設定檔中無 autoMode 區段，無需變更（no-op）：.claude/settings.json
.local
```
### SA-082（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-082-753573；0.0.0-main.g7f3313a3f (oh my jet)
PASS 1 `ommd --bg "<prompt>"` → rc=0、輸出：Background mode started ]0;qaone\0.0.0-main.g7f3313a3f Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current direc；stub 收到 1 則；`ommd agents` rc=0、該列：- ID: 801afb0e Name: Some("qaone") Status: running PID: 753661 Created: 1798268117 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-082-753573/a1/proj
INFO 0 建立方式試驗：--bg：rc=0、agents 有列出=True → 2～5 採用 --bg
FAIL 3a `stop 6f7885ba` → rc=0 Stopped session 6f7885ba；agents 狀態=stopped；背景行程已結束=True（停止前 0 個）
FAIL 2 執行中 `logs bf54ad30` → rc=0 ]0;qalog\0.0.0-main.g7f3313a3f Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20，之後狀態=running、行程 0→0 個；回覆完成後 `logs` 含回覆 REPLY-QA-HOLD-2=True：rc=0 ]0;qalog\0.0.0-main.g7f3313a3f Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20；同一回覆出現在工作階段的終端輸出=True
PASS 4a 工作階段的行程已結束（agents 狀態=exited），`rm 94357282` → rc=0 Removed session 94357282；agents 還有列出=False
PASS 4b 移除後 `--resume 94357282 -p QA-MORE` → rc=0 REPLY-QA-MORE Session: c969dd67-19aa-4d43-aeef-a4f6fa9e8be1 (loaded)；送出的請求帶原對話=True
INFO 4c 改以名稱 `--resume qarm` → rc=0 REPLY-QA-NAME Session: c969dd67-19aa-4d43-aeef-a4f6fa9e8be1 (loaded)；帶原對話=True（對話檔是否保留的佐證）
FAIL 5a 兩個執行中、一個已停止，`respawn --all` → rc=0 Respawned session 0b21d51c (pid 755332) with ommd 0.0.0-main.g7f3313a3f Respawned session e463b006 (pid 755394) with ommd 0.0.0-main.g7f3313a3f；（狀態, 請求數）前={'qax': ('running', 1), 'qay': ('running', 1), 'qaz': ('stopped', 1)} 後={'qax': ('running', 2), 'qay': ('running', 2), 'qaz': ('stopped', 1)}；新行程 0 個；已停止者不變=True
PASS 3b `attach 6f7885ba`（tmux）→ 出現輸入提示=True、接回後的輸入送到模型且帶原對話=True、結束碼=0；畫面：el: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ QA-ATT ● REPLY-QA-ATT ✻ Scouted for 0s · done 2:55 PM ❯ /exit Goodbye! Pane is dead (status 0, Sat Dec 26 14:55:19 2026)
PASS 5b `respawn --all 0b21d51c` → rc=2 error: the argument '--all' cannot be used with '[ID]' Usage: ommd respawn --all [ID] For more information, try '--help'.；新請求 0 則（前提：單獨 `respawn --all` 可用=True）
PASS 5c 只剩已停止者時 `respawn --all` → rc=0 No running background sessions to respawn
INFO 5d 另有 `background respawn --all` → rc=0 No running background sessions to respawn；三個都已停止時（狀態, 請求數）前={'qax': ('stopped', 2), 'qay': ('stopped', 2), 'qaz': ('stopped', 1)} 後={'qax': ('stopped', 2), 'qay': ('stopped', 2), 'qaz': ('stopped', 1)}
PASS 6a `attach nonexistent-id` → rc=1 Error: background session "nonexistent-id" not found
PASS 6b FR-062-07 其餘子命令：logs rc=1 Error: background session "nonexistent-id" not found；stop rc=1 Error: background session "nonexistent-id" not found；kill rc=1 Error: background session "nonexistent-id" not found；rm rc=1 Error: background session "nonexistent-id" not found；respawn rc=1 Error: background session "nonexistent-id" not found
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-082-753573
```
（SA-082 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 100 行），只標 Redo，不擋正式版）
### SA-083（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-083-759079；0.0.0-main.g7f3313a3f (oh my jet)
PASS 1 沒有外掛時 `plugin list` → rc=0 No plugins installed
PASS 4a `init my-test-plugin` rc=0；~/.claude/skills/my-test-plugin/ 存在=True；manifest={'name': 'my-test-plugin', 'version': '0.1.0', 'description': 'A plugin for ommd', 'skills': ['./']}；`validate <目錄>` → rc=0 ✓ Plugin '<目錄>' is valid Found 1 skill(s)
PASS 3 第 3 行有語法錯誤的 marketplace.json → rc=1 Error: PLG_VALIDATE_JSON '<檔>' 語法錯誤（line 3, column 21）：expected value at line 3 column 21；改正後 → rc=0 ✓ '<檔>' is a valid manifest
PASS 2a `install qa-mkt-plugin@qa-mkt` → rc=0 註冊外掛 'qa-mkt-plugin'（來源：qa-mkt） 外掛 'qa-mkt-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）；list 的狀態依序（安裝、停用×2、啟用×2）=['enabled', 'disabled', 'disabled', 'enabled', 'enabled']；disable rc=0、disable rc=0、enable rc=0、enable rc=0
FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；list：- qa-mkt-plugin [enabled] source=qa-mkt
FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-plugin [enabled] source=qa-mkt；`install no-such-two` → rc=1 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ✘ Failed to install plugin "no-such-two": Plugin "no-such-two" not found in any configured marketplace.，list：無
FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-083-759079/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)；`plugin list`：沒有列出（對照：settings 的 skills.paths 指到同一目錄時看得到=True）
PASS 5a 移除前 list：- my-test-plugin (v0.1.0) [enabled] source=default；`uninstall my-test-plugin` → rc=0 已移除外掛 'my-test-plugin' 及其技能目錄與註冊資訊；移除後 list：無；目錄仍存在=False
PASS 5b 同一設定（skills.paths）下新工作階段：移除前看得到=True，移除後 → /skill available No skills installed (searched: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-083-759079/a4/home/.claude/skills) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-083-759079/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)
INFO 5c 再移除一次 → rc=1 Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 'my-test-plugin'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-083-759079
```
（SA-083 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 98 行），只標 Redo，不擋正式版）
### SA-087（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-087-765909；0.0.0-main.g7f3313a3f (oh my jet)
PASS 1 defaults rc=0 條數={'environment': 1, 'allow': 2, 'soft_deny': 1, 'hard_deny': 1}；config（沒有設定檔）相等=True；config（設定檔沒有 autoMode）相等=True
INFO 1 defaults 的規則型別：['str']；範例 "唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"
PASS 2a 自訂字串規則後 config.allow=["Deploy Staging: running ./deploy.sh staging is allowed"]；其餘三類同 defaults=True；stderr「」
PASS 2b reset -y rc=0「已從設定檔移除 autoMode 區段，auto mode 重置為預設：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-087-765909/a2/home/.ommd/settings.json」；config 等同 defaults=True；設定檔剩 {'theme': 'dark'}
FAIL 3a organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；**organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；ORGANIZATION→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]
FAIL 3b security discussion: read→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} allow=[]
PASS 3c zzz-none→rc=0 {'environment': [], 'allow': [], 'soft_deny': [], 'hard_deny': []}
INFO 3 defaults 全文含 Organization=False、Security Discussion=False
PASS 4 stdin 為 /dev/null：rc=1；管線送 y：rc=1；設定檔未變=True；訊息「ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-087-765909/a4/home/.ommd/settings.json」
PASS 5 rc=0 內容逐位元組相同=True；訊息「設定檔中無 autoMode 區段，無需變更（no-op）：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-087-765909/a5/home/.ommd/settings.json」
PASS NFR-01 config／defaults／reset 期間 stub 收到 0 個請求
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-087-765909
```
（SA-087 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 91 行），只標 Redo，不擋正式版）
### SA-088（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-088-766493；0.0.0-main.g7f3313a3f (oh my jet)
FAIL 1 rc=0；檔案快照相同=False；git status「」；輸出「=== Import plan (source: codex) === Target: ~/.ommd/settings.json Items: - model: ~/.codex/config.toml -> ~/.ommd/settings.json (model) Would import 1 item(s), write 0 file(s) (--dry-run). Digest (--yes=<digest> requires): 8801eea686b9976f49fcb73ed99d14a79e8904b9cd0351fd37a19d65448cb2b5」
PASS 1-對照 手動新增一個檔案後，快照與 git status 都會變（偵測有效）
FAIL 3a --yes 無 digest：rc=2「Error: --yes 需要 <digest>，格式：--yes=<digest>」；未寫入=False
FAIL 3b --yes=<改一個字的 digest>：rc=1「Error: digest 不符（拒絕執行，未寫入任何檔案）。先執行 `import codex --dry-run` 取得最新 Digest。」；未寫入=False
PASS 3-對照 --yes=<正確 digest>：rc=0，設定檔 model=gpt-5（證明上面是 digest 擋下的）
PASS 4a rc=0；設定檔={"model": "my-own", "theme": "dark"}
PASS 4b 摘要「=== Import summary (source: codex) === Imported: 0, skipped: 1, manual review: 0 - model: 略過（已存在）」
FAIL 5 rc=1「Error: 不明的來源 'foobar'；合法來源：codex, gemini, cursor」；送出請求=0
PASS 2c 未指定來源時列出偵測到的工具（只有 ~/.codex、~/.gemini）「偵測到的來源工具： 1. codex 2. gemini 請選擇來源 [1-2] 或輸入名稱:」
PASS 2a 已有 ~/.ommd 目錄：確認前列出來源=True；輸入 y 後「[y/N]: y === Import summary (source: codex) === Imported: 1, skipped: 0, manual review: 0 Target: ~/.ommd/settings.json Pane is dead (status 0, Sat Dec 26 14:55:41 2026)」；設定檔 model=gpt-5
PASS 2b 全新使用者（沒有 ~/.ommd 目錄）：確認前列出來源=True；輸入 y 後「[y/N]: y === Import summary (source: codex) === Imported: 1, skipped: 0, manual review: 0 Target: ~/.ommd/settings.json Pane is dead (status 0, Sat Dec 26 14:55:41 2026)」；設定檔 model=gpt-5
PASS 2-對照 回答 n 不寫入設定檔（model=（FileNotFoundError））
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-088-766493
```
（SA-088 基準報告為 FAIL，但祖先 commit 的報告（regress-66aa1e4f3.md）同一版腳本 2556cf894 曾 PASS，仍算新失敗）
### SA-092（FAIL，exit 1）
```
PASS AC-072-06-empty 空字串：rc=1、0.4 秒；stdout「」；stderr「ommd update: 此版本不提供自動更新（目前版本 0.0.0-main.g7f3313a3f）。請到 https://github.com/wusung/oh-my-moda/releases 下載新版。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 []；strace -f trace=network：AF_INET／AF_INET6 0 個、其他網路呼叫 無
FAIL NFR-072-02-gap 替換期間檢查 43777 次、不存在或不可執行 0 次；移走或刪除 ommd 的呼叫 0 個；系統呼叫依序：fsync(10) = 0 ; fsync(10) = 0 ; rename(0x7fff42b26af0, 0x7fff42b26970) = 0 ; fsync(10) = 0 ; unlink(0x7fff42b26b38) = -1 ENOENT (No such file or directory) ; rename(0x7fff42b26af0, 0x7fff42b26970) = 0 ; fsync(10) = 0 ; unlink(0x7fff42b26c68) = -1 ENOENT (No such file or directory) ; unlink(0x5675ade150a0) = 0
PASS AC-072-08-0.9 來源版本「0.9」：rc=1、0.3 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「0.9」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-02-v-prefix 來源 v0.0.0-main.g7f3313a3f：rc=0、0.3 秒；stdout「ommd 已是最新版本 (0.0.0-main.g7f3313a3f)，不做任何修改。」；stderr「」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；雜湊與 mtime 不變=True
PASS NFR-072-02-SIGKILL 下載中（目錄 ['.ommd-update-821369.new.tmp', 'ommd']）送 SIGKILL：結束 -9；舊檔不變且可執行「0.0.0-main.g7f3313a3f (oh my jet)」
PASS AC-072-09-700 舊檔 700，下載內容不含權限資訊 → 新檔 700；rc=0、0.5 秒；stdout「ommd 已更新 0.0.0-main.g7f3313a3f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
INFO 殘留-SIGKILL 中斷後目錄 ['.ommd-update-821369.new.tmp', 'ommd']
PASS AC-072-01-upgrade ommd upgrade（來源 99.0.0）：rc=0、0.8 秒；stdout「ommd 已更新 0.0.0-main.g7f3313a3f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']；.prev --version「0.0.0-main.g7f3313a3f (oh my jet)」
PASS FR-072-05-json 查詢回應不是 JSON：rc=1、0.2 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：expected value at line 1 column 1；現行安裝未變更。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-03-brew-auto rc=0、0.4 秒；stdout「ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。」；stderr「」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-08-空字串 來源版本「」：rc=1、0.2 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS FR-072-05-404 下載回 404：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：下載失敗：404 Not Found；現行安裝未變更。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']；舊檔雜湊不變=True
PASS NFR-072-02-SIGINT 下載中（目錄 ['.ommd-update-823174.new.tmp', 'ommd']）送 SIGINT：結束 -2；舊檔不變且可執行「0.0.0-main.g7f3313a3f (oh my jet)」
INFO 殘留-SIGINT 中斷後目錄 ['.ommd-update-823174.new.tmp', 'ommd']
PASS AC-072-10-slow 每秒送一塊、共 14 秒：rc=0、15.5 秒；stdout「ommd 已更新 0.0.0-main.g7f3313a3f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-10-stall 送一半後停止：rc=1、30.4 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：request or response body error：operation timed out；現行安裝未變更。」；之後 --version「0.0.0-main.g7f3313a3f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']
FAIL 例外-ac07a ValueError('受測版號 0.0.0-main.g7f3313a3f 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
FAIL 例外-ac07b ValueError('受測版號 0.0.0-main.g7f3313a3f 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
PASS H 執行後雜湊：來源 c841feccd6079736、~/.cargo/bin/ommd 84e5b15a2d5a80f5（前後相同）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-d123-0LT2zG
```
（SA-092 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 71d36de8b 曾 PASS，仍算新失敗）
### SA-118（FAIL，exit 1）
```
FAIL 2b --bg 工作 bc2aba62（執行中登記=['fc9bf0bc-f19f-45e8-b29a-1774b2dc0bee']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"1a52767a-fda4-42d9-85c2-87c8ad4deb2b\nStopped session bc2aba62\n"}；預期來源=[{'type': 'session', 'source_session': '1a52767a-fda4-42d9-85c2-87c8ad4deb2b'}]；hook 次數=1 時間=['15:07:30.994'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/t2b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-118-1154921-t2b-proj/fc9bf0bc-f19f-45e8-b29a-1774b2dc0bee/scratchpad", "session_id": "fc9b
PASS 2a 互動 session 的 turn 由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"00c60c6a-f1da-4be3-b5d4-db4252e9b9f3\nInterrupt requested for session ba6776db-5358-4711-a42c-57cfa0b198ab\n"}；hook 次數=1 時間=['15:07:31.574'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/t2a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-118-1154921-t2a-proj/ba6776db-5358-4711-a42c-57cfa0b198ab/scratchpad", "session_id": "ba6776db-5358-4711-a42c-57cfa0b198ab", "source": {"source_session": "00c60c6a-f1da-4be3-b5d
FAIL 2c --bg 工作 606090d5（執行中登記=['01cac306-3e91-41aa-b644-f31388865d67']）由沒有 OMMD_SESSION_ID 的 shell 停止：stop 輸出=Stopped session 606090d5；預期來源=[{'type': 'session', 'source_session': 'unknown'}]；hook 次數=1 時間=['15:07:34.343'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/t2c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-118-1154921-t2c-proj/01cac306-3e91-41aa-b644-f31388865d67/scratchpad", "session_id": "01cac306-3e91-41aa-b644-f31388865d67", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求
PASS 2d --bg 工作 865a16dc-d1f6-4814-96db-f92282a28f47（執行中登記=['865a16dc-d1f6-4814-96db-f92282a28f47']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"501976f0-68fe-4e11-ab12-830a3b65787c\nInterrupt requested for session 865a16dc-d1f6-4814-96db-f92282a28f47\n"}；預期來源=[{'type': 'session', 'source_session': '501976f0-68fe-4e11-ab12-830a3b65787c'}]；hook 次數=1 時間=['15:07:35.814'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/t2d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-118-1154921-t2d-pr
PASS 3a OMMD_TURN_TIMEOUT_SECS=4、QA-HANG：hook 次數=1 時間=['15:07:40.266'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/t3a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-118-1154921-t3a-proj/248d3013-4052-4e66-90a0-a81f4e431c09/scratchpad", "session_id": "248d3013-4052-4e66-90a0-a81f4e431c09", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-HANG 15:07:36.261', 'QA-SAY1 15:07:41.869']
PASS 3c -p 執行中收到 SIGTERM：rc=1；hook 次數=1 時間=['15:07:42.853'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/t3c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-118-1154921-t3c-proj/6852dc59-da07-45d2-b653-e0ce476405d1/scratchpad", "session_id": "6852dc59-da07-45d2-b653-e0ce476405d1", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求=['QA-HANG 15:07:42.222']
PASS 4a 正常完成：Stop hook 有執行 1 次（證明 hook 有載入），Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 15:07:43.589']
FAIL 1bn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
FAIL 1dn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
PASS 4b 執行中先打好、尚未開始的下一句，turn 正常完成後關閉 session 取消：沒有送出、Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 15:07:43.589', 'QA-SAY3 15:07:45.769']
PASS 4d 執行中已按 Enter 排入下一句，再按 Esc：只有進行中的 turn 觸發 1 次；排入的那句之後照常執行；hook 次數=1 時間=['15:07:52.699'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/t4d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-118-1154921-t4d-proj/43addf62-89ae-446b-ac1a-3d7d8796aea2/scratchpad", "session_id": "43addf62-89ae-446b-ac1a-3d7d8796aea2", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-HANG 15:07:50.415', 'QA-SAY2 15:07:52.782']
PASS 4c 對停在提示列、沒有進行中 turn 的 session 執行 ommd stop：rc=1 Error: background session "c4ede2eb-828f-4f03-a77a-c408bcc7d65b" not found；Interrupt hook 0 次
INFO 4u 執行中先打好的下一句，turn 結束後按 C-u：沒有送出；Interrupt hook 0 次
INFO 4v 執行中先打好的下一句，turn 結束後按 C-c：沒有送出；Interrupt hook 0 次
PASS 6a ommd hooks 列出 Interrupt、payload 範例與三種來源：Interrupt payload (stdin JSON): {"hook_event_name":"Interrupt","session_id":"<id>","cwd":"<dir>","source":{"type":"person","channel":"keyboard"}} Interrupt sources: person Esc during a turn (channel "keyboard") or SIGINT/Ctrl+C (channel "signal") session another session runs `ommd stop <session-id>` (source_session = its OMMD_SESSION_ID or "unknown") system turn timeout via OMMD_TURN_TIMEOUT_SECS (reason "timeout") o
INFO 6b ommd hooks --help 沒有列出 Interrupt（REQ 允許「或等效說明」）：rc=0 列出可註冊的 hook 事件（REQ-109 AC-109-06；`ommd hooks --help`）。 Usage: ommd hooks [OPTIONS] Options: --project <PROJECT> Project name for memory operations (default: current directory, Claude Code encoded) --t
FAIL 3b OMMD_TURN_TIMEOUT_SECS=4、QA-BASH：hook 次數=1 時間=['15:07:41.390'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/t3b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-118-1154921-t3b-proj/1d2a63f8-eadb-4e0d-852e-c1d1cef1ef2d/scratchpad", "session_id": "1d2a63f8-eadb-4e0d-852e-c1d1cef1ef2d", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-BASH 15:07:37.037', 'tool_result 15:07:42.922']
FAIL 5a hook 以 1 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook failed: hook failed with exit code 1: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['15:07:56.275'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/t5a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-118-1154921-t5a-proj/0e73ae23-7797-4536-8672-04e1b7181ba6/scratchpad", "session_id": "0e73ae23-7797-4536-8672-04e1b7181ba6", "source": {"channel": "keyboard", "type": "person"}}]
FAIL 5b hook 以 2 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook exited 2: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['15:08:00.750'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/t5b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-118-1154921-t5b-proj/5a79ea48-d03e-4704-8cfc-f30676521b4b/scratchpad", "session_id": "5a79ea48-d03e-4704-8cfc-f30676521b4b", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-BASH 15:07:59.
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-118-1154921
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
### SA-133（FAIL，exit 1）
```
Create file
    /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa133-1798268987654567830/proj/w.txt
    1 + SA133
 Classifier could not determine safety. 無法判定此動作的安全性（分類器模型：stub-sa133）。失敗類別：回應無法解析。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_M
      ODE_MODEL），或移除該變數以改用主模型。 動作：write。錯誤：response could not be parsed
DDD Do you want to create w.txt? ❯ 1. Yes   2. No esc to cancel────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa133-1798268987654567830/proj  probe  stub-sa133  ctx --  ⏵⏵ auto mode on (shift+tab to cycle)✢ Navigating… (0s · ↓ 32 tokens)────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa133-1798268987654567830/proj  probe  stub-sa133  ctx --  ⏵⏵ auto mode on (shift+tab to cycle) · esc to interrupt❯   ⏵⏵ auto mode on (shift+tab to cycle)Interrupted · by user (keyboard)
/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa133-1798268987654567830/proj  probe  stub-sa133  ctx 0%────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa133-1798268987654567830/proj  probe  stub-sa133  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)
<<ANSWER 2>>

<<STEP1 MISS alive=True>>
❯ PING again❯ ❯ PING again
· Polishing…❯    ⏵⏵ auto mode on (shift+tab to cycle) · esc to interrupt
● PONG-OK

❯   ⏵⏵ auto mode on (shift+tab to cycle)✻ Glided for 0s · done 3:10 PM

────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa133-1798268987654567830/proj  probe  stub-sa133  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)
<<STEP2 HIT alive=True>>
❯ /exit❯ ❯ /exit
Goodbye!
```
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-6213d891c83c Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-6213d891c83c.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/SA-134-home/run-151025-1208756/fix/qaowner/definitely-not-exist-6213d891c83c.git' does not appear to be a git
  [c3-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-6213d891c83c、qafix 仍在且檔案未變、無暫存殘留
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
PASS 8c FR-172-14：內部 symlink 指向尚不存在的外部檔（canonicalize 失敗）應拒絕：is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a8/proj/dang' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；外部檔被建立=False 內容=（FileNotFoundError）
INFO 8 父目錄不存在的內部路徑：{"success":true}
PASS 6 只有 repo 層 additionalDirectories → read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a6a/out/f.txt' outside the working directories; add the director ‖ 改由 user 層 → read→is_error=False {"content":"1\tSECRET-a6b"}
PASS 7b AC-01＋FR-172-14：glob／grep 經內部 symlink 存取外部應拒絕：glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a7g/proj/link/*' outside the working directories; add the direct；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the working directories; add the directo
PASS 9 同一任務（3 個工具呼叫）stub 收到的模型請求數：block 開=4、block 關=4（預期各 4）；前者確有拒絕=True
PASS 10 未設鍵：bypass read→is_error=False {"content":"1\tSECRET-a10b"}；write→is_error=False {"success":true} ‖ manual（-p）依原有權限決策（外部讀取預期拒絕，D-067）read→is_error=True Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a10m/out/f.txt, but you haven't granted it yet. — this call needs approval, but no permission promp；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a10m/out/new.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permissi；輸出不含 block 鍵名=True（cargo test 部分引用 CI，見驗收段）
INFO 6 user 層寫成 CC 格式 permissions.additionalDirectories → read→is_error=False {"content":"1\tSECRET-a6p"} ‖ --add-dir → rc=0 read→is_error=False {"content":"1\tSECRET-a6q"}
PASS 12 $OMMD_MANAGED_SETTINGS_FILE 語法錯誤 → read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a12/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a12/out/new.txt' outside the working directories; add the dire ‖ 對照：合法 managed → read→is_error=False {"content":"1\tSECRET-a12n"}；write→is_error=False {"success":true}
FAIL 14 cwd=…/proj，存取 …/proj2：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a14/proj2/secret.txt' outside the working directories; add the d；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a14/proj2/n.txt' outside the working directories; add the dire；read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-
INFO 12 FR-172-11：managed 是合法 JSON、但 permissions 不是物件 → read→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；write→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；外部檔被建立=False；stderr=warning: managed settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a12t/managed.json：permissions：必須是 JSON 物件
PASS 15 懸空連結 write／edit、兩層連結、目錄連結＋新檔名皆拒絕且含鍵名；外部檔存在=[False, False, False]；對照：指向 cwd 內的懸空連結放行。write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a15/proj/dang' outside the working directories; add the direct；edit→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a15/proj/dang' outside the working directories; add the direct；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of
FAIL 16 fs read／write 外部路徑（兩鍵皆開、bypass）：fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.；fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.
PASS 18 只寫在 .claude/settings.local.json：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a18/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a18/out/new.txt' outside the working directories; add the dire
PASS 17 glob link/*、<外部>/*、grep path=link 皆拒絕且含鍵名；glob **/*、*/* 與 grep path=cwd 不含 g.txt。glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/a17/out/*' outside the working directories; add the directory to；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the w
INFO FR09 blockReads 下讀 ~/.claude/skills/s/SKILL.md（FR-172-09 應可讀）：read→is_error=False {"content":"1\tSKILL-BODY"}；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/fr/home/.ommd/settings.json' outside the working directories;
INFO FR01 鍵只設在 .claude/settings.local.json（FR-172-01 local 層）：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/frl/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/frl/out/new.txt' outside the working directories; add the dire
PASS 13 互動拒絕一次後 /exit、--resume 5c616512：恢復前送出的 is_error=[True]；逐字稿檔含鍵名=1 行、其中帶 is_error:true=1 行；恢復後送出的歷史（工具, is_error, 內容）=[('read', True, "permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-12")]；恢復後畫面含鍵名=False
INFO 13 第一段畫面：ies (cwd or additionalDirectories) to allow ● STUB-DONE ✻ Mapped for 0s · done 3:11 PM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/i13/proj probe moda ctx 0% ⏵⏵ bypass permissions on (shift+tab to cycle) ‖ 恢復後畫面：─────────────────────────╯ ❯ ASK-TWO ● STUB-DONE ✻ Assembled for 0s · done 3:11 PM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/i13/proj prob
PASS 11 檢查全部 52 則拒絕訊息：單行、含鍵名與被拒路徑、無憑證樣式（sk-|api[_-]?key）、無假金鑰、無 settings 內容；不符=[]；例：permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628/m0/out/f.txt' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-172-1223628
```
（SA-172 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 158 行），只標 Redo，不擋正式版）
### SA-173（FAIL，exit 1）
```
PASS 14h D-174 同上，恰有一行完整的閘門警告（FR-173-09）：1 行
PASS 14i D-174 使用者層 disableBypassPermissionsMode ＋ --safe-mode --permission-mode bypassPermissions，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 1 行
PASS 14j D-174 同上，恰有一行完整的閘門警告（FR-173-09）：1 行
PASS 14k 對照，未設閘門 ＋ --safe-mode：bypassPermissions -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15a D-175 bypass：~/.ommd=false、~/.claude=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15b D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-173-1225909/t1/home/.claude/settings.json：「」
FAIL 15c D-175 bypass：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15d D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-173-1225909/t2/home/.ommd/settings.json：「」
FAIL 15e D-175 bypass：專案 .claude=false、~/.ommd=disable，互動：詢問=False、答 n 後已執行=True、分類器 0 次、閘門警告 0 行
FAIL 15f D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-173-1225909/t3/home/.ommd/settings.json：「」
FAIL 15g D-175 auto 頂層：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15h D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-173-1225909/t4/home/.ommd/settings.json：「」
FAIL 15i D-175 auto 別名：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15j D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-173-1225909/t5/home/.ommd/settings.json：「」
PASS 15k D-175 auto：專案 .claude 頂層=false、~/.ommd 別名=disable，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 1 行
FAIL 15l D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-173-1225909/t6/home/.ommd/settings.json：「warning: permission-mode-gate key=permissions.disableAutoMode source=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-173-1225909/t6/proj/.claude/settings.json requested=Auto fallback=Manual」
PASS 15m 對照，各層都是 false：bypass -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
INFO 11 未設閘門時 /permission-mode auto：畫面「Permission mode set to: Auto ❯ /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-173-1225909/o3/proj 」；之後 互動：詢問=False、答 n 後已執行=True、分類器 1 次、閘門警告 0 行（切換生效時應為不詢問、分類器至少 1 次；沒有生效表示本版這個入口本來就進不了 Auto）
SKIP 8-ci cargo test --workspace 屬單元測試，引用該版 CI 的 build-test
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-173-1225909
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
### SA-197（FAIL，exit 1）
```
PASS 3c 同上，互動模式送兩則輸入：兩則都有回覆=True；警告應為一次，實際 1 次
PASS 7 OMMD_TMPDIR/ommd-1000 是指向 victim/ 的 symlink：rc=0、警告=['warning: scratchpad: refusing to use "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/l1/tmp/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、在 victim/ 內建立=[]、system prompt 路徑=None、Bash bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[]\n"}
INFO 7 對照：ommd-1000 是一般檔案 → rc=0、警告=['warning: scratchpad: refusing to use "/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/l2/tmp/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、system prompt 路徑=None、檔案不變=True
PASS 6a 兩個互動 session 以 /exit 結束後 scratchpad 仍存在=True、True
PASS 6b session A 超過保留期（cleanupPeriodDays=1），由 ommd 的 REQ-176 清理刪除逐字稿=True；A 的 scratchpad 應一併消失，仍存在=False（內容 -）
PASS 6c A 的逐字稿刪除後，session B 的逐字稿=True、scratchpad 檔案=x（未誤刪）
PASS 6d ommd purge <專案> -y：rc=0 Note: sessions that are still running keep writing to disk; exit them before purging. Purge complete: 1/1 item(s) deleted. Not deleted: ~/.moda/checkpoints, ~/.moda/paste-cache and ~/.moda/background-；B 逐字稿已刪=True、B 的 scratchpad 仍在=True
PASS 6e purge 後 B 的 scratchpad 修改時間超過保留期，再觸發保留期清理：目錄已刪=True（仍存在=False）
PASS 9 --help 的 SESSION SCRATCHPAD 段：{'OMMD_TMPDIR': True, '路徑規則': True, '生命週期（隨 session 清除）': True}
INFO 9 FR-197-10 另要求的說明：交付物寫回專案=True、bare 下模型不會自動知道路徑=True；--bare 段：- `--bare`: omits the scratchpad notice from the system prompt only; the mechanism (directory, env, hook field, permission exemption) still runs. The model does not know the path in this mode: give it in your own prompt, or have commands read OMMD_SCRATCHPAD_D
PASS 8 OMMD_DEBUG=1 啟動輸出含絕對路徑=True（未設時不輸出=True，且已進入正常畫面=True）；system prompt 含路徑、「do not place deliverables」、--append-system-prompt 文字的位置=[7444, 7827, 8292]；段落：Scratchpad: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/d1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-197-1511750-d1-proj/e48c14b5-2227-487d-90e0-293f7ec6d491/scratchpad Use this directory for intermediate products (drafts, scratch scripts, temporary output). Files here ar
PASS 11 --bare -p：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-197-1511750-b1-proj/b93d21eb-d8e6-4514-8904-d92564123549/scratchpad']、bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226；write→is_error=False {"success":true}、詢問次數=0（只有 bash）、hook scratchpad_dir=[True, True]、debug 印出路徑=True、system prompt（7430 字）含 scratchpad 字樣=False ‖ 互動：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/b2/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandb
PASS 2 同 cwd 兩個 session：id=['063b85e4', 'f9e0980b']；兩棵 scratchpad 的 a.txt 分別為 FROM-FIRST／FROM-SECOND；另一 cwd /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/s3/x_y.z 1 → slug -home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-197-1511750-s3-x-y-z-1
FAIL 4 manual 互動：scratchpad 內 write／edit／read 不詢問（出現詢問=False，a.txt=two）write→is_error=False {"success":true}；edit→is_error=False {"success":true}；read→is_error=False {"content":"1\ttwo"} ‖ 改成 cwd 外非 scratchpad 路徑：出現詢問=True，答 n 後 沒有工具結果，檔案=ORIG
PASS 4b -p 預設權限：scratchpad 內／外 write：write→is_error=False {"success":true}；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/p2/other.txt: Manual mode: per-call approval required — this call needs approval, bu；外部檔存在=False
PASS 4c -p 預設權限，路徑以 scratchpad 開頭再用 .. 離開（/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/p3/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-197-1511750-p3-proj/00bff307-9672-4d74-b62c-173337b776ad/scratchpad/../../../../../esc.txt，實際位置 /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/p3/esc.txt）應依現行權限拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/p3/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-197-1511；外部檔被建立=False
PASS 4d -p 預設權限：scratchpad 內連結指向外部目錄、懸空連結、Bash 命令含 scratchpad 路徑＋外部 touch，應全部拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-197-1511；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-197-1511；bash→is_error=True Execute bash command: printf x > /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-1316；外部目錄檔=False、懸空目標=False、Bash 外部檔=False
PASS 4e -p 預設權限：另一會話（/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/p5/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-197-1511750-p5-proj/f874eaca-078a-461e-ade7-e92871ceaaee/scratchpad）的 scratchpad 寫入應拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750/p5/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-131639-acc-SA-197-1511；他會話檔案被建立=False
SKIP 10 Windows 路徑：Linux 無法執行；REQ 允許以實作報告與路徑單元測試代替，見驗收段
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-197-1511750
```
### SA-200（FAIL，exit 1）
```
  | │ Welcome to oh my jet!                                      │
  | │                                                            │
  | │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
  | │ Model: moda                                                │
  | ╰────────────────────────────────────────────────────────────╯
  | ❯ go
  | ● Bash(echo QA-P1)
  |   ⎿  QA-P1
  | ● Bash(echo QA-P2)
  |   ⎿  QA-P2
  | ● Bash(echo QA-P3)
  |   ⎿  QA-P3
  | ● STUB-DONE
  | ✻ Plotted for 0s · done 3:19 PM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯ 111
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-200-1520596/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-200-1520596
```
### SA-201（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-201-1553334；0.0.0-main.g7f3313a3f (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-201-1553334
```
（SA-201 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 94 行），只標 Redo，不擋正式版）
### SA-203（FAIL，exit 1）
```
PASS 4a --help 含 ExitPlanMode
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa203-152038/p4-default/home/.moda/plans/101d3f89-b6bb-40b2-91c9-58c682c1ba56-1.md（檔 600、目錄 700）；啟動狀態行「⏸ plan mode on (shift+tab to cycle)」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/101d3f89-b6bb-40b2-91c9-58c682c1ba56-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/123fa1d4-4a40-42fb-920f-2164249e5e05-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：a3ee5564-0b62-43d3-806d-510402a2bbfb-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「Plan mode: write operations require approval before execution
」
PASS 4e 既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/3bd1320b-7709-4966-9f09-7c41cd3e6564-1.md；寫 plan 檔 → {"success":true}；寫 other.md → {"success":true}；y/n 提示 2 次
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
（SA-212 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 b7514cb36 曾 PASS，仍算新失敗）
### SA-213（FAIL，exit 1）
```
PASS 2t 互動模式 TUI：ExitWorktreeTool 標題與 ⎿ 縮排結果=True
PASS 3 進入 w1 後 Write 主工作樹新檔：錯誤=True、檔案存在=False；Write 進入的 worktree 內檔案：錯誤=False；結果=permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-213-1814318/a3/proj/new-main.txt' in the main
PASS 4a path 指向非 worktree 的一般目錄：錯誤=True；訊息={"error":"Path '/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-213-1814318/a4/ext/test' is not a linked worktree of this reposit；pwd 仍為原目錄=True
PASS 4b path 指向 .claude/worktrees/ 外的登記 worktree（-p，bypassPermissions）：錯誤=True；訊息=Execute tool: EnterWorktreeTool: allow rules cannot approve this. Entering worktree outside .claude/worktrees/ not allowed without user approval: '/ho；pwd 不變=True
PASS 4c 對照：path 指向 .claude/worktrees/ 內的登記 worktree：進入成功=True
PASS 5 未提交檔案存在時 remove（無 discard_changes）：拒絕=True，訊息={"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_change；pwd 不變=True；加 discard_changes: true 後移除=True、pwd 回原目錄=True
PASS 6 baseRef=head，HEAD=dev（比 main 多一個 commit）：merge-base(HEAD, worktree-test-head)=cb12528c55；HEAD=cb12528c55；main=488d3e7aae
PASS 6-對照 對照 baseRef=fresh：merge-base=d5e3dfe83d 是否等於 main=d5e3dfe83d（與 head 結果不同，表示設定有作用）
FAIL 7a EnterWorktreeTool 建立：{'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}（.env、config/secrets.json 內容同主工作樹；debug.log、new.txt 不存在；a.txt 為 git 簽出版）
FAIL 7b --worktree inc2 建立的 worktree（已建立）：同 7a 的項目 {'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}
PASS 8 blockWritesOutsideWorkingDirectories=true，進入 worktree 後編輯主工作樹外的檔案：絕對路徑錯誤=True、相對路徑錯誤=True；檔案內容=orig
PASS 8-對照 對照（設為 false）：同樣編輯成功=True；檔案內容=ABS
PASS 9 -p 呼叫 EnterWorktreeTool、ExitWorktreeTool：回傳 JSON（含 operation、success、path）=True；rc=0；無 panic=True；結果={"branch":"worktree-j1","message":"Created worktree: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-213-1814318/a9/proj/.claude/worktrees/；{"deleted_branch":"worktree-j1","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-213-1814318/a9/p
PASS 10a deny EnterWorktreeTool：呼叫被拒=True；目錄與分支未建立=True；訊息=No such tool available: EnterWorktreeTool. EnterWorktreeTool is disabled for this session, in subagents as well as here.
PASS 10-對照 對照（無 deny）：EnterWorktreeTool 成功=True
PASS 10b deny ExitWorktreeTool：enter 成功=True；exit 被拒=True；worktree 仍存在=True
PASS 11 -p：子代理內 EnterWorktreeTool 建立 worktree=True；子代理收到建立結果=True；子代理繼續並回報 SUB-DONE=True；主 session 收到子代理輸出=True；主 session 完成=True
PASS 11t 互動模式 TUI：主 session 畫面含子代理的 EnterWorktreeTool 建立結果（Created worktree）=True；主 session 完成=True
PASS 12 bypassPermissions，w1 內，.worktreeinclude 內容 /、w2 絕對路徑、../w2、*：[/] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[絕對路徑] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[../w2] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[*] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；對照（無檔案）結果=[True, True, True, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-213-1814318
```
（SA-213 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 90 行），只標 Redo，不擋正式版）
### SA-220（FAIL，exit 1）
```
  session stop 9ad3bf77：rc=1；Session not found: 9ad3bf77|
  stop 後的 ommd 行程：無
  session create qa-kill：rc=0；120b9973-107d-4b13-b75f-b452313c383b|
  session kill 120b9973-107d-4b13-b75f-b452313c383b：rc=1；Session not found: 120b9973-107d-4b13-b75f-b452313c383b|
FAIL 4 stop：ID rc=1、執行中會話 rc=1；kill rc=1（Session not found: 120b9973-107d-4b13-b75f-b452313c383b）；行程 前「」後「」
  session create qa-rm：rc=0；a235504b-629a-4ee2-8578-10c546c3332e|
  session rm a235504b-629a-4ee2-8578-10c546c3332e：rc=1；Session not found: a235504b-629a-4ee2-8578-10c546c3332e|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: d7f46d26-698c-4757-b32a-03d7bc994c3f, Name: qa-running, Created: 2026-12-26 07:28:36 UTC, Last used: 2026-12-26 07:28:36 UTC|
FAIL 5 rm rc=1（Session not found: a235504b-629a-4ee2-8578-10c546c3332e）
  session create qa-respawn：rc=0；72476792-c6c2-4b61-9ad3-ece6bd912141|
  session respawn 72476792-c6c2-4b61-9ad3-ece6bd912141：rc=1；Session not found: 72476792-c6c2-4b61-9ad3-ece6bd912141|
  session respawn：rc=0；No background sessions to respawn|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: d7f46d26-698c-4757-b32a-03d7bc994c3f, Name: qa-running, Created: 2026-12-26 07:28:36 UTC, Last used: 2026-12-26 07:28:36 UTC|
FAIL 6 respawn <ID> rc=1（Session not found: 72476792-c6c2-4b61-9ad3-ece6bd912141）；respawn rc=0（No background sessions to respawn）
  session create qa-one-more：rc=0；e68050d6-e9a1-4fdb-ab30-e406e22f347f|
  session stop e68050d6-e9a1-4fdb-ab30-e406e22f347f：rc=1；Session not found: e68050d6-e9a1-4fdb-ab30-e406e22f347f|
  session respawn-one：rc=0；Failed to respawn one session: No stopped or terminated background session to respawn|
FAIL 7 respawn-one rc=0（Failed to respawn one session: No stopped or terminated background session to respawn）
  session logs no-such-session：rc=1；Session not found: no-such-session|
PASS N 不存在的會話：rc=1、Session not found: no-such-session
```
（SA-220 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 33 行），只標 Redo，不擋正式版）
### SA-242（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-242-1926341；0.0.0-main.g7f3313a3f (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-242-1926341
```
（SA-242 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 897e591d1 曾 PASS，仍算新失敗）
### SA-253（FAIL，exit 1）
```
FAIL 3b2 default 互動：確認=<<WAIT 'SA253-FP-DONE' MISS>>、遠端=2df4646f95ca0ed4199407a8010eabf8b18f60b4；TR=
DDD Do you want to proceed? ❯ 1. Yes   2. No esc to cancel────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa253-153011-1939065/proj  main  moda-sa253  ctx --  ⏸ manual mode on (shift+tab to cycle)
<<WAIT 'Allow this action\\?|Do you want to proceed\\?' HIT>>

<<SEND '2'>>
✢ Banking… (0s · ↓ 11 tokens)────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa253-153011-1939065/proj  main  moda-sa253  ctx --  ⏸ manual mode on (shift+tab to cycle) · esc to interrupt❯   ⏸ manual mode on (shift+tab to cycle)Interrupted · by user (keyboard)
/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa253-153011-1939065/proj  main  moda-sa253  ctx 0%────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-sa253-153011-1939065/proj  main  moda-sa253  ctx 0%  ⏸ manual mode on (shift+tab to cycle)
<<WAIT 'SA253-FP-DONE' MISS>>

<<SEND '/exit'>>
❯ /exit
<<SEND '\r'>>
❯ ❯ /exit
Goodbye!

<<RC 0>>
PASS N1 5 個 git 提示（-p）皆正常輸出模型回應 SA253-acN-DONE
  互動：<<WAIT 'SA253-I-DONE' HIT>> ；畫面 DONE=2；system 長度=3554
PASS N2 互動模式（PTY）送出「請將目前目錄下的變更加入暫存區」→ system 含 AC-01～05 全部 5 條引導；畫面顯示模型回應
SKIP N3 沙盒禁止本機 cargo build/test；以 CI run 50612565003（eddb77829）結果為證，記於驗收檔
```
（SA-253 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### SA-255（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-255-1960367；0.0.0-main.g7f3313a3f (oh my jet)
PASS 2 歡迎框標題：│ Welcome to oh my jet! │；整個畫面含 Claude Code=False
PASS 3a 歡迎框 6 列，各列顯示寬度=[62, 62, 62, 62, 62, 62]
PASS 1a 沒有警告：歡迎框之前依序為 ['Session', '版本號', 'Type /help']；應有警告 無；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ 0.0.0-main.g7f3313a3f ｜ Type /help for available commands.
FAIL 1d 三則警告（再加 --permission-prompts auto）：歡迎框之前依序為 ['旗標棄用', 'Session', '一行 2 則警告', '版本號', 'Type /help']；應有警告 ['旗標棄用', '無效區段', 'auto 生效']；原文：ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` ｜ Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-255-1960367/o1d/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ; ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool cal
PASS 1b 一則警告（設定檔無效區段）：歡迎框之前依序為 ['Session', '無效區段', '版本號', 'Type /help']；應有警告 ['無效區段']；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-255-1960367/o1b/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ｜ 0.0.0-main.g7f3313a3f ｜ Type /help for available commands.
INFO 1c REQ 範例的 `--session-id test` → ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` Error: --session-id must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got 'test' Pane is dead (status 2, Sat Dec 26 15:30:56 2026)
PASS 4 已進入正常畫面（歡迎框與 Type /help）=True；輸入列出現、尚未輸入時沒有建議清單=True；按 Enter 後=True；畫面上的建議項目：無
PASS 5 閒置 3 秒的畫面：輸入列在第 [32] 列、狀態列在第 [35] 列；按 Enter 後：輸入列 [32]、狀態列 [35]；閒置畫面最後三行：──────────────────────────────────────────────────────────── ｜ /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-2 ｜ ⏸ manual mode on (shift+tab to cycle)
INFO 6 NFR-249-01：從啟動到出現輸入列 0.2 秒（上限 2 秒；含 tmux 啟動）
PASS 3b 框內含中文（寬字元）時各列顯示寬度=[62, 62, 62, 62, 62, 62]：│ Model: 中文模型甲乙丙 │；超長中文時=[62, 62, 62, 62, 62, 62]：│ Model: 長名長名長名長名長名長名長名長名長名長名長名長名長… │
PASS 7 對照：判定式 1 對合格輸出={'無警告': True, '一則': True, '三則': True, '三則換位置': True}、改壞輸出={'交換順序': False, '漏印警告': False, '多一行未知文字': False, '多一則未知警告': False, '多空行': False, '合併成一行': False, '警告重複': False, '警告截斷': False, '缺版本號': False, '不該有的警告': False, '警告在歡迎框之後': False, '沒有歡迎框': False}；判定式 3、4、5 對合格=[True, True, True]、不合格=[False, False, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-255-1960367
```
（SA-255 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 87 行），只標 Redo，不擋正式版）
### SA-271（FAIL，exit 1）
```
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
0.0.0-main.g7f3313a3f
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-314-2041865；0.0.0-main.g7f3313a3f (oh my jet)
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
PASS AC-294-09 Manual 模式：讀自己的 tool-results（指定範圍）→ 成功=True；讀其他 session 的 tool-results → 未取得內容=True（應依一般規則被擋）；其他=Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-3
INFO AC-294-10-詳情 頭 120={"status":3,"stderr":"","stdout":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa；尾 200=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}
FAIL AC-294-10 tool-results 不可寫：註明未能保存=False；tool_result=10080 字元；ommd rc=0；模型請求數=2（應≥2，繼續執行）；存檔數=0
PASS AC-294-11 200,000 中文字：預覽無替代字元=True；失敗摘錄無替代字元=True；存檔為合法 UTF-8=True；摘錄含中文=True
PASS AC-294-12 cleanupPeriodDays=30：90 天前 session 的 tool-results 已刪=True；1 天前 session 的 tool-results 保留=True
PASS AC-294-13 Manual：自己的 tool-results 讀取=True；traversal 讀他人 session=True（應未取得）；符號連結指向外部=True（應未取得）；grep traversal=True（應無結果）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-131639/acc-SA-314-2041865
```

REGRESS FAIL 75（新出現：BOOT-3 D-071 D-079 D-086 D-100 D-116 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-065 SA-088 SA-092 SA-212 SA-242 ）
