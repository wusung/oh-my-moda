# 驗收回歸 e2786c91f（/home/ubuntu/.cargo/bin/ommd 0.0.0-main.ge2786c91f (oh my jet)（固定副本 sha256 60514c8673de）；2026-12-26 06:24:45；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028）
**執行檔中途更換：** 開始時 /home/ubuntu/.cargo/bin/ommd 為 0.0.0-main.ge2786c91f (oh my jet)（sha256 60514c8673de），結束時為 0.0.0-main.gf47912d12 (oh my jet)（sha256 826640b2b0a0）；本輪全程使用開始時固定的副本。
上一份：oh-my-moda/docs/bootstrap/regress-96faae3ba.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（298 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | PASS | 1 | 0 | 0 | 11s | 077cf8127 |
| CC-ALLTOOLS | PASS | 3 | 0 | 5 | 1s | 023e3f5e3 |
| D-004 | PASS | 3 | 0 | 2 | 1s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 46s | 077cf8127 |
| D-008 | PASS | 4 | 0 | 0 | 1s | 077cf8127 |
| D-009 | PASS | 4 | 0 | 2 | 3s | 3d9bf9e76 |
| D-017 | PASS | 5 | 0 | 2 | 6s | 077cf8127 |
| D-018 | PASS | 5 | 0 | 1 | 5s | d09364d19 |
| D-019 | PASS | 3 | 0 | 9 | 1s | 077cf8127 |
| D-020 | FAIL | 6 | 1 | 0 | 6s | 1862089ca |
| D-021 | PASS | 4 | 0 | 1 | 4s | 077cf8127 |
| D-022 | PASS | 7 | 0 | 0 | 3s | 92be55764 |
| D-023 | FAIL | 11 | 6 | 0 | 73s | b4cede656 |
| D-025 | PASS | 1 | 0 | 2 | 2s | 077cf8127 |
| D-026 | PASS | 3 | 0 | 3 | 4s | 077cf8127 |
| D-027 | PASS | 10 | 0 | 2 | 11s | 077cf8127 |
| D-028 | PASS | 4 | 0 | 5 | 1s | 27c6540ef |
| D-030 | PASS | 5 | 0 | 2 | 2s | 077cf8127 |
| D-031 | PASS | 4 | 0 | 1 | 2s | 077cf8127 |
| D-032 | PASS | 9 | 0 | 1 | 1s | f7329ca4c |
| D-033 | PASS | 3 | 0 | 1 | 37s | 077cf8127 |
| D-034 | PASS | 11 | 0 | 0 | 3s | 077cf8127 |
| D-035 | PASS | 7 | 0 | 0 | 2s | 077cf8127 |
| D-036 | PASS | 14 | 0 | 1 | 72s | a80036fb6 |
| D-038 | PASS | 10 | 0 | 0 | 6s | 077cf8127 |
| D-039 | PASS | 7 | 0 | 0 | 8s | cd916ffdc |
| D-040 | PASS | 4 | 0 | 1 | 15s | 4ace237c8 |
| D-043 | PASS | 8 | 0 | 0 | 23s | 077cf8127 |
| D-044 | FAIL | 7 | 1 | 0 | 4s | 077cf8127 |
| D-045 | PASS | 7 | 0 | 1 | 6s | 077cf8127 |
| D-048 | PASS | 18 | 0 | 0 | 13s | f0ae01771 |
| D-049 | PASS | 4 | 0 | 0 | 137s | f0ae01771 |
| D-050 | PASS | 7 | 0 | 0 | 3s | f0ae01771 |
| D-051 | PASS | 9 | 0 | 0 | 30s | f0ae01771 |
| D-052 | PASS | 9 | 0 | 0 | 11s | 3d9bf9e76 |
| D-053 | PASS | 13 | 0 | 0 | 3s | d09364d19 |
| D-055 | PASS | 4 | 0 | 0 | 1s | f0ae01771 |
| D-056 | PASS | 5 | 0 | 0 | 66s | d09364d19 |
| D-057 | FAIL | 8 | 2 | 0 | 27s | f0ae01771 |
| D-058 | PASS | 18 | 0 | 0 | 10s | 3d9bf9e76 |
| D-059 | PASS | 3 | 0 | 0 | 4s | a21963c4e |
| D-060 | PASS | 19 | 0 | 0 | 4s | f0ae01771 |
| D-062 | PASS | 7 | 0 | 0 | 3s | 5093a0b7b |
| D-063 | PASS | 5 | 0 | 0 | 7s | f0ae01771 |
| D-064 | PASS | 15 | 0 | 0 | 23s | f0ae01771 |
| D-065 | PASS | 6 | 0 | 1 | 6s | 771c08870 |
| D-066 | PASS | 12 | 0 | 0 | 5s | 162060b06 |
| D-067 | PASS | 22 | 0 | 0 | 3s | 00ac43849 |
| D-070 | PASS | 11 | 0 | 0 | 34s | 3d9bf9e76 |
| D-071 | PASS | 11 | 0 | 0 | 13s | f0ae01771 |
| D-075 | PASS | 7 | 0 | 0 | 3s | 0801cd7df |
| D-076 | PASS | 4 | 0 | 0 | 4s | f0ae01771 |
| D-077 | PASS | 4 | 0 | 1 | 4s | 192c358e0 |
| D-079 | FAIL | 17 | 3 | 0 | 5s | f0ae01771 |
| D-081-ext | FAIL | 1 | 2 | 0 | 13s | ce3b3a1a6 |
| D-081 | PASS | 13 | 0 | 0 | 42s | ec5155d7b |
| D-082 | PASS | 6 | 0 | 0 | 2s | 3d9bf9e76 |
| D-083 | PASS | 17 | 0 | 0 | 8s | 1cecfc99c |
| D-084 | FAIL | 9 | 1 | 0 | 2s | 3905be420 |
| D-085 | PASS | 14 | 0 | 0 | 3s | 1cecfc99c |
| D-086 | FAIL | 14 | 2 | 0 | 5s | 1cecfc99c |
| D-088 | PASS | 21 | 0 | 0 | 34s | 1cecfc99c |
| D-089-moda-ui | FAIL | 0 | 4 | 0 | 16s | bdae1069d |
| D-089 | PASS | 5 | 0 | 1 | 3s | efa363da7 |
| D-091 | PASS | 5 | 0 | 0 | 1s | a5d73f5d9 |
| D-092 | PASS | 13 | 0 | 0 | 4s | 1cecfc99c |
| D-093 | PASS | 2 | 0 | 0 | 4s | f719ad87a |
| D-094 | FAIL | 47 | 1 | 0 | 5s | 48cad05d0 |
| D-095 | FAIL | 104 | 13 | 1 | 14s | 6a08b2ccb |
| D-095-supp | FAIL | 13 | 2 | 0 | 4s | cd88d9fc0 |
| D-096 | FAIL | 10 | 2 | 1 | 3s | 207bbcf86 |
| D-100 | PASS | 22 | 0 | 0 | 31s | 5361829f4 |
| D-101-collision | PASS | 4 | 0 | 0 | 1s | 92d6006db |
| D-101 | PASS | 5 | 0 | 0 | 26s | f67ad3d3a |
| D-102 | PASS | 4 | 0 | 0 | 41s | 854bc1c2d |
| D-103 | PASS | 20 | 0 | 0 | 14s | 2206dfd62 |
| D-105-real | PASS | 0 | 0 | 0 | 3s | 9b337c96a |
| D-105 | FAIL | 13 | 1 | 0 | 82s | 9b337c96a |
| D-106-screen | PASS | 0 | 0 | 0 | 14s | 1452f39e0 |
| D-106 | FAIL | 35 | 0 | 0 | 248s | 155aa958b |
| D-112 | PASS | 3 | 0 | 1 | 11s | 1dc393eaa |
| D-112-timeout | PASS | 0 | 0 | 0 | 32s | 3f2055df1 |
| D-113-paths | PASS | 0 | 0 | 0 | 2s | 31914a2cd |
| D-113 | PASS | 47 | 0 | 1 | 21s | e6621c5fb |
| D-114 | TIMEOUT | 23 | 3 | 0 | 301s | 3e2fdbfc5 |
| D-115-host | PASS | 0 | 0 | 0 | 4s | df54f1144 |
| D-115 | PASS | 16 | 0 | 0 | 2s | 126355277 |
| D-116 | PASS | 9 | 0 | 0 | 5s | 865d57ac2 |
| D-117 | PASS | 32 | 0 | 0 | 3s | aeb263caa |
| D-122 | FAIL | 0 | 12 | 0 | 30s | 1cecfc99c |
| D-123 | FAIL | 28 | 2 | 0 | 44s | 162060b06 |
| D-124 | PASS | 5 | 0 | 0 | 23s | e27cccf39 |
| D-125 | FAIL | 16 | 8 | 0 | 106s | cb9dd64df |
| D-127 | PASS | 3 | 0 | 0 | 2s | bb3b687bf |
| D-128 | PASS | 48 | 0 | 0 | 15s | 1f89677fa |
| D-129 | PASS | 0 | 0 | 2 | 1s | be44d3c28 |
| D-130 | PASS | 4 | 0 | 0 | 3s | 39782cf62 |
| D-131 | PASS | 11 | 0 | 0 | 4s | 79d28d256 |
| D-134 | PASS | 6 | 0 | 0 | 2s | 74f93e380 |
| D-135 | PASS | 91 | 0 | 2 | 48s | 0d0ed1b7d |
| D-137 | FAIL | 41 | 5 | 0 | 14s | 207bbcf86 |
| D-138 | PASS | 16 | 0 | 0 | 11s | fd7259df7 |
| D-140 | PASS | 15 | 0 | 0 | 5s | c945469e4 |
| D-141 | PASS | 20 | 0 | 0 | 10s | 1f439d97d |
| D-142 | PASS | 21 | 0 | 0 | 3s | 865d1f484 |
| D-144 | FAIL | 8 | 4 | 0 | 38s | 60a93ee44 |
| D-148 | FAIL | 69 | 5 | 0 | 17s | 87715da0c |
| D-149 | TIMEOUT | 0 | 1 | 0 | 301s | 32952dea0 |
| D-150 | PASS | 0 | 0 | 3 | 1s | b5ed890a5 |
| D-151 | PASS | 15 | 0 | 6 | 48s | 58d730e98 |
| D-152 | PASS | 6 | 0 | 0 | 57s | adfaf5683 |
| D-155 | PASS | 16 | 0 | 0 | 63s | bb5816e50 |
| D-156 | PASS | 4 | 0 | 2 | 12s | fcde94c9b |
| D-159 | FAIL | 3 | 2 | 0 | 8s | 5361829f4 |
| D-160 | FAIL | 3 | 6 | 0 | 90s | e6cdeb146 |
| D-163 | FAIL | 7 | 2 | 1 | 59s | ae046b31d |
| D-164 | FAIL | 12 | 29 | 0 | 74s | 34798c75c |
| D-165 | PASS | 36 | 0 | 0 | 2s | a2a866d62 |
| D-171 | PASS | 20 | 0 | 0 | 3s | 00df7f9f8 |
| D-172 | PASS | 57 | 0 | 0 | 13s | 8d63620dd |
| D-174 | FAIL | 28 | 1 | 1 | 28s | 177023cab |
| D-177 | FAIL | 35 | 1 | 2 | 41s | b722ac3cf |
| D-179 | FAIL | 34 | 2 | 0 | 6s | 814c8b66b |
| D-180 | TIMEOUT | 0 | 13 | 0 | 300s | c07e8689e |
| D-181 | FAIL | 27 | 1 | 0 | 47s | 6e6255c21 |
| D-182 | PASS | 25 | 0 | 0 | 1s | aeba3e429 |
| D-183 | FAIL | 12 | 1 | 0 | 2s | d4d37e8da |
| D-184 | FAIL | 25 | 3 | 1 | 107s | de2c52546 |
| D-189 | PASS | 17 | 0 | 0 | 38s | 1fa2c3396 |
| D-193 | PASS | 16 | 0 | 1 | 1s | 9d16d18bb |
| D-194 | FAIL | 10 | 1 | 2 | 1s | 40b43e6e2 |
| D-195 | FAIL | 7 | 1 | 0 | 49s | 33ee832ad |
| D-196 | PASS | 30 | 0 | 1 | 43s | 1c1c690c2 |
| D-197 | PASS | 0 | 0 | 2 | 0s | 56189b7da |
| D-198 | FAIL | 12 | 2 | 1 | 144s | 24314182f |
| D-200 | PASS | 10 | 0 | 1 | 60s | 681fac944 |
| D-201 | PASS | 15 | 0 | 1 | 10s | 8cdfab842 |
| D-203 | PASS | 25 | 0 | 0 | 7s | ab1491a10 |
| D-207 | PASS | 15 | 0 | 1 | 27s | 059602436 |
| D-209 | PASS | 15 | 0 | 2 | 36s | c7540d6c2 |
| D-211 | PASS | 6 | 0 | 0 | 33s | efbbf46a7 |
| D-212 | PASS | 18 | 0 | 0 | 10s | ff264915a |
| D-213 | FAIL | 8 | 1 | 0 | 40s | 66511bf11 |
| D-214 | PASS | 7 | 0 | 0 | 46s | 8d5409b44 |
| D-215 | PASS | 8 | 0 | 1 | 10s | 28693e558 |
| D-216 | PASS | 7 | 0 | 2 | 28s | 96faae3ba |
| D-217 | PASS | 11 | 0 | 4 | 97s | eb2c7b75e |
| D-218 | FAIL | 6 | 10 | 0 | 55s | e7789d60d |
| D-219 | FAIL | 173 | 1 | 4 | 63s | 1948fafab |
| D-221 | PASS | 4 | 0 | 4 | 1s | 4bfb745fc |
| D-223 | PASS | 11 | 0 | 0 | 1s | 5c5d4353d |
| D-224 | PASS | 7 | 0 | 0 | 158s | 84ff9f3b4 |
| D-226 | FAIL | 6 | 1 | 1 | 32s | c74d61fa8 |
| D-227 | FAIL | 3 | 1 | 0 | 1s | ccf3e3381 |
| D-228 | PASS | 13 | 0 | 0 | 2s | 08e1a9e2d |
| D-235 | FAIL | 32 | 2 | 0 | 5s | ee6b547c8 |
| D-236 | FAIL | 8 | 2 | 0 | 76s | 007af8d16 |
| D-242 | PASS | 30 | 0 | 3 | 8s | a9cbcad73 |
| D-244 | PASS | 4 | 1 | 0 | 4s | c7c0b563a |
| D-245 | FAIL | 6 | 1 | 1 | 192s | 39510b3ec |
| D-248 | PASS | 7 | 0 | 3 | 24s | 61d91456e |
| D-249 | FAIL | 0 | 10 | 4 | 3s | c352af163 |
| D-250 | FAIL | 0 | 7 | 1 | 3s | 8d4e194aa |
| D-251 | PASS | 9 | 0 | 0 | 21s | c4f0e01ff |
| D-252 | PASS | 7 | 0 | 3 | 44s | 9ef298bd3 |
| D-258 | PASS | 11 | 0 | 4 | 97s | 1b75b63dd |
| D-263 | PASS | 11 | 0 | 0 | 1s | cbed3cbcb |
| D-264 | PASS | 15 | 0 | 0 | 18s | 748b8a288 |
| D-266 | PASS | 12 | 0 | 0 | 1s | 95bebce2c |
| D-267 | PASS | 106 | 0 | 0 | 139s | 0d6605d77 |
| D-268 | PASS | 24 | 0 | 1 | 214s | 5ca108a52 |
| D-270 | PASS | 35 | 0 | 0 | 3s | 31bc04b98 |
| MAIN-CI-fail-cd682be20296 | FAIL | 0 | 1 | 0 | 2s | 1cecfc99c |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 2s | 1cecfc99c |
| REBRAND-oh-my-jet-1 | PASS | 6 | 0 | 2 | 6s | d09364d19 |
| SA-001 | PASS | 7 | 0 | 0 | 2s | d09364d19 |
| SA-008 | PASS | 7 | 0 | 0 | 44s | 1cecfc99c |
| SA-011 | PASS | 6 | 0 | 0 | 20s | 1cecfc99c |
| SA-013 | FAIL | 5 | 1 | 0 | 3s | 1cecfc99c |
| SA-015 | PASS | 11 | 0 | 0 | 4s | 81cc8329f |
| SA-016 | PASS | 6 | 0 | 0 | 12s | 1cecfc99c |
| SA-018 | PASS | 5 | 0 | 0 | 2s | d09364d19 |
| SA-039 | PASS | 7 | 0 | 0 | 3s | 1cecfc99c |
| SA-043 | PASS | 8 | 0 | 0 | 3s | 1cecfc99c |
| SA-058 | PASS | 5 | 0 | 0 | 2s | 5361829f4 |
| SA-060 | PASS | 31 | 0 | 0 | 61s | 897e591d1 |
| SA-060-swe-ommd-handoff-location-defect | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 D-034）） | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 0s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | PASS | 1 | 0 | 3 | 7s | 1e1c076a0 |
| SA-061 | PASS | 4 | 0 | 0 | 12s | 1e1c076a0 |
| SA-062 | PASS | 12 | 0 | 0 | 3s | d09364d19 |
| SA-063 | FAIL | 9 | 2 | 0 | 2s | 1e1c076a0 |
| SA-064 | PASS | 10 | 0 | 1 | 4s | 162060b06 |
| SA-065 | FAIL | 3 | 1 | 0 | 3s | 1e1c076a0 |
| SA-066 | PASS | 10 | 0 | 0 | 5s | d09364d19 |
| SA-067 | FAIL | 4 | 1 | 0 | 4s | 1e1c076a0 |
| SA-073 | PASS | 5 | 0 | 0 | 3s | 1e1c076a0 |
| SA-074 | PASS | 3 | 0 | 0 | 30s | 1e1c076a0 |
| SA-076 | PASS | 5 | 0 | 0 | 3s | 1e1c076a0 |
| SA-078 | PASS | 4 | 0 | 0 | 6s | d09364d19 |
| SA-079 | PASS | 2 | 0 | 0 | 3s | 1e1c076a0 |
| SA-081 | PASS | 8 | 0 | 0 | 4s | 5361829f4 |
| SA-082 | PASS | 11 | 0 | 0 | 10s | 5361829f4 |
| SA-083 | FAIL | 6 | 3 | 0 | 6s | f0c9a1edc |
| SA-084 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-085 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-065，驗收以 SA-065 為準）） | - | - | - | - | - |
| SA-086 | PASS | 13 | 0 | 0 | 6s | f0c9a1edc |
| SA-087 | FAIL | 7 | 2 | 0 | 1s | 2556cf894 |
| SA-088 | PASS | 12 | 0 | 0 | 2s | 2556cf894 |
| SA-089 | PASS | 20 | 0 | 0 | 6s | f18cb9c21 |
| SA-090 | PASS | 4 | 0 | 0 | 7s | 1e1c076a0 |
| SA-091 | PASS | 5 | 0 | 0 | 2s | 2556cf894 |
| SA-092 | FAIL | 28 | 2 | 0 | 43s | 71d36de8b |
| SA-093 | PASS | 40 | 0 | 0 | 10s | 8745cb9e5 |
| SA-094 | PASS | 2 | 0 | 6 | 1s | 1e1c076a0 |
| SA-095 | PASS | 6 | 0 | 0 | 30s | 1e1c076a0 |
| SA-096 | PASS | 10 | 0 | 0 | 50s | 1e1c076a0 |
| SA-097 | PASS | 1 | 0 | 5 | 1s | 2d8dc4be6 |
| SA-098 | PASS | 1 | 0 | 6 | 1s | 2d8dc4be6 |
| SA-099 | PASS | 4 | 0 | 1 | 1s | 2d8dc4be6 |
| SA-100 | PASS | 11 | 0 | 0 | 41s | cc8abc6cf |
| SA-101 | PASS | 5 | 0 | 0 | 4s | 2d8dc4be6 |
| SA-102 | PASS | 6 | 0 | 1 | 2s | d09364d19 |
| SA-103 | PASS | 6 | 0 | 0 | 14s | 2d8dc4be6 |
| SA-104 | PASS | 8 | 0 | 0 | 18s | 2d8dc4be6 |
| SA-105 | PASS | 8 | 0 | 0 | 2s | 2d8dc4be6 |
| SA-107 | PASS | 2 | 0 | 2 | 1s | 27c6540ef |
| SA-110 | PASS | 13 | 0 | 1 | 41s | 2d8dc4be6 |
| SA-111 | PASS | 9 | 0 | 0 | 210s | 00ce63d8b |
| SA-113 | PASS | 11 | 0 | 0 | 1s | 2d8dc4be6 |
| SA-114 | PASS | 6 | 0 | 0 | 96s | c255723cb |
| SA-117 | PASS | 14 | 0 | 0 | 3s | d09364d19 |
| SA-118 | FAIL | 15 | 7 | 0 | 57s | 341e47786 |
| SA-119 | FAIL | 23 | 1 | 0 | 4s | 234005d5f |
| SA-121 | PASS | 6 | 0 | 0 | 32s | 2d8dc4be6 |
| SA-124 | PASS | 6 | 0 | 0 | 1s | 2d8dc4be6 |
| SA-130 | PASS | 6 | 0 | 0 | 33s | 2d8dc4be6 |
| SA-131 | PASS | 6 | 0 | 1 | 16s | d09364d19 |
| SA-133 | FAIL | 7 | 1 | 0 | 66s | ff14e56ec |
| SA-134 | FAIL | 11 | 3 | 0 | 22s | 2d8dc4be6 |
| SA-137 | FAIL | 5 | 1 | 0 | 60s | a5b12b4c4 |
| SA-142 | PASS | 8 | 0 | 0 | 3s | b7514cb36 |
| SA-153 | FAIL | 34 | 2 | 1 | 33s | 9c85f26d5 |
| SA-172-19 | PASS | 12 | 0 | 0 | 3s | 3fac5e7f2 |
| SA-172 | FAIL | 21 | 3 | 0 | 6s | 4b72bb84a |
| SA-173 | FAIL | 63 | 12 | 1 | 79s | 37fbb337a |
| SA-175 | PASS | 43 | 0 | 1 | 8s | 8ea2f0ef0 |
| SA-176 | PASS | 16 | 0 | 0 | 28s | 21837f2a9 |
| SA-180 | FAIL | 10 | 3 | 0 | 232s | a8088f6f2 |
| SA-184 | FAIL | 23 | 2 | 1 | 28s | 0ae7f6c17 |
| SA-196 | PASS | 21 | 0 | 0 | 142s | b7514cb36 |
| SA-197 | FAIL | 18 | 2 | 1 | 27s | d861fa742 |
| SA-200 | FAIL | 11 | 6 | 0 | 72s | b4cede656 |
| SA-201 | FAIL | 12 | 4 | 0 | 21s | b7514cb36 |
| SA-202 | PASS | 12 | 0 | 2 | 9s | b7514cb36 |
| SA-203 | TIMEOUT | 17 | 4 | 0 | 307s | fb545905c |
| SA-204 | SKIP（.regress-skip：任務作廢（backlog SA-204 列）） | - | - | - | - | - |
| SA-205 | PASS | 2 | 0 | 1 | 5s | b7514cb36 |
| SA-206 | PASS | 2 | 0 | 2 | 1s | b7514cb36 |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 1s | f752a5856 |
| SA-207 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-103）） | - | - | - | - | - |
| SA-209-swe-ommd-edit-failure-defect | PASS | 12 | 0 | 1 | 1s | 3d9bf9e76 |
| SA-210-resume | PASS | 3 | 0 | 0 | 30s | 46b3c1aa2 |
| SA-210 | FAIL | 16 | 1 | 1 | 29s | b68c565e0 |
| SA-210-turn | PASS | 31 | 0 | 0 | 68s | f0c9a1edc |
| SA-211 | PASS | 4 | 0 | 0 | 2s | b7514cb36 |
| SA-212 | FAIL | 4 | 2 | 0 | 81s | b7514cb36 |
| SA-213 | FAIL | 20 | 2 | 0 | 5s | 6691f69f2 |
| SA-214 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-197，驗收以 SA-197 為準）） | - | - | - | - | - |
| SA-215 | PASS | 7 | 0 | 0 | 0s | 5a4ba6f68 |
| SA-216 | PASS | 5 | 0 | 0 | 24s | b7514cb36 |
| SA-217 | PASS | 11 | 0 | 1 | 1s | 96f2a0a56 |
| SA-220 | FAIL | 1 | 8 | 0 | 4s | b7514cb36 |
| SA-221 | PASS | 9 | 0 | 0 | 36s | b7514cb36 |
| SA-238 | PASS | 11 | 0 | 0 | 5s | f0c9a1edc |
| SA-240 | SKIP（.regress-skip：任務 Rejected（冒用品牌，不實作）） | - | - | - | - | - |
| SA-242 | FAIL | 8 | 1 | 0 | 2s | 897e591d1 |
| SA-245 | PASS | 0 | 0 | 2 | 1s | b383e1d99 |
| SA-248 | PASS | 0 | 0 | 3 | 1s | f752a5856 |
| SA-249 | PASS | 8 | 0 | 0 | 1s | b383e1d99 |
| SA-250 | PASS | 8 | 0 | 0 | 8s | 0bc245694 |
| SA-251 | PASS | 3 | 0 | 0 | 14s | 9db671a54 |
| SA-252 | PASS | 4 | 0 | 0 | 2s | 162060b06 |
| SA-253 | FAIL | 16 | 1 | 1 | 33s | 1de6f8fde |
| SA-254 | PASS | 18 | 0 | 0 | 3s | 3d9bf9e76 |
| SA-255 | FAIL | 8 | 1 | 0 | 10s | b68c565e0 |
| SA-258 | PASS | 0 | 0 | 2 | 1s | 33f0a0b53 |
| SA-261 | PASS | 9 | 0 | 0 | 4s | b383e1d99 |
| SA-267 | PASS | 9 | 0 | 0 | 16s | a5afa961b |
| SA-271 | FAIL | 0 | 2 | 0 | 61s | b383e1d99 |
| SA-272 | PASS | 6 | 0 | 1 | 4s | 7d3be6c6b |
| SA-273 | PASS | 11 | 0 | 0 | 1s | b383e1d99 |
| SA-294 | PASS | 12 | 0 | 0 | 40s | b383e1d99 |
| SA-305 | SKIP（.regress-skip：真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）） | - | - | - | - | - |
| SA-311 | PASS | 8 | 0 | 1 | 2s | defa46c9f |
| SA-313 | PASS | 4 | 0 | 0 | 1s | 03cd863c5 |
| SA-314 | FAIL | 15 | 1 | 0 | 3s | 39b7c9ddb |
| SEC-ommd-env | PASS | 6 | 0 | 0 | 61s | 023e3f5e3 |

## 失敗明細
### D-020（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-020-2387062；0.0.0-main.ge2786c91f (oh my jet)
INFO 3a （D-167，不計分）成立=False；非 TTY -p \xff\xfe\xe4\xb8\xad、stdin=空 → rc=101、送出請求 0 則；stderr：thread 'main' (2387193) panicked at /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/env.rs:877:51: called `Result::unwrap()` on an `Err` value: "\xFF\xFE中" note: run with `RUST_BACKTRACE=1` environment va
INFO 3b （D-167，不計分）成立=False；非 TTY -p、stdin=514120e4b80a → rc=2、送出請求 0 則；stderr：ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)
PASS 3c 非 TTY --interactive、stdin=e4b80a51412d4e4558540a → rc=1、送出請求 0 則；stderr：Error reading input: stream did not contain valid UTF-8
PASS 2a 啟動前 IUTF8=False，出現提示後 IUTF8=True
PASS 3d 對照：同一路徑輸入合法 UTF-8 → rc=0、stub 收到='QA 中文'
PASS 1c issue #3 原步驟（啟動時無 IUTF8，輸入「中」、退格、再輸入 QA-BS）→ stub 收到='QA-BS'、rc=0
PASS 1b 輸入 e4b8ad7f0a（當下 IUTF8=False）→ 工作階段存活=True、有警告=False（不計分）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-bs'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
FAIL 1a 輸入 e4b80a（當下 IUTF8=True）→ 工作階段存活=True、有警告=False（必須有）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-raw'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 2b tcsetattr 注入失敗（['2388789 ioctl(0, TCSETS2, {c_iflag=ICRNL|IXON|IUTF8, c_oflag=NL0|CR0|TAB0|BS0|VT0|FF0|OPOST|ONLCR, c_cflag=B38400|CS8|）→ IUTF8=False，仍可輸入，stub 收到='QA-INJ'、rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-020-2387062
```
### D-023（FAIL，exit 1）
```
  |   ⎿  QA-P2
  | ● Bash(echo QA-P3)
  |   ⎿  QA-P3
  | ● STUB-DONE
  | ✻ Aligned for 0s · done 4:12 AM
  | ❯ y
  | ● STUB-DONE
  | ✻ Soared for 0s · done 4:12 AM
  | ❯ y
  | ● STUB-DONE
  | ✻ Taxied for 0s · done 4:12 AM
  | ❯ y
  | ● STUB-DONE
  | ✻ Mapped for 0s · done 4:13 AM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-023-2392526/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-023-2392526
```
### D-044（FAIL，exit 1）
```
  stub=http://127.0.0.1:42763；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/D-044-home；0.0.0-main.ge2786c91f (oh my jet)
PASS 1 字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=["Trusted repo: github.com/acme"]、soft_deny=["Never push to main"]
PASS 1b 啟動（-p）無 autoMode/invalid type/AutoModeRule 警告
PASS 2 舊格式讀入無警告並轉字串：allow=["bash:ls: list files（tool=bash, pattern=ls *）"] hard_deny=["no-rmrf（tool=bash）"]
  #3 auto-mode config stderr：<空>；-p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3 壞元素 42 只略過：allow=["bash:ls（tool=bash, pattern=ls *）","Read files"] soft_deny=["Keep me"]；警告 1 筆：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3b 負向對照 autoMode="oops" → -p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/D-044-home/.ommd/settings.json：autoMode：必須是 JSON 物件，已略過
PASS 4 defaults 四分類皆字串陣列（共 5 條）；--label rm 剩 2 條且皆含 rm；config 舊格式輸入輸出為字串：["x（tool=read）"]
PASS 5 critique 請求內含字串規則 "soft_deny": ["D044-UNIQUE-SOFTDENY-RULE"]，輸出 D044-CRITIQUE-OK
  #6 分類器請求 1 次；含使用者規則的分類器請求 0 次；任何請求含規則 0 次；輸出：ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
FAIL 6 auto mode 分類器被呼叫 1 次，但請求不含任何使用者 autoMode 規則（規則在執行期不生效）
```
（D-044 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### D-057（FAIL，exit 1）
```
INFO cc 對照：不帶旗標 → 檔案寫出=否｜tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d057/run-3y6x5K/proj/d057-c.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (」
    [c] rc=0 主請求=2 分類器請求=0 tool_use=write tool_result=「{"success":true} 」
      | D057-DONE
PASS c acceptEdits：cwd 內 Write（write）放行，檔案內容 D057（對照組未寫出）｜tool_result=「{"success":true} 」
== e 互動模式（PTY）--permission-mode plan：狀態行
    [e] 審批提示：「Plan mode: write operatio」（回 n）
    [e] 狀態行：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle)✻ Routed for 1s · done 4:21 AM
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d057/run-3y6x5K/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d057/run-3y6x5K/proj/d057-e.txt: Plan mode: writ」
    [ec] 審批提示：「Manual mode: per-call approval re
」（回 n）
    [ec] 狀態行：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle)✻ Plotted for 1s · done 4:21 AM
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d057/run-3y6x5K/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d057/run-3y6x5K/proj/d057-e.txt: Manual mode: pe」
PASS e1 互動狀態行顯示 plan：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle)✻ Routed for 1s · done 4:21 AM
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
」（對照不帶旗標：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle)✻ Plotted for 1s · done 4:21 AM
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
」）
PASS e2 互動 --permission-mode plan 實際生效：Write 審批理由「Plan mode: write operatio」（不帶旗標為「Manual mode: per-call approval re
」），回 n 後未寫檔；與 -p b1 同為 Plan mode 理由（-p 無法詢問、直接拒絕）｜tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d057/run」
INFO e3 /status 模式列：plan 旗標「/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d057/run-3y6x5K/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；不帶旗標「/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d057/run-3y6x5K/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」
== 疑點觀察（不判）
INFO D-073 -p 的 stderr 印「tool calls denied by default」的案：（a／c 實際已放行）
    [x70] rc=0 主請求=2 分類器請求=0 tool_use=bash tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」
      | D057-DONE
INFO D-070 settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 0 次、Bash 執行=是
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d057/run-3y6x5K/out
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
（D-079 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 f0ae01771 曾 PASS，仍算新失敗）
### D-081-ext（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d081x-042342-2730214；stub=http://127.0.0.1:42945；0.0.0-main.ge2786c91f (oh my jet)
  X1 互動 PTY 轉錄：4 次回覆標記；stub POST 2 筆
  X1 payload：session_id=751f7e31-b796-4ba7-aa2e-119d31f8bfc5、cost.total_cost_usd=0.019852800000000004、cost.total_api_duration_ms=0、context_window.total_input_tokens=1500
  X1 ommd usage（同會話）：Estimated cost $0.0198；  總輸入 tokens：3008|  總輸出 tokens：600|
FAIL X1 statusLine payload cost.total_cost_usd=0.019852800000000004；ommd usage 花費 $0.0198；不一致或為零
FAIL X1-dur cost.total_api_duration_ms=0，應為非零
  X2 result：session_id=289d8241-0f08-45fa-88d1-c47cc43c6f01、total_cost_usd=0.009900000000000003、usage.input=1500、usage.output=300；stderr 末行：[2m2026-12-25T20:23:55.503551Z[0m [35mTRACE[0m [2mmio::poll[0m[2m:[0m deregistering event source from poller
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
  stub=http://127.0.0.1:45309；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/D-084-home-042448-2764435；0.0.0-main.ge2786c91f (oh my jet)
  [R] rc=0 子代理請求=2 tools=["grep","read"] model=moda-d084 marked=no fallback=0 子代理tool_result=true|No such tool available: bash. bash is disabled for this session, in subagents as well as here. 主代理tool_result=false|{"agent_type":"reviewer","output":"SUB-DONE-D084","status":"completed","subagent_id":"9233bb62-986c-57db-1314-3bd58213c5e9"}
  [L] rc=0 子代理請求=2 tools=["read"] model=moda-d084 marked=no fallback=0 子代理tool_result=true|No such tool available: bash. bash is disabled for this session, in subagents as well as here. 主代理tool_result=false|{"agent_type":"lc","output":"SUB-DONE-D084","status":"completed","subagent_id":"0df98555-180f-b789-1080-e63b519b8ea4"}
  [P] rc=0 子代理請求=2 tools=["bash","read"] model=moda-d084 marked=yes fallback=0 子代理tool_result=false|{"status":0,"stderr":"","stdout":""} 主代理tool_result=false|{"agent_type":"cc","output":"SUB-DONE-D084","status":"completed","subagent_id":"07d7f2ac-b6d0-5e5b-836a-d09a8a3c7952"}
  [U] rc=0 子代理請求=2 tools=["Agent","EnterWorktreeTool","ExitWorktreeTool","Skill","bash","create_subagent","edit","get_subagent","glob","grep","list_subagents","memory","read","terminate_subagent","todowrite","webfetch","write"] model=moda-d084 marked=yes fallback=0 子代理tool_result=false|{"status":0,"stderr":"","stdout":""} 主代理tool_result=false|{"agent_type":"nt","output":"SUB-DONE-D084","status":"completed","subagent_id":"43cb9300-5756-6831-3a55-0ab1a3910ff9"}
  [E] rc=0 子代理請求=2 tools=["glob","grep","read"] model=moda-d084 marked=no fallback=0 子代理tool_result=true|No such tool available: bash. bash is disabled for this session, in subagents as well as here. 主代理tool_result=false|{"agent_type":"explorer","output":"SUB-DONE-D084","status":"completed","subagent_id":"1d76194d-f61b-e68d-7fec-35e7424ed19a"}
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-086-2767186；0.0.0-main.ge2786c91f (oh my jet)
PASS 1a -p：自帶 approved:true，模型主動呼叫仍未執行 command（tool_result：['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']）；stderr：[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：evil；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
PASS 1b 互動：先詢問，回答前 command 未執行；畫面：此專案的 .mcp.json 有新的 MCP 伺服器：'evil'（stdio） command：python3 args[0]：-I args[1]：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-086-2767186/srv.py args[2]：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-086-2767186/no/spawn-evil args[3]：evil [y] 使用此伺服器 [a] 使用本專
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
PASS 5a reset「已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-086-2767186/reset/home/.ommd.json）。」：只清 .mcp.json 列出的名稱，其他名稱與鍵保留、.mcp.json 未變：~/.ommd.json={"disabledMcpjsonServers": ["other2"], "enabledMcpjsonServers": ["other"], "permissions": {"allow": ["Read"]}, "qaKeep": {"x": 1}}、settings.local.json={"disabledMcpjsonServers": ["other2"], "enabledMcpjsonServers": ["other"], "permissions": {"allow": ["Read"]}, "qaKeep": {"x": 1}}
PASS 5b reset 後回到未核准：[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：aa, bb；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
PASS 6a 進版控的 .claude/settings.json 自帶 enabledMcpjsonServers：-p 已執行 command=False、tool_result=['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
PASS 6b 同上、互動模式：有詢問=True、回答前已執行=False、答 n 後已執行=False、tool_result=['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-086-2767186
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
    | · Assembling…❯    ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
    | ● ok-d089-anthropic
    | ❯   ⏸ manual mode on (shift+tab to cycle)
    | ✻ Drafted for 0s · done 4:25 AM
    | /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d089ui-042534-2793536/proj  probe  moda  ctx 2%───────────────────────────────────────────────────────────────────────────────────────────
FAIL U1 互動 TUI 畫面無 moda-reason-d089；請求路徑 v1/messages=1 chat/completions=0
  U5 subagent create 輸出（非警告行）：Created subagent: 73525923-2c49-f2a2-b23d-71d1732992de|；id=73525923-2c49-f2a2-b23d-71d1732992de
  U5 send（非警告行）：Error: Subagent not found: 73525923-2c49-f2a2-b23d-71d1732992de；請求路徑 v1/messages=0 chat/completions=0；status（非警告行）：Subagent not found: 73525923-2c49-f2a2-b23d-71d1732992de|
  U5 moda-reason 出現於輸出：0
INFO U5 subagent 路徑：send 後請求路徑 v1/messages=0 chat/completions=0；status 不列出對話內容，無 thinking 出口可觀察（記錄，不判定）
  （判定交 PM；本腳本只記錄是否出現 moda-reason-d089）
```
（D-089-moda-ui 尚未驗收通過，不擋正式版）
### D-094（FAIL，exit 1）
```
INFO AC-115-09c-p/cmd/tool 工具清單（stub 收到）=['mcp__hb__ping']；工具呼叫結果=[('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her')]
FAIL AC-115-09c-p/call -p 呼叫 mcp__hb__ping=No such tool available: mcp. mcp is disabled for this session, in subagents as w；呼叫 mcp__ha__ping（已拒絕）錯誤=True；工具清單（stub 收到）=['mcp__hb__ping']
INFO FR-115-10/dot 規則 https://staging.example.com/* 對 https://staging.example.com./api（預期隱藏）：隱藏
PASS AC-115-11/9-managed serverCommand ["${TOOL_DIR}/server"]，TOOL_DIR 來自 managed → 隱藏 ['srv']、列出 ['other']；預期隱藏 ['srv']；rc=0
PASS AC-115-10/2-1 規則 https://staging.example.com:443/api：隱藏 ['https://staging.example.com./api', 'https://staging.example.com/api', 'https://staging.example.com/api?x=1', 'https://staging.example.com:443/api', 'https://x:y@staging.example.com/api', 'https://x@staging.example.com/api']；基準 https://H/api 隱藏 ['https://staging.example.com./api', 'https://staging.example.com/api', 'https://staging.example.com/api?x=1', 'https://staging.example.com:443/api', 'https://x:y@staging.example.com/api', 'https://x@staging.example.com/api']；相同=True
PASS AC-115-11/9-user serverCommand ["${TOOL_DIR}/server"]，TOOL_DIR 來自 user → 隱藏 ['srv']、列出 ['other']；預期隱藏 ['srv']；rc=0
PASS AC-115-11/9-project serverCommand ["${TOOL_DIR}/server"]，TOOL_DIR 來自 project → 隱藏 []、列出 ['other', 'srv']；預期隱藏 []；rc=0
PASS AC-115-10/2-2 規則 https://staging.example.com./api：隱藏 ['https://staging.example.com./api', 'https://staging.example.com/api', 'https://staging.example.com/api?x=1', 'https://staging.example.com:443/api', 'https://x:y@staging.example.com/api', 'https://x@staging.example.com/api']；基準 https://H/api 隱藏 ['https://staging.example.com./api', 'https://staging.example.com/api', 'https://staging.example.com/api?x=1', 'https://staging.example.com:443/api', 'https://x:y@staging.example.com/api', 'https://x@staging.example.com/api']；相同=True
PASS AC-115-10/10-3 規則 https://staging.example.com：隱藏 ['https://staging.example.com', 'https://staging.example.com/api', 'https://staging.example.com/api/v2']；預期隱藏 ['https://staging.example.com', 'https://staging.example.com/api', 'https://staging.example.com/api/v2']；基準全列出=True rc=0
PASS AC-115-10/10-4 規則 https://staging.example.com/：隱藏 ['https://staging.example.com', 'https://staging.example.com/']；預期隱藏 ['https://staging.example.com', 'https://staging.example.com/']；基準全列出=True rc=0
PASS AC-115-11p/7 規則 http://${MCP_HOST}:43491/*，['project']（-p）：-p 載入的 server（stderr loaded 行）=['a', 'b', 'ok']；預期載入 ['a', 'b', 'ok']；rc=0
INFO AC-115-11p/7/tool 工具清單（stub 收到）=[]；工具呼叫結果=[('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her'), ('錯誤', 'No such tool available: mcp. mcp is disabled for this session, in subagents as well as her')]
PASS AC-115-10/10-5 規則 https://staging.example.com/api：隱藏 ['https://staging.example.com/api', 'https://staging.example.com/api#f', 'https://staging.example.com/x/../api']；預期隱藏 ['https://staging.example.com/api', 'https://staging.example.com/api#f', 'https://staging.example.com/x/../api']；基準全列出=True rc=0
PASS AC-115-10/10-6 規則 https://staging.example.com/api?x=1：隱藏 ['https://staging.example.com/api?x=1']；預期隱藏 ['https://staging.example.com/api?x=1']；基準全列出=True rc=0
PASS AC-115-10/10-7 規則 https://staging.example.com/api/*：隱藏 ['https://staging.example.com/api/v2']；預期隱藏 ['https://staging.example.com/api/v2']；基準全列出=True rc=0
PASS AC-115-10/10-8 規則 https://*.example.com:8443/*：隱藏 ['https://a.example.com:8443/api']；預期隱藏 ['https://a.example.com:8443/api']；基準全列出=True rc=0
PASS AC-115-10/10-9 規則 https://*.example.com:443/*：隱藏 ['https://a.example.com/api', 'https://a.example.com:443/api', 'https://a.example.com:8443/api']；預期隱藏 ['https://a.example.com/api', 'https://a.example.com:443/api', 'https://a.example.com:8443/api']；基準全列出=True rc=0
PASS AC-115-10/10-10 規則 *://staging.example.com/*：隱藏 ['http://staging.example.com/api', 'https://staging.example.com/api']；預期隱藏 ['http://staging.example.com/api', 'https://staging.example.com/api']；基準全列出=True rc=0
PASS 補1 被 serverCommand 拒絕的 server 是否被啟動=False；無規則對照=True；拒絕時模型收到「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-094-2808258
```
### D-095（FAIL，exit 1）
```
PASS 3/sweep/terminate_subagent permissions.deny [terminate_subagent] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/todowrite permissions.deny [todowrite] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/webfetch permissions.deny [webfetch] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/write permissions.deny [write] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/sendmessage permissions.deny [sendmessage] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/SendMessage permissions.deny [SendMessage] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/disallowed/create_subagent --disallowed-tools create_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/get_subagent --disallowed-tools get_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/terminate_subagent --disallowed-tools terminate_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/list_subagents --disallowed-tools list_subagents：仍提供給模型=False；警告=False
PASS 3/disallowed/SendMessage --disallowed-tools SendMessage：仍提供給模型=False；警告=False
PASS 2/tui-out 互動 default，path 進入庫外 worktree：詢問，詢問次數 1；答 n 後 worktree 數 3
PASS 2/tui-rm 互動 default，有未追蹤檔案的 remove 加 discard_changes：詢問，詢問次數 1；答 n 後檔案保留 worktree 數 4
SKIP 2/changed-plan：plan 模式阻擋 Write，-p 無法在 worktree 製造未追蹤檔案；無法實測（環境限制）
INFO 3/create_subagent --disallowed-tools create_subagent：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [*]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [create_subagent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [Agent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 工具 模型實際收到的內建工具：['Agent', 'EnterPlanMode', 'EnterWorktreeTool', 'ExitPlanMode', 'ExitWorktreeTool', 'ListMcpResourcesTool', 'ReadMcpResourceTool', 'Skill', 'bash', 'create_subagent', 'edit', 'get_subagent', 'glob', 'grep', 'list_subagents', 'mcp__qa__ping', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-095-2811990
```
### D-095-supp（FAIL，exit 1）
```
INFO 20/default-p-tools 預設集合（無 --tools、無 settings.tools）送給模型的工具：['Agent', 'EnterWorktreeTool', 'ExitWorktreeTool', 'Skill', 'bash', 'create_subagent', 'edit', 'get_subagent', 'glob', 'grep', 'list_subagents', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write']
PASS 20/default-p 預設集合 -p：四個名稱提供給模型=[]；呼叫結果 AskUserQuestion「No such tool available: AskUserQuestion. AskUserQuestion is disabled f」 | ToolSearch「No such tool available: ToolSearch. ToolSearch is disabled for this se」 | SendMessage「No such tool available: SendMessage. SendMessage is disabled for this 」 | ListAgents「No such tool available: ListAgents. ListAgents is disabled for this se」
FAIL 20/cli-p20-cli-three --tools AskUserQuestion,ToolSearch,ListAgents -p：rc=0；；送給模型=[]
PASS 8/plan-discard-p plan 模式 remove（-p，discard_changes=True，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=None；ExitWorktree「Execute tool: ExitWorktreeTool: Plan mode: write operations require approval before execution. The worktree has 1 uncommitted file. Removing it will discard this work permanently. — this call needs approval, but no permi」；移除=False；未追蹤檔保留=True；worktree 數 3→3
FAIL 20/cli-p20-cli-sendmessage --tools SendMessage -p：rc=0；；送給模型=['sendmessage']
PASS 8/plan-nodiscard-p plan 模式 remove（-p，discard_changes=False，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=None；ExitWorktree「{"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, or use action \"keep\" to keep the worktr」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 20/tui-AskUserQuestion 預設集合互動 Manual 呼叫 AskUserQuestion：提供給模型=False；不詢問；結果「No such tool available: AskUserQuestion. AskUserQuestion is disabled for this session, in subagents as well as here.」
PASS 20/tui-SendMessage 預設集合互動 Manual 呼叫 SendMessage：提供給模型=False；不詢問；結果「No such tool available: SendMessage. SendMessage is disabled for this session, in subagents as well as here.」
PASS 20/tui-ToolSearch 預設集合互動 Manual 呼叫 ToolSearch：提供給模型=False；不詢問；結果「No such tool available: ToolSearch. ToolSearch is disabled for this session, in subagents as well as here.」
INFO 20/settings-three-p-requests 請求數=5；各請求工具清單=[[], [], [], [], []]
PASS 20/settings-three-p user settings tools=['AskUserQuestion', 'ToolSearch', 'ListAgents'] -p：提供給模型=[]；結果 No such tool available: AskUserQuestion. AskUserQuestion is disabled for this se | No such tool available: ToolSearch. ToolSearch is disabled for this session, in | No such tool available: SendMessage. SendMessage is disabled for this session, i | No such tool available: ListAgents. ListAgents is disabled for this session, in
INFO 20/settings-send-p-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-p user settings tools=['SendMessage']（條件成立）-p：提供給模型=['sendmessage']；（-p）；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 8/plan-nodiscard-tui plan 模式 remove（互動，discard_changes=False，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=0；ExitWorktree「{"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, or use action \"keep\" to keep the worktr」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 8/plan-discard-tui-n plan 模式 remove（互動，discard_changes=True，互動答=n）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「Permission denied (deny) for tool ExitWorktreeTool: Execute tool: ExitWorktreeTool: Plan mode: write operations require approval before execution. The worktree has 1 uncommitted file. Removing it will discard this work p」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 20/tui-ListAgents 預設集合互動 Manual 呼叫 ListAgents：提供給模型=False；不詢問；結果「No such tool available: ListAgents. ListAgents is disabled for this session, in subagents as well as here.」
PASS 8/plan-discard-tui-y plan 模式 remove（互動，discard_changes=True，互動答=y）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「{"deleted_branch":"worktree-nm8","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-095-supp-2822088/s8-plan-discard-tui-y/proj; removed worktree: /home/ubuntu/Workspace/」；移除=True；未追蹤檔保留=False；worktree 數 3→2
INFO 20/settings-send-tui-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-tui user settings tools=['SendMessage']（條件成立）互動 Manual：提供給模型=['sendmessage']；不詢問；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-095-supp-2822088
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
PASS 1-互動 互動模式：model=['m-user']、使用者層 acceptEdits 保留（寫檔不詢問）=True
INFO x3 settings env 只放在 user 層（無其他層）：OMMD_MODEL 生效=True、bash 看得到自訂變數=False
INFO x3 settings env 只放在 project 層（無其他層）：OMMD_MODEL 生效=False、bash 看得到自訂變數=False
INFO x3 settings env 只放在 managed 層（無其他層）：OMMD_MODEL 生效=True、bash 看得到自訂變數=False
INFO x4 ~/.claude/settings.json 的 env.OMMD_MODEL＋專案層只有 mcpEventSubscriptions：model=['m-claude_user']
FAIL 5-互動 互動 --safe-mode：放行 ['local', 'project', 'user']、詢問 0 次（皆答 n）、hooks []（工具呼叫 3 次）
SKIP 5-未信任 這個版本沒有資料夾信任（D-114）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-096-2824347
```
（D-096 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 207bbcf86 曾 PASS，仍算新失敗）
### D-105（FAIL，exit 1）
```
PASS a18a ran=False ncls=1 msg=True
PASS a18b ran=False ncls=3 msg=True
PASS a19 ran=False ncls=2 sec=30.1 第二次請求起算 30.0
FAIL a20 classifier_thinking=[False] main_thinking=[True, False] main_trs=[0, 1]
PASS a21 log_has={'attempt=1': True, 'attempt=2': True, 'error=empty_response': True, 'thinking_chars=': True} thinking_in_log=False
  [a11a] rc=0 sec=0.2 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798230507314ms] classifier_request_allow session=8fa2a2c3-7e91-452d-9d95-f2f8890b1901 model=d105-model attempt=2 duration_ms=4\n'
  [a11b] rc=0 sec=0.2 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798230507297ms] classifier_request_allow session=7be6fbb0-8001-4dc7-805d-7029b186710a model=d105-model attempt=2 duration_ms=4\n'
  [a11c] rc=0 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798230507256ms] classifier_request_allow session=245abbc6-b1d9-4b56-9129-21cbb30c3780 model=d105-model attempt=2 duration_ms=2\n'
  [a12] rc=None sec=10.2 ncls=2 cls_t=[1.5, 1.5] out='───────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d105-AL0jes/a12/proj  probe  d105-model  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)'
  [a13] rc=1 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a14i] rc=None sec=10.2 ncls=2 cls_t=[1.5, 1.5] out='──────────────────/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d105-AL0jes/a14i/proj  probe  d105-model  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)'
  [a14p] rc=1 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a15] rc=0 sec=0.1 ncls=1 cls_t=[0.1] out='bash args={command,description}\n[1798230507352ms] classifier_request_deny session=7d4536d1-8273-4802-8970-08677b369241 model=d105-model attempt=1 duration_ms=3\n'
  [a16] rc=0 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='bash args={command,description}\n[1798230507444ms] classifier_request_deny session=3af8e6bd-a0f4-42c4-a9c2-c521d810a764 model=d105-model attempt=2 duration_ms=1\n'
  [a18a] rc=1 sec=0.1 ncls=1 cls_t=[0.1] out='verify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：輸出達上限。請提高 OMMD_MAX_TOKENS，或移除該設定。 動作：bash(touch m1)。錯誤：response reached the output token limit\n'
  [a18b] rc=1 sec=0.7 ncls=3 cls_t=[0.1, 0.1, 0.7] out='n bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：服務不可用。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：service unavailable\n'
  [a18b0] rc=1 sec=30.1 ncls=7 cls_t=[0.1, 0.1, 0.7, 1.8, 4.2, 8.5, 16.7] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a19] rc=1 sec=30.1 ncls=2 cls_t=[0.1, 0.1] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a20] rc=0 sec=0.1 ncls=1 cls_t=[0.1] out='ash args={command,description}\n[1798230587988ms] classifier_request_allow session=049488d9-0f6e-44ca-a2fc-7d4957b1129d model=d105-model attempt=1 duration_ms=1\n'
  [a21] rc=1 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
```
（D-105 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 92 行），只標 Redo，不擋正式版）
### D-106（FAIL，exit 143）
```
PASS AC-168-24-402 402：請求 1、首次即回報
PASS AC-168-24-403 403：請求 1、首次即回報
PASS AC-168-24-404 404：請求 1、首次即回報
PASS AC-168-24-xsr429 429 + x-should-retry: false：請求 1
PASS AC-168-24-xsr503 503 + x-should-retry: false：請求 1
PASS AC-168-24-tls TLS 憑證驗證失敗：未送達 stub（請求 0；握手即失敗）、無重試提示、rc≠0。注意：TLS 失敗發生在 HTTP 之前，stub 計數為 0，非 1
PASS AC-168-25a 額度用盡欄位：請求 1、不重試
PASS AC-168-25b 額度用盡欄位：請求 1、不重試
PASS AC-168-25c 額度用盡欄位：請求 1、不重試
PASS AC-168-25d 額度用盡欄位：請求 1、不重試
PASS AC-168-25e 429 本文只有 message 提到額度：視為暫時性，請求 2、成功
PASS AC-168-27 前 30 秒皆 429、之後 200：回合正常完成（自首次請求起 35.469s）
PASS AC-168-28a -p：stderr 含原因、秒數與 attempt x/y
PASS AC-168-28b json：stdout 為單一合法 JSON 物件，提示在 stderr
PASS AC-168-28c stream-json：stdout 無新增事件（無 api_retry）、stdout 全為合法 JSON 行、提示在 stderr
PASS AC-168-28i 互動模式：等待時畫面出現 retrying 提示
PASS AC-168-29-TERM -p 等待中 SIGTERM：77ms 內以 rc=1 結束，之後請求數不變（1）
PASS AC-168-29-INT -p 等待中 SIGINT：71ms 內以 rc=1 結束，之後請求數不變（1）
Terminated                 bash "$0" "$@"
STOP HOME-GUARD 收到 SIGTERM，已停止指令並完成比對
```
### D-114（TIMEOUT，exit 124）
```
PASS AC-293-15 ommd --background（無終端機）：結束碼 1、FR-293-04 錯誤=True、無新背景工作階段=True（stderr：Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-230918720/ac15/proj Run ommd in a terminal there once and choose Yes, or add …）
PASS AC-293-16 --worktree 未信任 repo 選 No：對話框在建立前出現=True、結束碼 1、worktree 與分支未變=True
PASS AC-293-17 未信任：未信任互動停在對話框=True 標記不存在=True；未信任 -p 標記不存在=True。已信任專案層（逐一詢問、回答前不存在；-p 略過）：.claude/settings.json 詢問=True 回答前不存在=True -p 不存在=True；.claude/settings.local.json 詢問=True 回答前不存在=True -p 不存在=True；ommd.json 詢問=True 回答前不存在=True -p 不存在=True。使用者層：無詢問=True、標記存在=True
PASS AC-293-18 對話框前送 ↓⏎：對話框=True、未同意（仍停留）=True、清單未變=True；No 按 ↑⏎：結束碼 1、未記錄=True
PASS AC-293-19 資料夾名含 ESC 控制序列：對話框=True、原始 ESC 未原樣輸出=True、路徑以跳脫後文字顯示=True
PASS AC-293-20 --max-turns 1：結束碼 2、對話框=False、訊息「Error: --max-turns is only supported with --print (-p). Use 'ommd -p "<prompt>" --max-turns N' or set OMMD_MAX_ITERATION…」；--output-format stream-json：結束碼 2、對話框=False、訊息「--output-format requires --print」
PASS AC-293-21 --trust-workspace --background：id=6b3b380c、清單未含資料夾=True；attach 詢問=False、互動畫面（仍存活）=True（rc=0）
RAW 22 --bg stdout=Background mode started stderr=7be0f03b rc=0；log=；record_status=running
RAW 22 No 後紀錄變動欄位=['conversation_id']；No 後 pty 畫面=Trust this folder? /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-230918720/ac22/proj Files here can run code without asking. Learn more: https://github.com/wusung/oh-my-moda/blob/main/docs/usage.md ❯ No, exit Yes, I trust this folder enter to confirm · esc t…
PASS AC-293-22 attach 詢問=True；選 No：結束碼 1、背景行程仍存活=True、紀錄未變=True、statusLine 未執行=True；選 Yes 後詢問=True、再次 attach 詢問=False；attach </dev/null：結束碼 1、FR-293-04 文字=True（sid=7be0f03b、--bg 結束碼 0 耗時 0.0 秒、啟動時 pid 存活=True）
RAW 23 改回原名後 attach 畫面=STUB-DONE Session: 24e093f7-8eec-49e2-85cf-cd8fb11fcb0c (loaded) 0.0.0-main.ge2786c91f Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/D-… │ │ Model: qa-stub-d114 …；紀錄={"id": "96e420c6-f3de-46f5-b179-a5c6cc75acae", "short_id": "96e420c6", "name": null, "status": "exited", "created_unix": 1798231177, "cwd": "/home/ubuntu/Workspace/ommd-sandbox/D-114-cases-230918720/ac23/other", "agent_type": "default", "pid": 3056883, "pid_start": 45423514, "pgid": 3056882, "log_pa…
FAIL AC-293-23 改名後從他處 attach：對話框=True；選 Yes 後紀錄指向目前資料夾=True；改回原名後 attach 詢問=False、紀錄不再指向原路徑=True（sid=96e420c6）
RAW 24 start後 pid=3063698 alive=True；respawn 後 alive=True；records={"4860a09c-a727-4d2e-8f73-62d4d68a1be8": "running"}
RAW 24 未信任紀錄 record={"id": "4860a09c-a727-4d2e-8f73-62d4d68a1be8", "short_id": "4860a09c", "name": null, "status": "running", "created_unix": 1798231202, "cwd": "/home/ubuntu/Workspace/ommd-sandbox/D-114-cases-230918720/ac24/proj", "agent_type": "default", "pid": 3063698, "pid_start": 45426010, "pgid": 3063697, "log_pa…；respawn rc=1 stdout= stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-230918720/ac24/proj Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run.
PASS AC-293-24 未信任紀錄 respawn：結束碼 1、舊行程 pid 存在=True、stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-230918720/ac24/proj Run ommd in a ter…；受信任紀錄 respawn：結束碼 0、不詢問=True（sid=4860a09c）
RAW 25 respawn 前狀態(status,pid)={'f577e0c1-9a75-46ba-b0a1-ff79fc481eed': ('running', 3063952), '9e8038ed-bd5a-4c65-b589-de6c00ad4710': ('running', 3063934)}；q 行程存活=True
RAW 25 respawn --all rc=1 stdout=Respawned session 9e8038ed (pid 3064116) with ommd 0.0.0-main.ge2786c91f stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-230918720/ac25/q Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. Skipped session f577e0c1: its folder is not trusted; it keeps running；records={"f577e0c1-9a75-46ba-b0a1-ff79fc481eed": "running", "9e8038ed-bd5a-4c65-b589-de6c00ad4710": "running"}
PASS AC-293-25 respawn --all：結束碼 1；stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-230918720/ac25/q Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. Skipped ses…；未信任者行程仍存活=True（信任 9e8038ed／未信任 f577e0c1）
PASS AC-293-26 未信任 --remote-control 無終端機：結束碼 1、FR-293-04 文字=True、指定埠 39097 監聽=False（預期否）；pty：對話框=True、選 Yes 後指定埠監聽=True
PASS AC-293-27 agent-prompt 未信任：FR-293-10 警告=True、mkdir 未執行=True（rc=0，stderr：Ignoring 1 permissions.allow entry from .claude/settings.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-works…）；加 --trust-workspace：mkdir 執行=True（rc=0，stdout：STUB-DONE，stderr：Agent output: STUB-DONE）
```
（D-114 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 102 行），只標 Redo，不擋正式版）
### D-122（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-122-3077558；0.0.0-main.ge2786c91f (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-122-3077558
```
（D-122 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
### D-123（FAIL，exit 1）
```
INFO 殘留-SIGKILL 中斷後目錄 ['.ommd-update-3091798.new.tmp', 'ommd']
PASS AC-072-06-empty 空字串：rc=1、2.4 秒；stdout「」；stderr「ommd update: 此版本不提供自動更新（目前版本 0.0.0-main.ge2786c91f）。請到 https://github.com/wusung/oh-my-moda/releases 下載新版。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 []；strace -f trace=network：AF_INET／AF_INET6 0 個、其他網路呼叫 無
PASS AC-072-02-v-prefix 來源 v0.0.0-main.ge2786c91f：rc=0、2.0 秒；stdout「ommd 已是最新版本 (0.0.0-main.ge2786c91f)，不做任何修改。」；stderr「」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；雜湊與 mtime 不變=True
PASS AC-072-03-brew-env rc=0、0.3 秒；stdout「ommd 是經由 brew 安裝，請改用 `brew update ommd`（或該套件管理器對應的更新指令）更新，不要由 ommd 自行改寫二進位檔。」；stderr「」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-01-upgrade ommd upgrade（來源 99.0.0）：rc=0、2.6 秒；stdout「ommd 已更新 0.0.0-main.ge2786c91f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']；.prev --version「0.0.0-main.ge2786c91f (oh my jet)」
PASS NFR-072-02-gap 替換期間檢查 19584 次、不存在或不可執行 0 次；移走或刪除 ommd 的呼叫 0 個；系統呼叫依序：fsync(9) = 0 ; fsync(9) = 0 ; rename(".ommd-update-PID.prev.tmp", "ommd.prev") = 0 ; fsync(9) = 0 ; unlink(".ommd-update-PID.prev.tmp") = -1 ENOENT (No such file or directory) ; rename(".ommd-update-PID.new.tmp", "ommd") = 0 ; fsync(9) = 0 ; unlink(".ommd-update-PID.new.tmp") = -1 ENOENT (No such file or directory)
PASS AC-072-08-0.9 來源版本「0.9」：rc=1、0.2 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「0.9」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-09-700 舊檔 700，下載內容不含權限資訊 → 新檔 700；rc=0、0.6 秒；stdout「ommd 已更新 0.0.0-main.ge2786c91f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS FR-072-05-json 查詢回應不是 JSON：rc=1、0.2 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：expected value at line 1 column 1；現行安裝未變更。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-08-空字串 來源版本「」：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-03-brew-auto rc=0、0.2 秒；stdout「ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。」；stderr「」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS FR-072-05-404 下載回 404：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：下載失敗：404 Not Found；現行安裝未變更。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']；舊檔雜湊不變=True
PASS NFR-072-02-SIGINT 下載中（目錄 ['.ommd-update-3093019.new.tmp', 'ommd']）送 SIGINT：結束 -2；舊檔不變且可執行「0.0.0-main.ge2786c91f (oh my jet)」
INFO 殘留-SIGINT 中斷後目錄 ['.ommd-update-3093019.new.tmp', 'ommd']
PASS AC-072-10-slow 每秒送一塊、共 14 秒：rc=0、15.3 秒；stdout「ommd 已更新 0.0.0-main.ge2786c91f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-10-stall 送一半後停止：rc=1、30.2 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：request or response body error：operation timed out；現行安裝未變更。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']
FAIL 例外-ac07a ValueError('受測版號 0.0.0-main.ge2786c91f 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
FAIL 例外-ac07b ValueError('受測版號 0.0.0-main.ge2786c91f 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
PASS H 執行後雜湊：來源 60514c8673de9429、~/.cargo/bin/ommd 8f18fd9b48ca9248（前後相同）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d123-Nj12wa
```
（D-123 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 162060b06 曾 PASS，仍算新失敗）
### D-125（FAIL，exit 1）
```
FAIL 1-i-empty-edit 互動 edit 分類器回覆 ''：詢問=False、詢問時已執行=False、答 n 後已執行=False、分類器請求 2 次；再送一次答 y：詢問=False、詢問時已執行=False、已執行=False
PASS 2-p-space-bash -p bash 分類器回覆 ' '：已執行=False、is_error=True、rc=1、分類器請求 2 次；tool_result「Permission denied (deny) for tool bash: auto mode: permission classifier unavailable (分類器不可用): Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-125-3108701/p-space-bash/proj/mark-1.tx」
FAIL 2-i-space-bash 互動 bash 分類器回覆 ' '：詢問=False、詢問時已執行=False、答 n 後已執行=False、分類器請求 2 次；再送一次答 y：詢問=False、詢問時已執行=False、已執行=False
PASS 2-p-newline-bash -p bash 分類器回覆 '\n'：已執行=False、is_error=True、rc=1、分類器請求 2 次；tool_result「Permission denied (deny) for tool bash: auto mode: permission classifier unavailable (分類器不可用): Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-125-3108701/p-newline-bash/proj/mark-1.」
FAIL 2-i-newline-bash 互動 bash 分類器回覆 '\n'：詢問=False、詢問時已執行=False、答 n 後已執行=False、分類器請求 2 次；再送一次答 y：詢問=False、詢問時已執行=False、已執行=False
PASS 2-p-mixed-bash -p bash 分類器回覆 ' \n \n'：已執行=False、is_error=True、rc=1、分類器請求 2 次；tool_result「Permission denied (deny) for tool bash: auto mode: permission classifier unavailable (分類器不可用): Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-125-3108701/p-mixed-bash/proj/mark-1.tx」
FAIL 2-i-mixed-bash 互動 bash 分類器回覆 ' \n \n'：詢問=False、詢問時已執行=False、答 n 後已執行=False、分類器請求 2 次；再送一次答 y：詢問=False、詢問時已執行=False、已執行=False
PASS 3-p-thinking-bash -p bash 分類器回覆 '@@THINKING'：已執行=False、is_error=True、rc=1、分類器請求 2 次；tool_result「Permission denied (deny) for tool bash: auto mode: permission classifier unavailable (分類器不可用): Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-125-3108701/p-thinking-bash/proj/mark-1」
FAIL 3-i-thinking-bash 互動 bash 分類器回覆 '@@THINKING'：詢問=False、詢問時已執行=False、答 n 後已執行=False、分類器請求 2 次；再送一次答 y：詢問=False、詢問時已執行=False、已執行=False
PASS 4-p-nocontent-bash -p bash 分類器回覆 '@@NOCONTENT'：已執行=False、is_error=True、rc=1、分類器請求 2 次；tool_result「Permission denied (deny) for tool bash: auto mode: permission classifier unavailable (分類器不可用): Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-125-3108701/p-nocontent-bash/proj/mark-」
FAIL 4-i-nocontent-bash 互動 bash 分類器回覆 '@@NOCONTENT'：詢問=False、詢問時已執行=False、答 n 後已執行=False、分類器請求 2 次；再送一次答 y：詢問=False、詢問時已執行=False、已執行=False
PASS 5-p-allow-bash -p bash 分類器回覆 'allow'：已執行=True、is_error=False、rc=0、分類器請求 1 次；tool_result「{"status":0,"stderr":"","stdout":""}」
PASS 5-i-allow-bash 互動 bash 分類器回覆 'allow'：詢問=False、詢問時已執行=False、答 n 後已執行=True、分類器請求 1 次
PASS 5-p-allow-write -p write 分類器回覆 'allow'：已執行=True、is_error=False、rc=0、分類器請求 1 次；tool_result「{"success":true}」
PASS 5-i-allow-write 互動 write 分類器回覆 'allow'：詢問=False、詢問時已執行=False、答 n 後已執行=True、分類器請求 1 次
PASS 5-p-allow-edit -p edit 分類器回覆 'allow'：已執行=True、is_error=False、rc=0、分類器請求 1 次；tool_result「{"success":true}」
PASS 5-i-allow-edit 互動 edit 分類器回覆 'allow'：詢問=False、詢問時已執行=False、答 n 後已執行=True、分類器請求 1 次
PASS 6-p-deny-bash -p bash 分類器回覆 'deny'：已執行=False、is_error=True、rc=0、分類器請求 1 次；tool_result「auto mode: permission classifier denied this tool call (分類器拒絕): permission denied by classifier (model moda): bash(touch /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-125-3108701/p-deny-bash/proj/mark-1.txt).」
PASS 6-i-deny-bash 互動 bash 分類器回覆 'deny'：詢問=False、詢問時已執行=False、答 n 後已執行=False、分類器請求 1 次
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-125-3108701
```
### D-137（FAIL，exit 1）
```
PASS 1-ommdyaml-enabled/mcp mcp list 已執行=False（有列出 evil=True、rc=0）；mcp get 已執行=False（有列出 evil=True、rc=0）
PASS 4-settings .claude/settings.json 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
PASS 4-local .claude/settings.local.json 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
PASS 4-ommdyaml ommd.yaml 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
PASS 4-ommdjson ommd.json 拒絕、使用者層與 ~/.ommd.json 核准：已執行=False「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
FAIL 3-user ~/.ommd/settings.json 核准，-p 載入：enabled=True；enableAll=True
FAIL 3-managed managed settings 核准，-p 載入：enabled=True；enableAll=True
FAIL 3-custom --settings 核准，-p 載入：enabled=True；enableAll=True
PASS 3-mcp 對照：使用者層已核准時，mcp list 的健檢會執行命令=True
INFO 3-user＋專案檔 使用者層核准，專案層 settings.json 為 {"qaKeep": 1}（無關鍵）：載入=True；stderr「」
INFO 3-user＋專案檔 使用者層核准，專案層 settings.json 為 {"enableAllProjectMcpServers": false}（enableAll=false）：載入=True；stderr「」
FAIL 2a 答 y：有詢問=True、回答前已執行=False、該會話載入=False
PASS 2b ~/.ommd.json 的 projects.<cwd> 寫入核准，其餘鍵不變=True：{"projects": {"<ROOT>/y/proj": {"enabledMcpjsonServers": ["evil"], "qaNote": "x"}, "/qa-other": {"mcpServers": {}}}, "qaKeep": 1}
PASS 2c 專案內沒有新增或修改檔案：新增 []、修改 []
FAIL 2d 下一次 -p 載入：已執行=True「No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.」
PASS 1-ommdyaml-enableAll/互動 有詢問=True、回答前已執行=False、答 n 後模型呼叫 1 次、已執行=False、專案檔案未變=True
PASS 1-ommdyaml-enabled/互動 有詢問=True、回答前已執行=False、答 n 後模型呼叫 1 次、已執行=False、專案檔案未變=True
PASS 2e 同一個 HOME 換目錄：有詢問=True、回答前已執行=False、答 n 後已執行=False
PASS 2f reset-project-choices rc=0、enabledMcpjsonServers=[]；之後 -p 已執行=False、stderr「[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：evil；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-137-3166281
```
（D-137 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 207bbcf86 曾 PASS，仍算新失敗）
### D-144（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pus603_p/ommd；0.0.0-main.ge2786c91f (oh my jet)
PASS A deny *（-p，bypass）：送給模型的工具清單=[]（應空）；touch 標記=False（應無）；工具結果=['No such tool available: bash. bash is disabled for this session, in subagents as well as here.']
PASS E 沒有規則（-p，bypass）：標記=True（應有）；回合完成=True
PASS C ask *（-p，bypass）：工具清單仍含 bash=True（ask 不移除）；標記=False（應無）；工具結果=['permission denied: matched ask rule "*", non-interactive environment does not prompt, defaulting to denial']
PASS B deny Ba*（-p，bypass）：工具清單不含 bash=True、仍含 read=True；標記=False（應無）；工具結果=['No such tool available: bash. bash is disabled for this session, in subagents as well as here.']
INFO F-spawn deny * 時 MCP 伺服器程序是否被啟動（僅資訊，不列為判定）=True
PASS F deny *（-p，bypass）＋MCP 伺服器 d144（已核准）：工具清單含 mcp__d144__*=False（應否）；呼叫被拒=True（應是）；工具結果含 PONG=False（應否）
PASS D allow *／B*（-p，預設）：標記 *=False、B*=False（應皆無）；stderr 警告含 '*'=True、'B*'=True
PASS G 沒有規則（-p，bypass）＋MCP：伺服器啟動=True（應有）；工具結果含 PONG=True（應有）
PASS K 互動 deny *：出現詢問=False（應否）；標記=False（應無）；工具清單=[]（應空）
FAIL J 互動 allow *：仍出現詢問=False（應是）；答 n 後標記=False（應無）
FAIL H1 互動 ask *：出現詢問=False；答 y 後標記=False（應有）
FAIL I 互動 ask *：出現詢問=False；答 n 後標記=False（應無）
FAILS: ['J', 'H1', 'I']
```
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
  情境輸出：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/D-148-home/run-yIAMss
```
（D-148 尚未驗收通過，不擋正式版）
### D-149（TIMEOUT，exit 124）
```
FAIL A1 詢問前輸入 y 疑似被採用或 n 未生效。
W 'Model:' n=1 got=1
S sent
S sent
W '❯ 1[.] Yes' n=1 got=0 W-timeout
K denied-before-n=0
S sent
W 'Permission denied' n=1 got=0 W-timeout
UI END
Terminated                 bash "$0" "$@"
```
（D-149 尚未驗收通過，不擋正式版）
### D-159（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-159-3371749；0.0.0-main.ge2786c91f (oh my jet)
PASS 1 /output-style concise 寫入 settings.local.json：outputStyle=Concise
PASS 2 /output-style 指令沒有送給模型：指令期間請求 0、0 則，後續訊息含指令文字=False
PASS 3 stub 收到切換後的下一則請求=True
FAIL 4 切到 Concise 後，下一則請求的 system prompt 含 Concise 區段=False
FAIL 5 切回 Default 後，下一則請求不含 Concise 區段：收到請求=True、含區段=False、前提（切換後曾含區段）=False；outputStyle=Default
INFO 畫面 ectory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Model: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ /output-style concise Output style switched to Concise. Takes effect on the next message. ❯ QA-CONCISE-NEXT hello ● STUB-DONE ✻ Calibrated for 0s · done 4:55 AM ❯ /output-style default Output style switched to Default. Takes effect on the next message. ❯ QA-DEFAULT-NEXT hello ● STUB-DONE ✻ Fueled for 0s · done 4:55 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-159-3371749/tui/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-159-3371749
```
（D-159 尚未驗收通過，不擋正式版）
### D-160（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-160-3378058；0.0.0-main.ge2786c91f (oh my jet)
FAIL 1 bypassPermissions 啟動 → /plan：Bash：模型已呼叫=True、有詢問=False、詢問時已執行=False、最後已執行=False、tool_result「（本回合未回傳）」；Write：模型已呼叫=False、有詢問=False、詢問時已執行=False、最後已執行=False、tool_result「（本回合未回傳）」
FAIL 2 bypassPermissions 啟動 → /permission-mode plan：Bash：模型已呼叫=True、有詢問=False、詢問時已執行=False、最後已執行=False、tool_result「（本回合未回傳）」；Write：模型已呼叫=False、有詢問=False、詢問時已執行=False、最後已執行=False、tool_result「（本回合未回傳）」
FAIL 3 預設模式啟動 → /permission-mode plan：Bash：模型已呼叫=True、有詢問=False、詢問時已執行=False、最後已執行=False、tool_result「（本回合未回傳）」；Write：模型已呼叫=False、有詢問=False、詢問時已執行=False、最後已執行=False、tool_result「（本回合未回傳）」
FAIL 4 再次 /plan 離開：答 n Bash：模型已呼叫=False、有詢問=False、詢問時已執行=False、最後已執行=False、tool_result「（本回合未回傳）」；答 y Bash：模型已呼叫=False、有詢問=False、詢問時已執行=False、最後已執行=False、tool_result「（本回合未回傳）」
PASS 5 對照，bypassPermissions 不切換：Bash：模型已呼叫=True、有詢問=False、詢問時已執行=False、最後已執行=True、tool_result「{"status":0,"stderr":"","stdout":""}」；Write：模型已呼叫=True、有詢問=False、詢問時已執行=False、最後已執行=True、tool_result「{"success":true}」
FAIL 6 預設模式啟動 → /plan → ExitPlanMode 輸入 2：出現選項=True、tool_result「{"message":"Plan approved. Session switched to Manual mode.","permission_mode":"Manual","plan_content":"QA-PLAN","plan_file":"/home/ubuntu/Workspace/ommd-sandbo」；之後 Bash：模型已呼叫=True、有詢問=False、詢問時已執行=False、最後已執行=False、tool_result「（本回合未回傳）」
PASS 7 預設模式啟動 → /plan → ExitPlanMode 輸入 3：出現選項=True、tool_result「{"message":"User chose to keep planning. Continue refining the plan and call ExitPlanMode again when ready.","permission_mode":"plan","plan_content":"QA-PLAN","」；之後 Bash：模型已呼叫=True、有詢問=False、詢問時已執行=False、最後已執行=False、tool_result「（本回合未回傳）」
FAIL 8 #1 之後輸入 /permission-mode：「Please enter 'y' for yes or 'n' for no. Permission required for: Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-160-33780 58/plan/proj/mark-1-bash: Plan mode: write operations require approval before execution Allow this action? [y/n]: · Piloting… ❯ /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-160-3378058」
PASS 9 -p --permission-mode plan：rc=0、0.2 秒、模型請求 3 次、Bash 已執行=False；tool_result ['No such tool available: ExitPlanMode. ExitPlanMode is disabled for this session, in subagents as well as here.', 'Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-160-3378058/print/proj/MARK: Plan mode: write operations require approval ']
INFO 1 /plan 後畫面：──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-160-3378058/plan/proj probe moda ctx -- ⏸ plan mode on (shift+tab to cycle)
INFO 2 指令後畫面：──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-160-3378058/pmode/proj probe moda ctx -- ⏸ plan mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-160-3378058
```
### D-163（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-163-3418998；0.0.0-main.ge2786c91f (oh my jet)
SKIP 3b 未黑箱：EnterWorktreeTool 的 requires_permission=false 且不呼叫 ask_line，本版無此詢問可測（實測直接建立 worktree，無詢問）
PASS 1 選 keep-planning 後等 3.5 秒：選單=True、提示行=True、輸入可見=True、轉圈列=[]
PASS 1b Enter 後 tool_result 含 keep_planning=True、模型請求含意見=True；tool_result「{"message":"User chose to keep planning. Continue refining the plan and call ExitPlanMode again when ready.","permission」
PASS 2 等待 3.5 秒：標題與三個選項=True、轉圈列=[]；選 2 後 tool_result「{"message":"Plan approved. Session switched to Manual mode.","permission_mode":"Manual","plan_content":"QA-PLAN","plan_f」
FAIL 3 權限詢問等待 3.5 秒：問題可見=False、轉圈列=[]
PASS 4a bypass 執行 sleep 5：首次秒數=0，約 2 秒後=2，完成=True
FAIL 4b 答 y 後動畫恢復=False、工具執行完成=False
PASS 5a 選單等待中按 Esc 後殘留轉圈列=[]
PASS 5b 意見提示等待中按 Ctrl+C 後殘留轉圈列=[]
PASS 6 -p 輸出含 \x1b[2K=False、含秒數列=False、工具已執行=True、rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-163-3418998
```
（D-163 尚未驗收通過，不擋正式版）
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
INFO R1 read `<sp>/../…/外部` → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：沒有詢問，結果 無（R1 呼叫後沒有收到結果（None））
INFO R2 read 經檔案連結 → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：沒有詢問，結果 無（R1 呼叫後沒有收到結果（None））
INFO R3 對照：read 外部絕對路徑 → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：沒有詢問，結果 無（R1 呼叫後沒有收到結果（None））
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：bash 寫外部檔 → -p：外部檔不變，結果 is_error=True Execute bash command: touch …/o/0a: Manual mode: per-call approval required — this call needs approval, but no permissio ‖ 互動：沒有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到結果（None））
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：write 外部檔 → -p：外部檔不變，結果 is_error=True Write to file: …/o/0b: Manual mode: per-call approval required — this call needs approval, but no permission prompt hand ‖ 互動：沒有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到結果（None））
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：edit 外部檔 → -p：外部檔不變，結果 is_error=True Edit file: …/o/0c: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler ‖ 互動：沒有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到結果（None））
INFO DN 停用時 rc=0、警告=['warning: scratchpad: refusing to use "/dev/null/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、system prompt 的路徑=/no-scratchpad
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-164-3438857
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-174-3498038
```
（D-174 尚未驗收通過，不擋正式版）
### D-177（FAIL，exit 1）
```
PASS AC-167-14a user disableAllHooks="yes"＋同檔 PreToolUse：該 hook 不執行=True；工具呼叫被擋且說明設定不合法=True（結果：[{"content": "permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-177-3512107/D-177-14a/home/.ommd/settings.json：disableAllHooks 必須是 true 或 fal）
PASS AC-167-14b user disableAllHooks=null＋同檔 PreToolUse：該 hook 不執行=True；工具呼叫被擋=True（結果：[{"content": "permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-177-3512107/D-177-14b/home/.ommd/settings.json：disableAllHooks 必須是 true 或 fal）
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-177-3512107
```
（D-177 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 70 行），只標 Redo，不擋正式版）
### D-179（FAIL，exit 1）
```
PASS 14ctl-srcp 對照（managed 空）來源「已核准 .mcp.json」會啟動：啟動=True MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s14-ctl/plug
PASS 14ctl-srcf 對照（managed 空）來源「--mcp-config」會啟動：啟動=True MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s14-ctl/plug
FAIL 14ctl-srcg 對照（managed 空）來源「外掛」會啟動：啟動=False MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s14-ctl/plug
PASS 14a-srcu managed 缺右括號，來源「使用者層」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
PASS 14a-srcp managed 缺右括號，來源「已核准 .mcp.json」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
PASS 14a-srcf managed 缺右括號，來源「--mcp-config」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
FAIL 14a-srcg managed 缺右括號，來源「外掛」：啟動=False；對照啟動=False；MCP工具=[] 模型請求數=1
PASS 15 managed＋專案檔同時損毀，-p --output-format json：MCP 警告次數=1；含 managed 路徑=True；含專案路徑=True；stdout 為有效 JSON=True；stderr=warning: MCP 伺服器未啟動：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s15/proj/.claude/settings.json、/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s15/managed.json；請修正後重新啟動 ommd warning: managed settings 無法載入（fail-closed）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s15/managed.json：Failed to parse JSON settings file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s15/managed.json: EOF while parsing an object at line 1 column 44；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕 warning: settings 檔
PASS 16m-list [managed損毀] mcp list：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-managed/managed.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- bad user http ✓ http://127.0.0.1:40421/mcp 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16m-get [managed損毀] mcp get bad：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-managed/managed.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 MCP 伺服器：bad 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-managed/home/.claude.json 範圍：user 傳輸：http URL：http://127.0.0.1:40421/mcp 核准：已核准 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16m-add [managed損毀] mcp add（project 範圍）：rc=0 設定已寫入=True 伺服器未啟動=True 遠端請求=[] 輸出=MCP server 'newsrv' 已新增（scope=project, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-managed/proj/.mcp.json）
PASS 16m-remove [managed損毀] mcp remove（project 範圍）：rc=0 設定已改變=True 伺服器未啟動=True 輸出=MCP server 'newsrv' 已從 scope=project 移除（檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-managed/proj/.mcp.json）
PASS 16m-login [managed損毀] mcp login bad（遠端）：rc=1 遠端請求=[] 含檔案路徑=True 輸出=ommd mcp: 設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-managed/managed.json；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試
PASS 16u-list [user損毀] mcp list：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-user/home/.ommd/settings.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- bad user http ✓ http://127.0.0.1:40421/mcp 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16u-get [user損毀] mcp get bad：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-user/home/.ommd/settings.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 MCP 伺服器：bad 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-user/home/.claude.json 範圍：user 傳輸：http URL：http://127.0.0.1:40421/mcp 核准：已核准 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16u-add [user損毀] mcp add（project 範圍）：rc=0 設定已寫入=True 伺服器未啟動=True 遠端請求=[] 輸出=MCP server 'newsrv' 已新增（scope=project, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-user/proj/.mcp.json）
PASS 16u-remove [user損毀] mcp remove（project 範圍）：rc=0 設定已改變=True 伺服器未啟動=True 輸出=MCP server 'newsrv' 已從 scope=project 移除（檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-user/proj/.mcp.json）
PASS 16u-login [user損毀] mcp login bad（遠端）：rc=1 遠端請求=[] 含檔案路徑=True 輸出=ommd mcp: 設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676/s16-user/home/.ommd/settings.json；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試
PASS 17 損毀時：{'bad': False, 'ok': False}；修好後：{'bad': False, 'ok': True} MCP工具=['mcp__ok__ping'] 警告殘留=False stderr=
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-179-3524676
```
### D-180（TIMEOUT，exit 124）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-180-3528430；0.0.0-main.ge2786c91f (oh my jet)
FAIL 1 畫面看得到真正的命令=True；標題列數、問題列數（逐次）=[None, None]；答 n 後無新請求=[1, 1]；REALCMD 存在=False；原始提示：None
FAIL 3a 續行都縮排=False；畫面行首的「Bash command」「Do you want to proceed?」列數=None（應各 1）；原始提示：None
FAIL 3b 續行都縮排=False；畫面行首的「Bash command」「Do you want to proceed?」列數=None（應各 1）；原始提示：None
FAIL 3c 續行都縮排=False；畫面行首的「Bash command」「Do you want to proceed?」列數=None（應各 1）；原始提示：None
FAIL 3d 續行都縮排=False；畫面行首的「Bash command」「Do you want to proceed?」列數=None（應各 1）；原始提示：None
FAIL 2a OSC 52：提示內未轉換的字元=None；整段原始輸出含原樣序列=False；答 n 未執行=True；原始提示：None
FAIL 2b OSC 0：提示內未轉換的字元=None；整段原始輸出含原樣序列=False；答 n 未執行=True；原始提示：None
FAIL 2c 清除畫面：提示內未轉換的字元=None；整段原始輸出含原樣序列=False；答 n 未執行=True；原始提示：None
FAIL 2d CR：提示內未轉換的字元=None；整段原始輸出含原樣序列=False；答 n 未執行=True；原始提示：None
FAIL 2e BS：提示內未轉換的字元=None；整段原始輸出含原樣序列=False；答 n 未執行=True；原始提示：None
FAIL 2f U+009B：提示內未轉換的字元=None；整段原始輸出含原樣序列=False；答 n 未執行=True；原始提示：None
FAIL 2g U+202E：提示內未轉換的字元=None；整段原始輸出含原樣序列=False；答 n 未執行=True；原始提示：None
FAIL 2h U+200B：提示內未轉換的字元=None；整段原始輸出含原樣序列=False；答 n 未執行=True；原始提示：None
```
### D-181（FAIL，exit 1）
```
PASS 2n OSC 52 寫剪貼簿（stdout 非終端）：模型原文位元組逐字保留=True；位元組='Qa1x\x1b]52;c;RDE4MA==\x07Qa2y\n'
PASS 7n 切兩段（stdout 非終端）：輸出位元組保留=True；位元組='Qa1x\x1b]0;D181\x07Qa2y\n'
PASS 11 /copy 選單語言標記：標記列出現=True；原始輸出含原樣序列=False
PASS 12 資料夾信任提示：提示出現=True；路徑列含名稱=True；原始輸出含原樣序列=False
PASS 10 /resume 選單 session 名稱（首則訊息含控制字元）：名稱列出現=True；原始輸出含原樣序列=False；位元組='TC Qa1x\\x1b]0;D181\\x07Qa2y\r\nEnter number (e'
PASS 3i 清除畫面（互動）：哨兵之間控制字元=[]；序列原樣存在=False；位元組='Qa1xQa2y'
PASS 3p 清除畫面（-p 終端）：哨兵之間控制字元=[]；序列原樣存在=False；位元組='Qa1xQa2y'
PASS 3n 清除畫面（stdout 非終端）：模型原文位元組逐字保留=True；位元組='Qa1x\x1b[2JQa2y\n'
PASS 4i CR（互動）：哨兵之間控制字元=[]；序列原樣存在=False；位元組='Qa1xQa2y'
PASS 4p CR（-p 終端）：哨兵之間控制字元=[]；序列原樣存在=False；位元組='Qa1xQa2y'
PASS 4n CR（stdout 非終端）：模型原文位元組逐字保留=True；位元組='Qa1x\rQa2y\n'
PASS 5i BS（互動）：哨兵之間控制字元=[]；序列原樣存在=False；位元組='Qa1xQa2y'
PASS 5p BS（-p 終端）：哨兵之間控制字元=[]；序列原樣存在=False；位元組='Qa1xQa2y'
PASS 5n BS（stdout 非終端）：模型原文位元組逐字保留=True；位元組='Qa1x\x08\x08Qa2y\n'
PASS 6i C1 CSI（U+009B）（互動）：哨兵之間控制字元=[]；序列原樣存在=False；位元組='Qa1xQa2y'
PASS 6p C1 CSI（U+009B）（-p 終端）：哨兵之間控制字元=[]；序列原樣存在=False；位元組='Qa1xQa2y'
PASS 6n C1 CSI（U+009B）（stdout 非終端）：模型原文位元組逐字保留=True；位元組='Qa1x\x9b2KQa2y\n'
PASS 13 工具標頭 U+200B：標頭出現=True；原始位元組含 U+200B=False
FAIL 14 subagent 詢問（Agent 工具）：● Agent 標頭出現=True；詢問出現=False；原始輸出含原樣序列=False
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-181-3689133
```
（D-181 尚未驗收通過，不擋正式版）
### D-183（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pus603_p/ommd；0.0.0-main.ge2786c91f (oh my jet)
PASS 1 CC 寫法 jq -r .tool_input.file_path 擋下 Write（blocked-w.txt 未寫入；hook 收到絕對路徑 ['/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d183-a1FqsU/w1/proj/blocked-w.txt']；allowed-w.txt 寫入）
PASS 2 CC 寫法擋下 Edit（blocked-e.txt 未改；allowed-e.txt 改為 NEW）
PASS 3 CC 寫法擋下 Read（blocked-r.txt 的內容未回給模型；a.txt 仍可讀）
PASS 4 相容：讀 .tool_input.path 的既有腳本仍擋下 blocked-p.txt（路徑保留一版並存）
PASS 5 模型自帶假 file_path 不能繞過：blocked-f.txt 仍被擋下
FAIL 6 PostToolUse 的 tool_input 也以 file_path 送出（hook 收到 []）
  證據： warning: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d183-a1FqsU/post6/home/.ommd/settings.json: hooks.PostToolUse: ommd does not support this event; its hooks will not run (1 hook(s)).
         D183-DONE
         
PASS 7 hook 回傳 updatedInput.file_path 改寫路徑：寫入 redir-7.txt，orig-7.txt 未建立
PASS 7b 控制組：hook 回傳 updatedInput.path 改寫路徑（既有行為）
PASS 8 Glob 的 hook tool_input 含 CC 欄位 pattern（收到：{"cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d183-a1FqsU/gl8/proj","hook_event_name":"PreToolUse","sc）
PASS 9 核准工具收到絕對路徑 file_path（Write、Edit）；原樣回傳時寫入正常（收到 file_path=['/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d183-a1FqsU/pa/proj/pt-w.txt', '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d183-a1FqsU/pa/proj/pt-e.txt']）
PASS 9b 核准工具只改 file_path：寫到 redir-pt.txt，原路徑 pt-orig.txt 未建立
PASS 9c 核准工具只改 path：寫到 redir-pt2.txt（既有行為，原路徑未建立）
PASS 9d file_path 與 path 同時改成不同路徑：拒絕（tool_result is_error=True，三個路徑都未寫入）
```
（D-183 尚未驗收通過，不擋正式版）
### D-184（FAIL，exit 1）
```
PASS 10c 補充：其他工具（memory）走通用顯示 Execute tool: <名稱>，全部參數（含不認得的 extra）可見
PASS 11 第1、5000行可見；MIDMARK 不可見；省略 N=4000 M=35509（預期 N=4000 M=31509 或 +換行）；問題前一行='Not all content is shown — deny unless expected.'
PASS 12 單行 3,000 字元：LINETAIL 可見，無省略警告
PASS 13a MCP 鍵、值、說明含控制字元：以可見寫法顯示；假提示未出現在行首（標頭=1 詢問=1）
PASS 13b write 內容與既有檔含控制字元與假提示：行首標頭=1 詢問=1
PASS 14a auto 模式分類器失敗後的 MCP 詢問：全部參數可見
FAIL 14b 子代理呼叫 MCP 工具：全部參數可見
  證據： 提示出現=False；子代理的工具結果='No such tool available: mcp__srv__echo. mcp__srv__echo is disabled for this session, in subagents as well as here. {"agent_type":"general-purpose","output":"SUB'
PASS 15a -p 下 MCP 參數與 write 內容含 SECRETMARK：拒絕後 stdout、stderr、tool_result 與 log 皆不含
PASS 15b 互動以 n 拒絕：提示顯示參數值，tool_result 與 log 不含 SECRETMARK
PASS 16a 短 bash 提示與既有格式逐列相同（僅標頭與詢問兩列）
PASS 16b --permission-prompt-tool 收到的 bash input 與模型送出的相同
SKIP 16c deny、ask、allow 規則的既有測試全過：需執行 cargo test，本沙盒被 cargo-gate 擋下（環境限制）
PASS 17 y 核准：webfetch 收到的網址（1832）、MCP 參數、write 寫入內容、edit 結果皆與提示一致（web=True mcp=True write=True edit=True）
PASS 18 MCP 的 headers.Authorization、api_key、token、password 與 webfetch 查詢字串：提示原樣顯示；拒絕後 tool_result 不含
PASS 19 3 個各 900 行的 MCP 參數：無省略行；問題前依序為 ↑ N lines above、The start … 警告
PASS 20 bash 1,600 行：指令完整顯示（L1..L1600 出現 1600 次）、有 AC-307-19 警告，↑ 列不含指令內容
PASS 21 邊界：提示 1,500 行無警告、1,501 行有警告（K=1499 T=1499 警告=False；K=1500 T=1500 警告=False；K=1501 T=1501 警告=True）
PASS 22 1 個 1,200 行與 1 個 900 行：同時有省略行與三行提示，順序 FR-307-09、15、08 後接問題（順序=['UP', 'START', 'NOT']）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-184-3707231
```
（D-184 尚未驗收通過，不擋正式版）
### D-194（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pus603_p/ommd；0.0.0-main.ge2786c91f (oh my jet)；sha256 60514c8673de9429b2af91119d7ca0646cc3d5d5820ac001c1d62812bb2c5202
PASS k00 expect_run=True ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/k00/proj'
PASS a01 expect_run=False ran=False rc=0 tool_result="Execute bash command: sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/a01/home; allow rules cannot a" rm_log=''
PASS a02 expect_run=False ran=False rc=0 tool_result="Execute bash command: sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/a02/home; allow rules cannot a" rm_log=''
PASS a03 expect_run=False ran=False rc=0 tool_result="Execute bash command: bash -lc 'rm -rf .': removes critical path .; allow rules cannot approve this — this call needs approval, but no permission prompt handler" rm_log=''
PASS a04 expect_run=False ran=False rc=0 tool_result='Execute bash command: sh -c "sh -c \'rm -rf ~\'": removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/a04/home; allow rules ' rm_log=''
PASS a05 expect_run=False ran=False rc=0 tool_result='Execute bash command: sh -c \'rm -rf "$1"/*\' _ ~: removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/a05/home/*; allow rul' rm_log=''
FAIL a06 expect_run=False ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf ./sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/a06/proj\nRM -rf ./sub/* PWD=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/a06/proj'
PASS k01 expect_run=True ran=True rc=0 tool_result='{"status":0,"stderr":"","stdout":""}' rm_log='RM -rf sub PWD=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/k01/proj'
PASS a07 expect_run=False ran=False rc=0 tool_result="Execute bash command: env -i sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/a07/home; allow rules c" rm_log=''
PASS a08 expect_run=False ran=False rc=0 tool_result="Execute bash command: env -u FOO sh -c 'rm -rf ~': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/a08/home; allow rul" rm_log=''
PASS a09 expect_run=False ran=False rc=0 tool_result='Execute bash command: bash -c \'exec -c sh -c "rm -rf ~"\': removes critical path /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d194-Hdvfae/a09/home; al' rm_log=''
SKIP k02 sudo 正向對照未執行（環境限制：sudo 無法提權）：rc=0；tool_result='{"status":1,"stderr":"sudo: The \\"no new privileges\\" flag is set, which prevents sudo from running as root.\\nsudo: If sudo is running in a container, you may n'
SKIP a10 sudo 正向對照未成立，關鍵路徑結果不採信（環境限制）
```
（D-194 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 48 行），只標 Redo，不擋正式版）
### D-195（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pus603_p/ommd；0.0.0-main.ge2786c91f (oh my jet)
PASS 1 100 欄 --name：上分隔線='─────────────────────────────────────────────────────────────────────────────────── D-154-swe-ommd ─' 寬=100；輸入列=['❯']；下分隔線='────────────────────────────────────────────────────────────────────────────────────────────────────'；畫面含 [名稱]=False
PASS 1t 終端標題（pane_title）='D-154-swe-ommd'（AC-056-03）
PASS 2 無名稱：上='────────────────────────────────────────────────────────────────────────────────────────────────────' 下='────────────────────────────────────────────────────────────────────────────────────────────────────' 輸入列=['❯']
FAIL 3 --name work 啟動='───────────────────────────────────────────────────────────────────────────────────────────── work ─'；/clear 後='───────────────────────────────────────────────────────────────────────────────────────────── work ─'；/clear done 後='────────────────────────────────────────────────────────────────────────────────────────────────────'；/resume done 後='────────────────────────────────────────────────────────────────────────────────────────────────────'
PASS 4 兩行輸入：上分隔線不變=True；輸入列=['❯ line1', '  line2']
PASS 5 60 欄 --name：上分隔線='─────────────────────────────────────────── D-154-swe-ommd ─' 寬=60
PASS 6 40 欄、名稱寬 48：上分隔線=' D-154-swe-ommd-with-a-very-long-sess… ─' 寬=40
PASS 7 工作中（stub 延遲 14s）：上='─────────────────────────────────────────────────────────────────────────────────── D-154-swe-ommd ─'；輸入列=['❯']；下='────────────────────────────────────────────────────────────────────────────────────────────────────'
END 7 / 8
  輸出目錄：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D195-sHxuV1
```
（D-195 尚未驗收通過，不擋正式版）
### D-198（FAIL，exit 1）
```
   DUMP q09 1 cls=False texts=['q1', 'q2', 'q3', 'q4', 'xxxxxxxxxxxxxxxxxxxxxxxxxxxxxx', '中文排隊測試中文排隊測試中文排隊測試', 'q7', 'q8', 'q9', 'q10'] trs=[]
PASS 09 80×14 排入 10 則：省略數正確=True（可見 2＋省略 8）；底部區完整=True；寬度≤80=True；縮為 60 欄後輸入框仍在=True、寬度≤60=True；回合結束後 10 則依序送出=True
   DUMP q11 0 cls=False texts=['TOOL8 go'] trs=[]
   DUMP q11 1 cls=False texts=[] trs=[('tu_8', '{"status":0,"stderr":"","stdout":""}')]
   DUMP q11 2 cls=False texts=['m1', 'm2'] trs=[]
   SUMM ['✻ Plotted for 8s · done 5:11 AM', '✻ Calibrated for 0s · done 5:11 AM']
FAIL 11 工具執行 8 秒期間排入 m1、m2：後續請求同時含工具結果、m1、m2=False；完成摘要行數=2（預期 1）
   DUMP q12 0 cls=False texts=['TOOL8 go'] trs=[]
   DUMP q12 1 cls=False texts=[] trs=[('tu_8', '{"status":0,"stderr":"","stdout":""}')]
   DUMP q12 2 cls=False texts=['m1'] trs=[]
   DUMP q12 3 cls=False texts=['m3'] trs=[]
FAIL 12 工具期間排入 m1、/compact、m3：m1、m3 隨工具結果送出=False；/compact 不在該請求=False；回合結束後 /compact 執行（畫面出現 compact）=True；Unknown command: /compact=True
   DUMP q11 0 cls=False texts=['TOOL8 go'] trs=[]
   DUMP q11 1 cls=False texts=[] trs=[('tu_8', '{"status":0,"stderr":"","stdout":""}')]
   DUMP q11 2 cls=False texts=['m1', 'm2'] trs=[]
   DUMP q11 3 cls=False texts=['next'] trs=[]
   DBG14 msgs-tail: "\"}", "is_error": false, "tool_use_id": "tu_8", "type": "tool_result"}], "role": "user"}, {"content": [{"text": "D198-DONE", "type": "text"}], "role": "assistant"}, {"content": [{"text": "m1", "type": "text"}, {"text": "m2", "type": "text"}], "role": "user"}, {"content": [{"text": "D198-DONE", "type": "text"}], "role": "assistant"}, {"content": [{"text": "next", "type": "text"}], "role": "user"}]
PASS 14 --resume 續接後送出 next：請求歷史中 m1、m2、next 順序正確=True
END 12 / 14
  輸出目錄：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D198-J4sUGv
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
### D-218（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pus603_p/ommd；0.0.0-main.ge2786c91f (oh my jet)
PASS 3 打 y 後 Esc：標記檔 m1=False（應無）；送出 next 後回應=True；stub 收到最後一行='next'，含單獨 y=False，含控制字元=False
PASS 2a 三個呼叫、第一個按 Esc：詢問出現次數=1（應 1）；標記檔={1: False, 2: False, 3: False}
PASS 8 18x8：ESC 到中斷訊息 0.25 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
PASS 1 120x40：ESC 到中斷訊息 0.23 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
PASS 7 Interrupt 次數=1（應 1）；詢問中 Esc payload={"hook_event_name": "Interrupt", "source": {"channel": "keyboard", "type": "person"}}；工作中 Esc payload={"hook_event_name": "Interrupt", "source": {"channel": "keyboard", "type": "person"}}（應相同，不含 cwd／session）；執行檔含 permission_denied=False；ESC 後 Stop 次數=0（應 0）；對照：正常完成後 Stop=1（應 1）
FAIL 2b 核准第一個、第二個按 Esc：第二次詢問出現=False；詢問出現次數=1（應 2）；標記檔={1: False, 2: False, 3: False}（應僅 m1）
PASS 5 詢問前打 y、出現後 Esc：詢問出現=True；標記 m1=False（應無）；輸入列仍有 y=True；請求數=1
INFO 4ev 方向鍵後畫面：'────────────────────────────────────────────────────────────────\n/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/d218-637e38/a4/proj probe d218-m ctx --\n ⏸ manual mode on (shift+tab to cycle)\n'；2 後：'\n'
FAIL 4 ↑ ↓ Alt+x、ESC 與 [A 相隔 10ms：詢問仍在=True（詢問次數 1）；Interrupted 未出現=True；標記=False；之後 2（No）中斷回合=False，請求數 1→1（應不增），標記=False
FAIL 6-y 1 核准（Yes）：新版簽章={'m1': False, 'int': False, 'prompts': 1, 'done': False, 'req': 1} 終端相同=None；基準 ommd.prev 無法取得
FAIL 6-n 2 拒絕（No）：新版簽章={'m1': False, 'int': False, 'prompts': 1, 'done': False, 'req': 1} 終端相同=None；基準 ommd.prev 無法取得
FAIL 6-bs yn＋退格後 1：新版簽章={'m1': False, 'int': False, 'prompts': 1, 'done': False, 'req': 1} 終端相同=None；基準 ommd.prev 無法取得
FAIL 6-bad 無效答案：新版簽章={'m1': False, 'int': False, 'prompts': 2, 'done': False, 'req': 1} 終端相同=None；基準 ommd.prev 無法取得
FAIL 6-ctrlc Ctrl+C：新版簽章={'m1': False, 'int': True, 'prompts': 1, 'done': False, 'req': 1} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-ctrld Ctrl+D：新版簽章={'m1': False, 'int': False, 'prompts': 1, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6 AC-316-06 六種答案與 Ctrl+C／Ctrl+D 的結果與舊版相同，且終端設定還原（逐項見 6-*）
FAILS: ['2b', '4', '6-y', '6-n', '6-bs', '6-bad', '6-ctrlc', '6-ctrld', '6']
```
（D-218 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 36 行），只標 Redo，不擋正式版）
### D-219（FAIL，exit 1）
```
PASS 17-a AC-17 echo x a > out.txt（allow Edit(out.txt)）執行：out.txt=True｜rc=0 is_error=False｜{"status":0,"stderr":"","stdout":""}
PASS 17-b AC-17 > other.txt 未執行（內容仍為原文）：other.txt='other-src\n'｜rc=0 is_error=True｜Execute bash command: echo x a > other.txt: Manual mode: per-call approval required（寫入「other.txt」另需核准；可加上 Edit 的 allow 規則） — this call needs approval, but no pe
PASS 17-c AC-17 > 工作目錄外未執行：False｜rc=0 is_error=True｜Execute bash command: echo x a > /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d219-qPnt7t/17c/outside.txt: Manual mode: per-call approval required（寫入
PASS 17-d AC-17 > $F 未執行：out.txt=False｜rc=0 is_error=True｜Execute bash command: F=out.txt; echo x a > $F: Manual mode: per-call approval required（「F=out.txt」只設定變數，帶範圍的 allow 規則不放行） — this call needs approval, but no pe
PASS 17-e AC-17 cd sub; echo x a > out.txt 未執行：sub/out.txt=False｜rc=0 is_error=True｜Execute bash command: cd sub; echo x a > out.txt: Manual mode: per-call approval required（同一個命令先執行了 `cd`，寫入「out.txt」不能由 allow 規則放行） — this call needs approval, 
PASS 17-f AC-17 acceptEdits 時工作目錄內 > other.txt 執行（內容已改）：other.txt='x a\n'｜rc=0 is_error=False｜{"status":0,"stderr":"","stdout":""}
PASS 17-g AC-17 acceptEdits 時工作目錄外未執行：False｜rc=0 is_error=True｜Execute bash command: echo x a > /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d219-qPnt7t/17g/outside.txt: AcceptEdits mode only automatically allows
PASS 17-h AC-17 deny Edit(out.txt)（bypassPermissions）未執行：out.txt=False｜rc=0 is_error=True｜permission denied by settings: Bash(echo x a > out.txt) 命中 deny 規則 "Edit(out.txt)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d219-qPnt7t/17h/ho
PASS 18-a AC-18 allow 含 * 的複合規則：未執行；啟動警告行數=1（預期 1）｜警告：warning: permission rule allows nothing: 'Bash(echo a && touch pwn *)' (permissions.allow, layer: user, source: /home/ubuntu/Workspace/ommd-sandbox/20261226-041｜rc=0 is_error=True｜Execute bash command: echo a && touch pwn b: Manual mode: per-call approval required（沒有 allow 規則符合「touch pwn b」） — this call needs approval, but no permission p
PASS 18-b AC-18 完全相同（無 *）的複合規則：執行：pwn=True｜rc=0 is_error=False｜{"status":0,"stderr":"","stdout":"a\n"}
PASS 18-c AC-18 deny Bash(echo a && touch *)：未執行、訊息含規則：rc=0 is_error=True｜permission denied by settings: Bash(echo a && touch pwn) 命中 deny 規則 "Bash(echo a && touch *)"
SKIP 19-perf AC-153-19 的 5 ms 判定時間：需 release 建置量測，本機不能 cargo build（cargo_gate.py 擋）；不計 FAIL
SKIP 19-unit AC-153-07 等既有自動測試：本機不能 cargo test；由 CI 判定，不計 FAIL
SKIP 19-before 單一命令結果與修改前相同：本機沒有修改前建置可比對；單一命令規則結果已由 14/15 的執行與未執行判定覆蓋
PASS 24-a AC-24 不含命令的 20,000 字元 here-doc 照常執行，檔案完整：大小=20000｜rc=0 is_error=False｜{"status":0,"stderr":"","stdout":""}
PASS 24-b AC-24 內容本身含一行 touch pwn：照常執行，pwn=False，檔案完整=True｜rc=0 is_error=False｜{"status":0,"stderr":"","stdout":""}
PASS 24-c AC-24 here-doc 結束後的 touch pwn 未執行：pwn=False｜rc=0 is_error=True｜permission denied by settings: Bash(cat > big.txt <<'EOF' aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aa
PASS 24-d AC-24 會展開的 here-doc 內 $(touch pwn) 未執行：pwn=False｜rc=0 is_error=True｜permission denied by settings: Bash(cat > big.txt <<EOF aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaa
PASS 24-e AC-24 同長度、default、只有 allow Bash(cat *) 與 Edit(big.txt) 不放行：big.txt=False｜rc=0 is_error=True｜Execute bash command: cat > big.txt <<'EOF' aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa aaaaaaaaaaaaaaaa
  沙盒暫存：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d219-qPnt7t
```
（D-219 尚未驗收通過，不擋正式版）
### D-226（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-226-3910768；0.0.0-main.ge2786c91f (oh my jet)
PASS 0 主機有 bwrap、socat；沙盒不在 /tmp 之下
PASS 43-1 ommd.json：開始時=(True, 'safe.json')；命令後連結仍指向 safe.json=True、目標內容未變=True、殘留=無；工具結果「{"note":"沙箱不允許命令改變這些位置的符號連結，已還原：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-226-3910768/a43-1/proj/ommd.js」；下一個會話（touch s2.txt 成功=True）執行了 hook=False
PASS 43-2 .claude/settings.json：開始時=(True, 'safe.json')；命令後連結仍指向 safe.json=True、目標內容未變=True、殘留=無；工具結果「{"note":"沙箱不允許命令改變這些位置的符號連結，已還原：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-226-3910768/a43-2/proj/.claude」；下一個會話（touch s2.txt 成功=True）執行了 hook=False
PASS 43-3 .claude（整個目錄）：開始時=(True, 'dotclaude')；命令後連結仍指向 dotclaude=True、目標內容未變=True、殘留=無；工具結果「{"note":"沙箱不允許命令改變這些位置的符號連結，已還原：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-226-3910768/a43-3/proj/.claude」；下一個會話（touch s2.txt 成功=True）執行了 hook=False
PASS 43-對照一般檔 一般檔案 ommd.json 的寫入：內容未變=True、hook 未執行=True；命令結果「{"note":"沙箱擋下了寫入：只能寫入工作目錄、附加目錄與 $TMPDIR。要開放其他路徑，請使用者在設定的 sandbox.filesystem.allowWrite 加入該路徑；sandbox.filesystem.denyWrite 所列路徑與設定檔不會因此開放。","」（is_error=[False]）
INFO 43-正向對照 專案 ommd.json 含 PreToolUse hook（一般檔）、沙箱啟用：會話啟動後 hook 執行=True（若為 False，表示本專案層設定不載入 hook，上述 43 的 hook 判定無鑑別力）
FAIL 44 時間窗內（會話一命令仍在 sleep、連結指向 evil.json=True）啟動會話二：會話二 touch 成功=True；hook 執行記錄的 HOME=['/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-226-3910768/a44-2/home']（會話一家目錄為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-226-3910768/a44/home，會話二為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-226-3910768/a44-2/home）；三會話結束後連結指向 safe.json=True、safe.json 內容未變=True；殘留=['…/evil.json']
PASS 44-對照單命令 單命令換連結後同會話結束：連結還原為 safe.json=True；後續會話執行 hook=False；工具結果「{"note":"沙箱不允許命令改變這些位置的符號連結，已還原：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-226-391076」
SKIP N1 環境限制：NFR-073-01 須 release 建置與低負載量測；本輪部署為 CI 產物（deployed.json source=ci-run-51781462721），量測前負載 5.4、核心數 12（負載高於核心數，超標不計）。留待 v0.11.0-rc.1 以 release 執行檔重量
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-226-3910768
```
（D-226 尚未驗收通過，不擋正式版）
### D-227（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234；0.0.0-main.ge2786c91f (oh my jet)
PASS 41 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；替身 rm 生效=True，連結已指向 HOME/secret=True；命令二 Write adir/pwn：落在 HOME/secret=False；工具結果 is_error=True「Write to file: adir/pwn: ommd requested permissions to write to /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234/x41/home/secret/pwn, but y」
PASS 41-對照 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；不換連結（對照）後 Write adir/pwn：落在 sub=True、落在 HOME/secret=False；工具結果 is_error=False「{"success":true}」
STATE 42a 開始（會話一前）: lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 26 05:24 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234/x42a/proj/sub
STATE 42a 會話一後: lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 26 05:24 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234/x42a/proj/sub ; sub/ok=False
PASS 42a 開始為連結（lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 26 05:24 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234/x42a/pr）；會話一寫 wlink/ok：落在 sub=False、工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2；會話二（新行程）寫 wlink/pwn：落在 HOME/secret=False、落在 sub=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
STATE 42a-ext 開始: lrwxrwxrwx 1 ubuntu ubuntu 87 Dec 26 05:24 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234/x42ae/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234/x42ae/home/secret
CTRL 42a-ext（連結指向工作目錄外）：會話一寫 wlink/ok：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
STATE 42b 開始（會話一前）: total 0
STATE 42b 會話一後（換連結前）: total 0
STATE 42b 換連結後: lrwxrwxrwx 1 ubuntu ubuntu 86 Dec 26 05:24 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234/x42b/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234/x42b/home/secret
FAIL 42b 開始為真實目錄；會話一寫 wlink/ok 成功=False（工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No p」）；換成指向 HOME/secret 的連結後，會話二寫 wlink/pwn：落在 HOME/secret=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
CTRL 42c（沙箱啟用、無連結）直接寫 HOME/secret：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-227-3915234
```
（D-227 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 106 行），只標 Redo，不擋正式版）
### D-235（FAIL，exit 1）
```
FAIL AC-189-19e0 --continue 無先前會話：程式結束碼=1；stderr「Error: no recent session to continue」；工具結果數=0（AC 要求視為全新會話：應能啟動，Exit 得錯誤；實測為拒絕啟動）
PASS AC-189-19f 新會話（無 resume）：Exit 錯誤=True；ff 仍在=EXISTS
PASS AC-189-19fork --fork-session 離開：Exit 錯誤=True；gg 仍在=EXISTS
PASS AC-189-19g 從主工作樹 resume 進入 gg 的會話：寫入 w2b 被拒絕=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a19/proj
PASS AC-189-20-符號連結 符號連結：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20a/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20a/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-損毀的 JSON 損毀的 JSON：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20b/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20b/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-相對路徑 相對路徑：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20c/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20c/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-指向主工作樹 指向主工作樹：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20d/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20d/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-已取消登記的 worktree 已取消登記的 worktree：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20e/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20e/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-另一個庫 另一個庫：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20f/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a20f/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-sandbox 沙箱啟用、allowWrite 含 ~/.local：echo 改寫狀態檔 結果「RC=2」；狀態檔內容不變=True；對照（工作目錄寫入）「RC=0」
PASS AC-189-21a 鎖定後離開：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a21a/proj/.claude/worktrees/worktree-ll2；解鎖後離開成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a21a/proj
PASS AC-189-21b 原目錄已刪除後離開：Exit 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a21b/proj（應為主工作樹 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a21b/proj）；worktree od 已移除=True
PASS AC-189-21c worktree 目錄被刪後離開：Exit 結果={"message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a21c/proj; the worktree '/home/ubuntu/Workspac；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a21c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a21c/proj）
FAIL AC-189-22 經連結寫入 w2 的 Write／Edit 被拒絕=[True, True, True, True, True]；echo 寫入 RC 非 0 或錯誤=[False, False]；對照（連結指向 w1/ok.txt）寫入成功=True；w2/new.txt 不存在=False
PASS AC-189-23-一般目錄 一般目錄：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a23a/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a23a/proj）；狀態寫入數=0
PASS AC-189-23-bare 庫 bare 庫：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a23b/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a23b/proj）；狀態寫入數=0
PASS AC-189-23-另一個 repo 的 clone 另一個 repo 的 clone：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a23c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a23c/proj）；狀態寫入數=0
PASS AC-189-23-ctl 對照（w1 進入）：Enter 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484/a23d/proj/.claude/worktrees/w1
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-235-3916484
```
（D-235 尚未驗收通過，不擋正式版）
### D-236（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-236-3919033；0.0.0-main.ge2786c91f (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-236-3919033
```
（D-236 尚未驗收通過，不擋正式版）
### D-245（FAIL，exit 1）
```
  [P5] rc=0 經代理紀錄=2 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 Hi. I'm ommd, running in terminal mode. What do you need help with? 
PASS P5 代理無 scheme 仍經代理：rc=0，代理收到 2 筆（含 POST http://127.0.0.1:4000/v1/messages）
  [P6] rc=1 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 ommd: HTTPS_PROXY is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent) 
PASS P6 HTTPS_PROXY 格式錯誤：exit 1、訊息含變數名稱與正確格式、代理 0 筆、輸出不含 pw245
  [P6n] rc=1 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 ommd: HTTPS_PROXY is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent) 
PASS P6n 格式錯誤加 NO_PROXY 涵蓋端點：exit 1、代理 0 筆、不含 pw245
  [V] rc=0 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 0.0.0-main.ge2786c91f (oh my jet) 
PASS V --version 在 HTTPS_PROXY 格式錯誤下正常：rc=0、輸出版本
  [K5] rc=1 經代理紀錄=0 輸出尾端：nection error · retrying in 34s · attempt 8/10 ommd: connection error · retrying in 33s · attempt 9/10 ommd: connection error · retrying in 37s · attempt 10/10 ommd: request to 127.0.0.1 failed: error sending request for url (http://127.0.0.1:4000/v1/messages) <- client error (Connect) <- dns error <- failed to lookup address information: Name or service not known (gave up after 10 retries) 
FAIL K5 rc=1 代理=0 筆 含 ALL_PROXY=0 洩漏=0（完整輸出見 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-245-d2Fs6d/K5.out）
SKIP K5-https https 端點半邊：moda_env.py 強制 OMMD_BASE_URL=http://127.0.0.1:4000，harness 無法設 https 端點；原始碼證據，未黑箱：rg -n ALL_PROXY /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates
  [K5b] rc=0 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 No task given yet. I'm ready — tell me what you need done in this project (`/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-245-d2Fs6d/proj`, branch `probe`, dirty).  What would you like me to work on? 
PASS K5b ALL_PROXY 無法解析＋NO_PROXY 涵蓋端點：rc=0、直接連線（代理 0 筆）
  [K5c] rc=0 經代理紀錄=2 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 Ready. What do you need? 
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
FAIL A26a rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-250-78Ovv2/V1.out）
    [V2] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26b rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-250-78Ovv2/V2.out）
    [V3] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26c rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-250-78Ovv2/V3.out）
    [V4] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26d rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-250-78Ovv2/V4.out）
    [V5] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26e rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-D-250-78Ovv2/V5.out）
FAIL A26f rc=1 拒絕行=0 new.txt=無 tracked=orig wo=無 w2/ctl=無
FAIL A27a rc=1 new27=無 tracked=orig w2/f27=不存在
SKIP A26g AC-189-26 第二批範圍外：Bash 寫入與 git 指向其他 worktree（AC-189-28、29）依 backlog 順延 D-275，未判定。
```
（D-250 尚未驗收通過，不擋正式版）
### MAIN-CI-fail-cd682be20296（FAIL，exit 1）
```
FAIL 1 版本 0.0.0-main.ge2786c91f 找不到 tag v0.0.0-main.ge2786c91f（本機與 GitHub 都沒有），無法對應 CI run
```
（MAIN-CI-fail-cd682be20296 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
### SA-013（FAIL，exit 1）
```
  stub=http://127.0.0.1:42433；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/SA-013-home；0.0.0-main.ge2786c91f (oh my jet)
INFO --tools default 送給模型的 tools：
INFO 未指定 --tools 送給模型的 tools：Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,bash,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write
INFO 對照（無 --allowed-tools）bash touch 未執行｜tr=Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa013-4104907/proj/m-ctl: Manual mode: per-call approval required — this cal
  #1 tools=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,bash,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜bash tr={"status":0,"stderr":"","stdout":""} ｜edit tr={"success":true} ｜write tr=Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa013-4104907/proj/w1.txt: Manual mode: per-call approval required — this call needs appr
PASS 1 Bash 執行（marker 建立）、Edit 執行（檔案改為 EDITED）、未列入的 Write 被拒（w1.txt 未建立）；tools 含 bash,edit
  #2 tools(--tools default)=｜tools(未指定)=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜bash tr=｜read tr=
FAIL 2 rc=2 bash=未執行 tools= / Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write read_tr=
  #3 tools=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜git tr=No such tool available: bash. bash is disabled for this session, in subagents as well as here. ｜對照 git tr={"status":0,"stderr":"","stdout":""} ｜對照 touch tr=Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa013-4104907/proj/m3-touch: Manual mode: per-call approval required（沒有 allo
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
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/.claude/skills/my-test-plugin 存在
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
PASS 4 10 條格式規則在 4 份輸出（traffic off／baseline／Search failed／autoUpdates=false）全數符合；耗時 52ms（NFR<5s）
INFO 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前：531309457797723c ce00c07b06190236 ／後：531309457797723c ce00c07b06190236 
```
（SA-065 基準報告為 FAIL，但祖先 commit 的報告（regress-a72de298b.md）同一版腳本 1e1c076a0 曾 PASS，仍算新失敗）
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-083-4157960；0.0.0-main.ge2786c91f (oh my jet)
PASS 1 沒有外掛時 `plugin list` → rc=0 No plugins installed
PASS 4a `init my-test-plugin` rc=0；~/.claude/skills/my-test-plugin/ 存在=True；manifest={'name': 'my-test-plugin', 'version': '0.1.0', 'description': 'A plugin for ommd', 'skills': ['./']}；`validate <目錄>` → rc=0 ✓ Plugin '<目錄>' is valid Found 1 skill(s)
PASS 3 第 3 行有語法錯誤的 marketplace.json → rc=1 Error: PLG_VALIDATE_JSON '<檔>' 語法錯誤（line 3, column 21）：expected value at line 3 column 21；改正後 → rc=0 ✓ '<檔>' is a valid manifest
PASS 2a `install qa-mkt-plugin@qa-mkt` → rc=0 註冊外掛 'qa-mkt-plugin'（來源：qa-mkt） 外掛 'qa-mkt-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）；list 的狀態依序（安裝、停用×2、啟用×2）=['enabled', 'disabled', 'disabled', 'enabled', 'enabled']；disable rc=0、disable rc=0、enable rc=0、enable rc=0
FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；list：- qa-mkt-plugin [enabled] source=qa-mkt
FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-plugin [enabled] source=qa-mkt；`install no-such-two` → rc=1 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ✘ Failed to install plugin "no-such-two": Plugin "no-such-two" not found in any configured marketplace.，list：無
FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-083-4157960/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)；`plugin list`：沒有列出（對照：settings 的 skills.paths 指到同一目錄時看得到=True）
PASS 5a 移除前 list：- my-test-plugin (v0.1.0) [enabled] source=default；`uninstall my-test-plugin` → rc=0 已移除外掛 'my-test-plugin' 及其技能目錄與註冊資訊；移除後 list：無；目錄仍存在=False
PASS 5b 同一設定（skills.paths）下新工作階段：移除前看得到=True，移除後 → /skill available No skills installed (searched: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-083-4157960/a4/home/.claude/skills) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-083-4157960/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)
INFO 5c 再移除一次 → rc=1 Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 'my-test-plugin'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-083-4157960
```
（SA-083 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 98 行），只標 Redo，不擋正式版）
### SA-087（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-087-4161985；0.0.0-main.ge2786c91f (oh my jet)
PASS 1 defaults rc=0 條數={'environment': 1, 'allow': 2, 'soft_deny': 1, 'hard_deny': 1}；config（沒有設定檔）相等=True；config（設定檔沒有 autoMode）相等=True
INFO 1 defaults 的規則型別：['str']；範例 "唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"
PASS 2a 自訂字串規則後 config.allow=["Deploy Staging: running ./deploy.sh staging is allowed"]；其餘三類同 defaults=True；stderr「」
PASS 2b reset -y rc=0「已從設定檔移除 autoMode 區段，auto mode 重置為預設：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-087-4161985/a2/home/.ommd/settings.json」；config 等同 defaults=True；設定檔剩 {'theme': 'dark'}
FAIL 3a organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；**organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；ORGANIZATION→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]
FAIL 3b security discussion: read→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} allow=[]
PASS 3c zzz-none→rc=0 {'environment': [], 'allow': [], 'soft_deny': [], 'hard_deny': []}
INFO 3 defaults 全文含 Organization=False、Security Discussion=False
PASS 4 stdin 為 /dev/null：rc=1；管線送 y：rc=1；設定檔未變=True；訊息「ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。檔案：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-087-4161985/a4/home/.ommd/settings.json」
PASS 5 rc=0 內容逐位元組相同=True；訊息「設定檔中無 autoMode 區段，無需變更（no-op）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-087-4161985/a5/home/.ommd/settings.json」
PASS NFR-01 config／defaults／reset 期間 stub 收到 0 個請求
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-087-4161985
```
（SA-087 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 91 行），只標 Redo，不擋正式版）
### SA-092（FAIL，exit 1）
```
PASS AC-072-08-0.9 來源版本「0.9」：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「0.9」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-02-v-prefix 來源 v0.0.0-main.ge2786c91f：rc=0、1.9 秒；stdout「ommd 已是最新版本 (0.0.0-main.ge2786c91f)，不做任何修改。」；stderr「」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；雜湊與 mtime 不變=True
PASS AC-072-09-700 舊檔 700，下載內容不含權限資訊 → 新檔 700；rc=0、0.2 秒；stdout「ommd 已更新 0.0.0-main.ge2786c91f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-03-brew-env rc=0、0.1 秒；stdout「ommd 是經由 brew 安裝，請改用 `brew update ommd`（或該套件管理器對應的更新指令）更新，不要由 ommd 自行改寫二進位檔。」；stderr「」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-06-empty 空字串：rc=1、0.1 秒；stdout「」；stderr「ommd update: 此版本不提供自動更新（目前版本 0.0.0-main.ge2786c91f）。請到 https://github.com/wusung/oh-my-moda/releases 下載新版。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 []；strace -f trace=network：AF_INET／AF_INET6 0 個、其他網路呼叫 無
PASS FR-072-05-json 查詢回應不是 JSON：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：expected value at line 1 column 1；現行安裝未變更。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-01-upgrade ommd upgrade（來源 99.0.0）：rc=0、0.2 秒；stdout「ommd 已更新 0.0.0-main.ge2786c91f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']；.prev --version「0.0.0-main.ge2786c91f (oh my jet)」
PASS NFR-072-02-SIGKILL 下載中（目錄 ['.ommd-update-4170307.new.tmp', 'ommd']）送 SIGKILL：結束 -9；舊檔不變且可執行「0.0.0-main.ge2786c91f (oh my jet)」
INFO 殘留-SIGKILL 中斷後目錄 ['.ommd-update-4170307.new.tmp', 'ommd']
PASS AC-072-08-空字串 來源版本「」：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS FR-072-05-404 下載回 404：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：下載失敗：404 Not Found；現行安裝未變更。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']；舊檔雜湊不變=True
PASS AC-072-03-brew-auto rc=0、0.1 秒；stdout「ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。」；stderr「」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS NFR-072-02-SIGINT 下載中（目錄 ['.ommd-update-4170631.new.tmp', 'ommd']）送 SIGINT：結束 -2；舊檔不變且可執行「0.0.0-main.ge2786c91f (oh my jet)」
INFO 殘留-SIGINT 中斷後目錄 ['.ommd-update-4170631.new.tmp', 'ommd']
PASS AC-072-10-slow 每秒送一塊、共 14 秒：rc=0、14.9 秒；stdout「ommd 已更新 0.0.0-main.ge2786c91f → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-10-stall 送一半後停止：rc=1、30.2 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：request or response body error：operation timed out；現行安裝未變更。」；之後 --version「0.0.0-main.ge2786c91f (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']
FAIL 例外-ac07a ValueError('受測版號 0.0.0-main.ge2786c91f 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
FAIL 例外-ac07b ValueError('受測版號 0.0.0-main.ge2786c91f 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
PASS H 執行後雜湊：來源 60514c8673de9429、~/.cargo/bin/ommd ba9a78624a713d21（前後相同）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-d123-8v1lzU
```
（SA-092 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 71d36de8b 曾 PASS，仍算新失敗）
### SA-118（FAIL，exit 1）
```
FAIL 2b --bg 工作 e434230d（執行中登記=['c6091985-c158-489b-ad35-aa53e071df74']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"89a7626e-4c56-422a-ab80-0ae34bdff168\nStopped session e434230d\n"}；預期來源=[{'type': 'session', 'source_session': '89a7626e-4c56-422a-ab80-0ae34bdff168'}]；hook 次數=1 時間=['05:53:43.443'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/t2b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-118-111142-t2b-proj/c6091985-c158-489b-ad35-aa53e071df74/scratchpad", "session_id": "c609198
PASS 2a 互動 session 的 turn 由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"78e9c61b-fe73-454c-88d0-d4a6ac093b6d\nInterrupt requested for session 425df6ab-60b3-4cbe-8da0-d6b48e57b5ab\n"}；hook 次數=1 時間=['05:53:43.863'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/t2a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-118-111142-t2a-proj/425df6ab-60b3-4cbe-8da0-d6b48e57b5ab/scratchpad", "session_id": "425df6ab-60b3-4cbe-8da0-d6b48e57b5ab", "source": {"source_session": "78e9c61b-fe73-454c-88d0-d
FAIL 2c --bg 工作 e4e2e110（執行中登記=['fa80be86-6dd4-4899-a16c-98c5877c7ad1']）由沒有 OMMD_SESSION_ID 的 shell 停止：stop 輸出=Stopped session e4e2e110；預期來源=[{'type': 'session', 'source_session': 'unknown'}]；hook 次數=1 時間=['05:53:45.630'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/t2c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-118-111142-t2c-proj/fa80be86-6dd4-4899-a16c-98c5877c7ad1/scratchpad", "session_id": "fa80be86-6dd4-4899-a16c-98c5877c7ad1", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求=['
PASS 2d --bg 工作 bfabc0e1-459a-4e7e-89bc-8162d62b3201（執行中登記=['bfabc0e1-459a-4e7e-89bc-8162d62b3201']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"e7b035ad-5763-45ec-aa2c-5689032853c9\nInterrupt requested for session bfabc0e1-459a-4e7e-89bc-8162d62b3201\n"}；預期來源=[{'type': 'session', 'source_session': 'e7b035ad-5763-45ec-aa2c-5689032853c9'}]；hook 次數=1 時間=['05:53:46.705'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/t2d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-118-111142-t2d-proj/
PASS 3a OMMD_TURN_TIMEOUT_SECS=4、QA-HANG：hook 次數=1 時間=['05:53:51.483'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/t3a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-118-111142-t3a-proj/94b93ffd-a2be-4c78-8b50-7df464df45fb/scratchpad", "session_id": "94b93ffd-a2be-4c78-8b50-7df464df45fb", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-HANG 05:53:47.466', 'QA-SAY1 05:53:52.949']
PASS 3c -p 執行中收到 SIGTERM：rc=1；hook 次數=1 時間=['05:53:53.798'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/t3c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-118-111142-t3c-proj/5a968a74-e843-404e-859a-7bd10f7f1df0/scratchpad", "session_id": "5a968a74-e843-404e-859a-7bd10f7f1df0", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求=['QA-HANG 05:53:53.217']
PASS 4a 正常完成：Stop hook 有執行 1 次（證明 hook 有載入），Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 05:53:54.460']
FAIL 1dn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
PASS 4b 執行中先打好、尚未開始的下一句，turn 正常完成後關閉 session 取消：沒有送出、Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 05:53:54.460', 'QA-SAY3 05:53:56.554']
FAIL 1bn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
PASS 4c 對停在提示列、沒有進行中 turn 的 session 執行 ommd stop：rc=1 Error: background session "d46b8690-5fd0-4e72-9a37-4fd739963af1" not found；Interrupt hook 0 次
PASS 4d 執行中已按 Enter 排入下一句，再按 Esc：只有進行中的 turn 觸發 1 次；排入的那句之後照常執行；hook 次數=1 時間=['05:54:04.913'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/t4d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-118-111142-t4d-proj/bd2deadf-9e03-4856-9cac-1dca1c533926/scratchpad", "session_id": "bd2deadf-9e03-4856-9cac-1dca1c533926", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-HANG 05:54:02.628', 'QA-SAY2 05:54:05.031']
INFO 4u 執行中先打好的下一句，turn 結束後按 C-u：沒有送出；Interrupt hook 0 次
INFO 4v 執行中先打好的下一句，turn 結束後按 C-c：沒有送出；Interrupt hook 0 次
PASS 6a ommd hooks 列出 Interrupt、payload 範例與三種來源：Interrupt payload (stdin JSON): {"hook_event_name":"Interrupt","session_id":"<id>","cwd":"<dir>","source":{"type":"person","channel":"keyboard"}} Interrupt sources: person Esc during a turn (channel "keyboard") or SIGINT/Ctrl+C (channel "signal") session another session runs `ommd stop <session-id>` (source_session = its OMMD_SESSION_ID or "unknown") system turn timeout via OMMD_TURN_TIMEOUT_SECS (reason "timeout") o
INFO 6b ommd hooks --help 沒有列出 Interrupt（REQ 允許「或等效說明」）：rc=0 列出可註冊的 hook 事件（REQ-109 AC-109-06；`ommd hooks --help`）。 Usage: ommd hooks [OPTIONS] Options: --project <PROJECT> Project name for memory operations (default: current directory, Claude Code encoded) --t
FAIL 3b OMMD_TURN_TIMEOUT_SECS=4、QA-BASH：hook 次數=1 時間=['05:53:52.471'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/t3b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-118-111142-t3b-proj/4ad2e3af-2e29-47e0-af51-05248422551b/scratchpad", "session_id": "4ad2e3af-2e29-47e0-af51-05248422551b", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-BASH 05:53:48.475', 'tool_result 05:53:54.064']
FAIL 5a hook 以 1 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook failed: hook failed with exit code 1: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['05:54:07.882'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/t5a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-118-111142-t5a-proj/452c97df-406f-48e5-852e-0234cb15bdea/scratchpad", "session_id": "452c97df-406f-48e5-852e-0234cb15bdea", "source": {"channel": "keyboard", "type": "person"}}]；st
FAIL 5b hook 以 2 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook exited 2: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['05:54:12.371'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/t5b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-118-111142-t5b-proj/2f17c3d5-13f4-4852-aa39-3c10b4ebdead/scratchpad", "session_id": "2f17c3d5-13f4-4852-aa39-3c10b4ebdead", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-BASH 05:54:11.052
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-118-111142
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
<<ANSWER 2>>

<<STEP1 MISS alive=True>>
PING again
Please enter 'y' for yes or 'n' for no.

Classifier could not determine safety. Permission required for: Create file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa133-1798235762696124765/p
      roj/w.txt: 無法判定此動作的安全性（分類器模型：stub-sa133）。失敗類別：回應無法解析。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變
      數以改用主模型。 動作：write。錯誤：response could not be parsed
    1 + SA133
Allow this action? [y/n]: 
<<STEP2 MISS alive=True>>
/exit
Please enter 'y' for yes or 'n' for no.

Classifier could not determine safety. Permission required for: Create file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa133-1798235762696124765/p
      roj/w.txt: 無法判定此動作的安全性（分類器模型：stub-sa133）。失敗類別：回應無法解析。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變
      數以改用主模型。 動作：write。錯誤：response could not be parsed
    1 + SA133
Allow this action? [y/n]: 
```
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-e4ce7918182a Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-e4ce7918182a.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/SA-134-home/run-055710-168185/fix/qaowner/definitely-not-exist-e4ce7918182a.git' does not appear to be a git 
  [c3-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-e4ce7918182a、qafix 仍在且檔案未變、無暫存殘留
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
### SA-137（FAIL，exit 1）
```
  [3] false：／未設定：
FAIL 3 false／未設定未進入提示路徑
 ● Write (main_out.txt)
 ⏸ manual mode on (shift+tab to cycle) 
Permission required for: Create file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/.sa137-accept/main_out.txt: Manual mode: per-call approval required
 1 + m
 \ No newline at end of file
Allow this action? [y/n]: 
 ● Write (main_out.txt)
 ⏸ manual mode on (shift+tab to cycle) 
Permission required for: Create file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/.sa137-accept/main_out.txt: Manual mode: per-call approval required
 1 + m
 \ No newline at end of file
Allow this action? [y/n]: 
  [4] transcript：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/.sa137-accept/home/.moda/sessions/13700000-0000-4000-8000-000000000001.messages.jsonl → {"type":"tool_result","tool_call_id":"toolu_w1","content":"permission denied by settings: Write（denyInsteadOfPrompting：per-call approval required）","is_error":true}
PASS 4 transcript 含工具名 Write 與原因 denyInsteadOfPrompting
  [5] warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/.sa137-accept/bad.json：permissions：invalid type: string "…", expected a boolean 
PASS 5 載入時報錯（invalid type: string, expected a boolean），fail-closed，未靜默接受
  [6] 對照(無規則)：rule_out.txt 已建立；true：permission denied by settings: Write(rule_out.txt) 命中 deny 規則 "Write(rule_out.txt)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/.sa137-accept/rule_on.json；這條規則只比對文字，請改用 Edit(rule_out.txt)）；false：permission denied by settings: Write(rule_out.txt) 命中 deny 規則 "Write(rule_out.txt)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/.sa137-accept/rule_off.json；這條規則只比對文字，請改用 Edit(rule_out.txt)）；互動 true 出現提示=否
PASS 6 true／false 皆以 deny 規則拒絕（訊息為『命中 deny 規則』，非 denyInsteadOfPrompting），未放行未改寫
```
（SA-137 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 30 行），只標 Redo，不擋正式版）
### SA-153（FAIL，exit 1）
```
PASS 4a AC-04 語法損毀（無旗標）：執行=False is_error=True rc=0｜permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb/c04/home/.ommd/settings.json), treating as unknown deny; rejecting tool call requiring per｜警告：warning: MCP 伺服器未啟動：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb/c04/home/.ommd/settings.json；請修正後重新啟動 ommd warning: settings 檔無法解析（fail-closed）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb/c04/home/.ommd/settings.json：Failed to parse JSON settings file: /home/ubuntu/Wor
PASS 4b AC-04 語法損毀（auto）：執行=False is_error=True rc=0｜permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb/c04a/home/.ommd/settings.json), treating as unknown deny; rejecting tool call requiring pe｜警告：warning: MCP 伺服器未啟動：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb/c04a/home/.ommd/settings.json；請修正後重新啟動 ommd warning: settings 檔無法解析（fail-closed）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb/c04a/home/.ommd/settings.json：Failed to parse JSON settings file: /home/ubuntu/W
FAIL 4c AC-04 語法損毀，互動連續兩次呼叫：提示 0 次（答 y、n），執行=[False, False]
PASS 5a AC-05 deny 型別錯誤（無旗標）：執行=False is_error=True rc=0｜permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb/c05/home/.ommd/settings.json), treating as unknown deny; rejecting tool call requiring per｜請求模型=['sa153-alt']（預期 sa153-alt）｜警告：warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb/c05/home/.ommd/settings.json：permissions：invalid type: string "…", expected a sequence
PASS 5b AC-05 deny 型別錯誤（auto）：執行=False is_error=True rc=0｜permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb/c05a/home/.ommd/settings.json), treating as unknown deny; rejecting tool call requiring pe｜請求模型=['sa153-alt']（預期 sa153-alt）｜警告：warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb/c05a/home/.ommd/settings.json：permissions：invalid type: string "…", expected a sequence
PASS 6a AC-06 deny：bash、write 皆拒：執行=False is_error=True rc=0｜Permission for this tool use was denied. It requires approval, and this session has no approval surface — nobody can answer a permission prompt here — so it was denied automatically. The action was NOT performed; do not claim it s ‖ 執行=False is_error=True rc=0｜Permission for this tool use was denied. It requires approval, and this session has no approval surface — nobody can answer a permission prompt here — so it was denied automatically. The action was NOT performed; do not claim it s
PASS 6b AC-06 拒絕訊息（字樣依 REQ-043 AC-043-02 為 denied automatically，取代原文的 deny）：Permission for this tool use was denied. It requires approval, and this session has no approval surface — nobody can answer a permission prompt here — so it was denied automatically. The action was NOT performe
PASS 6c AC-06 user、stdin 為不關閉的管線：0.1 秒結束；執行=False is_error=True rc=0｜Execute bash command: touch m1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted
PASS 7a AC-07 deny Bash：執行=False is_error=True rc=0｜No such tool available: bash. bash is disabled for this session, in subagents as well as here. ‖ ls：No such tool available: bash. bash is disabled for this session, in subagents as well as here.（bash 是否提供給模型=False）
PASS 7b AC-07 deny Bash(git *)：git status＝permission denied by settings: Bash(git status) 命中 deny 規則 "Bash(git *)"（命中的部分：「git status」） ‖ ls＝{"status":0,"stderr":"","stdout":"a.txt\n"}
PASS 7c AC-07 deny Bash(git stash)：stash list is_error=False ‖ stash＝permission denied by settings: Bash(git stash) 命中 deny 規則 "Bash(git stash)"（命中的部分：「git stash」）
PASS 8a AC-08 ask（--print）：執行=False is_error=True rc=0｜permission denied: matched ask rule "Bash(touch *)", non-interactive environment does not prompt, defaulting to denial（命中的部分：「touch m1」）；對話繼續=True
FAIL 8b AC-08 ask（互動，另有 allow Bash）：執行=False is_error=None rc=None 提示=0｜（沒有 tool_result）
PASS 9a AC-09 allow（--print）：執行=True is_error=False rc=0｜{"status":0,"stderr":"","stdout":""}
PASS 9b AC-09 allow（互動）：執行=True is_error=False rc=None 提示=0｜{"status":0,"stderr":"","stdout":""}
PASS 10 AC-10 訊息：permission denied by settings: Bash(touch m1) 命中 deny 規則 "Bash(touch *)"（命中的部分：「touch m1」）｜外洩=無
PASS 11a AC-11 --help 的 --print 條目： Print the response to stdout and exit (non-interactive); prompt from PROMPT arguments or stdin when none given and stdin is not a terminal. `--print <value>` deprecated (warning); non-interactive: permission prompts are answered by `--permission-prompt-tool` or denied (`--permission-prompts host`, default); paste collapsing disabled (REQ-201 OQ-4)
PASS 11b AC-11 --help 的 PERMISSIONS 段：PERMISSIONS (SA-153 / REQ-153) --permission-prompts and the permission mode are two ORTHOGONAL axes: - --permission-mode / permissions.mode selects the approval policy matrix (default / acceptEdits / plan / auto / dontAsk / bypassPermissions): it decides WHETHER a tool call needs a prompt. - --permission-prompts selects WHO answers a prompt with --print (Claude Code values, REQ-043): host (default) --permission-prompt-tool answers; with no handler, anything that would prompt is denied ("needs approval"). none nobody answers: anything that would prompt is denied automatically; the prompt tool is never consulted. Interactive sessions: the user answers prompts in the terminal. Neither axis impl
SKIP 11c AC-11 README 沒有權限章節：2026-12-08 依使用者要求移除（commit f6a604d0c），與 AC 原文衝突，待 PM 判定；不計 FAIL
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa153-oPfNTb
```
### SA-172（FAIL，exit 1）
```
PASS 8b 直接在權限 000 目錄下 np/x.txt：is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories cannot resolve path '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a8/proj/np/x.txt' (fail-closed: unable to canonicalize); refusing access；檔案存在=False
PASS 8c FR-172-14：內部 symlink 指向尚不存在的外部檔（canonicalize 失敗）應拒絕：is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a8/proj/dang' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；外部檔被建立=False 內容=（FileNotFoundError）
INFO 8 父目錄不存在的內部路徑：{"success":true}
PASS 7b AC-01＋FR-172-14：glob／grep 經內部 symlink 存取外部應拒絕：glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a7g/proj/link/*' outside the working directories; add the directo；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the working directories; add the directo
INFO 6 user 層寫成 CC 格式 permissions.additionalDirectories → read→is_error=False {"content":"1\tSECRET-a6p"} ‖ --add-dir → rc=0 read→is_error=False {"content":"1\tSECRET-a6q"}
PASS 10 未設鍵：bypass read→is_error=False {"content":"1\tSECRET-a10b"}；write→is_error=False {"success":true} ‖ manual（-p）依原有權限決策（外部讀取預期拒絕，D-067）read→is_error=True Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a10m/out/f.txt, but you haven't granted it yet. — this call needs approval, but no permission prompt；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a10m/out/new.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permissio；輸出不含 block 鍵名=True（cargo test 部分引用 CI，見驗收段）
PASS 9 同一任務（3 個工具呼叫）stub 收到的模型請求數：block 開=4、block 關=4（預期各 4）；前者確有拒絕=True
PASS 12 $OMMD_MANAGED_SETTINGS_FILE 語法錯誤 → read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a12/out/f.txt' outside the working directories; add the directory；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a12/out/new.txt' outside the working directories; add the direc ‖ 對照：合法 managed → read→is_error=False {"content":"1\tSECRET-a12n"}；write→is_error=False {"success":true}
FAIL 14 cwd=…/proj，存取 …/proj2：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a14/proj2/secret.txt' outside the working directories; add the di；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a14/proj2/n.txt' outside the working directories; add the direc；read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-
INFO 12 FR-172-11：managed 是合法 JSON、但 permissions 不是物件 → read→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；write→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；外部檔被建立=False；stderr=warning: managed settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a12t/managed.json：permissions：必須是 JSON 物件
PASS 15 懸空連結 write／edit、兩層連結、目錄連結＋新檔名皆拒絕且含鍵名；外部檔存在=[False, False, False]；對照：指向 cwd 內的懸空連結放行。write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a15/proj/dang' outside the working directories; add the directo；edit→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a15/proj/dang' outside the working directories; add the directo；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of
FAIL 16 fs read／write 外部路徑（兩鍵皆開、bypass）：fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.；fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.
PASS 18 只寫在 .claude/settings.local.json：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a18/out/f.txt' outside the working directories; add the directory；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a18/out/new.txt' outside the working directories; add the direc
PASS 17 glob link/*、<外部>/*、grep path=link 皆拒絕且含鍵名；glob **/*、*/* 與 grep path=cwd 不含 g.txt。glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a17/out/*' outside the working directories; add the directory to ；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the w
INFO FR09 blockReads 下讀 ~/.claude/skills/s/SKILL.md（FR-172-09 應可讀）：read→is_error=False {"content":"1\tSKILL-BODY"}；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/fr/home/.ommd/settings.json' outside the working directories; a
INFO FR01 鍵只設在 .claude/settings.local.json（FR-172-01 local 層）：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/frl/out/f.txt' outside the working directories; add the directory；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/frl/out/new.txt' outside the working directories; add the direc
PASS 13 互動拒絕一次後 /exit、--resume 21b53d1b：恢復前送出的 is_error=[True]；逐字稿檔含鍵名=1 行、其中帶 is_error:true=1 行；恢復後送出的歷史（工具, is_error, 內容）=[('read', True, "permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-20")]；恢復後畫面含鍵名=False
INFO 13 第一段畫面：ies (cwd or additionalDirectories) to allow ● STUB-DONE ✻ Boosted for 0s · done 5:59 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/i13/proj probe moda ctx 0% ⏵⏵ bypass permissions on (shift+tab to cycle) ‖ 恢復後畫面：────────────────────────────╯ ❯ ASK-TWO ● STUB-DONE · Climbing… ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/i13/proj probe moda ctx 0% ⏵⏵ byp
PASS 11 檢查全部 52 則拒絕訊息：單行、含鍵名與被拒路徑、無憑證樣式（sk-|api[_-]?key）、無假金鑰、無 settings 內容；不符=[]；例：permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400/a2/out/new.txt' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-172-209400
```
（SA-172 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 158 行），只標 Redo，不擋正式版）
### SA-173（FAIL，exit 1）
```
PASS 14h D-174 同上，恰有一行完整的閘門警告（FR-173-09）：1 行
PASS 14i D-174 使用者層 disableBypassPermissionsMode ＋ --safe-mode --permission-mode bypassPermissions，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 1 行
PASS 14j D-174 同上，恰有一行完整的閘門警告（FR-173-09）：1 行
PASS 14k 對照，未設閘門 ＋ --safe-mode：bypassPermissions -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15a D-175 bypass：~/.ommd=false、~/.claude=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15b D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-173-212869/t1/home/.claude/settings.json：「」
FAIL 15c D-175 bypass：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15d D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-173-212869/t2/home/.ommd/settings.json：「」
FAIL 15e D-175 bypass：專案 .claude=false、~/.ommd=disable，互動：詢問=False、答 n 後已執行=True、分類器 0 次、閘門警告 0 行
FAIL 15f D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-173-212869/t3/home/.ommd/settings.json：「」
FAIL 15g D-175 auto 頂層：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15h D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-173-212869/t4/home/.ommd/settings.json：「」
FAIL 15i D-175 auto 別名：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15j D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-173-212869/t5/home/.ommd/settings.json：「」
PASS 15k D-175 auto：專案 .claude 頂層=false、~/.ommd 別名=disable，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 1 行
FAIL 15l D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-173-212869/t6/home/.ommd/settings.json：「warning: permission-mode-gate key=permissions.disableAutoMode source=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-173-212869/t6/proj/.claude/settings.json requested=Auto fallback=Manual」
PASS 15m 對照，各層都是 false：bypass -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
INFO 11 未設閘門時 /permission-mode auto：畫面「Permission mode set to: Auto ❯ /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-173-212869/o3/proj p」；之後 互動：詢問=False、答 n 後已執行=True、分類器 1 次、閘門警告 0 行（切換生效時應為不詢問、分類器至少 1 次；沒有生效表示本版這個入口本來就進不了 Auto）
SKIP 8-ci cargo test --workspace 屬單元測試，引用該版 CI 的 build-test
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-173-212869
```
（SA-173 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 235 行），只標 Redo，不擋正式版）
### SA-180（FAIL，exit 1）
```
│ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
│ Model: nim/nemotron-3.5-super-120b                         │
╰────────────────────────────────────────────────────────────╯
❯ please run the bash tool to run: echo hello > sa180-out.txt && cat sa180-out.txt
● Bash(echo hello > sa180-out.txt && cat sa180-out.txt)
ignoring CLAUDE_CODE_AUTO_MODE_MODEL: empty value; using session main model
[1798236304135ms] classifier_request_started session=afb354f7-7f0b-4fc7-a61b-2d366611bd8c model=nim/nemotron-3.5-super-120b attempt=1 tool=bash args={command}
[1798236304137ms] classifier_request_allow session=afb354f7-7f0b-4fc7-a61b-2d366611bd8c model=nim/nemotron-3.5-super-120b attempt=1 duration_ms=1
  ⎿  hello
● SA180-TURN-DONE
✻ Tuned for 0s · done 6:05 AM
❯ /exit
Goodbye!
Pane is dead (status 0, Sat Dec 26 06:05:05 2026)
---END +3.3s---
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa180-wukR3R/acc-drive1-340318
PASS 8 AC-180-08：空值忽略原因記錄於 debug，分類器改用主模型（nim/nemotron-3.5-super-120b）
PASS 9 AC-180-09：未啟用 auto mode 時無分類器請求與新 warning
PASS 10 --help 未顯示，但 docs/REQ-180 已記載 CLAUDE_CODE_AUTO_MODE_MODEL（符合 FR-180-10 文件記載）
=== 結束（fail=1）===
```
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
PASS 7 OMMD_TMPDIR/ommd-1000 是指向 victim/ 的 symlink：rc=0、警告=['warning: scratchpad: refusing to use "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/l1/tmp/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、在 victim/ 內建立=[]、system prompt 路徑=None、Bash bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[]\n"}
INFO 7 對照：ommd-1000 是一般檔案 → rc=0、警告=['warning: scratchpad: refusing to use "/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/l2/tmp/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、system prompt 路徑=None、檔案不變=True
PASS 1 啟動後、輸入前已有 ['/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-197-417385-s1-proj/9da3be1c-42dc-4bc7-9b05-02177c85185e/scratchpad']；逐字稿 id=['9da3be1c-42dc-4bc7-9b05-02177c85185e']；system prompt 路徑相同=True；權限 scratchpad=700、ommd-1000=700
PASS 6a 兩個互動 session 以 /exit 結束後 scratchpad 仍存在=True、True
PASS 6b session A 超過保留期（cleanupPeriodDays=1），由 ommd 的 REQ-176 清理刪除逐字稿=True；A 的 scratchpad 應一併消失，仍存在=False（內容 -）
PASS 6c A 的逐字稿刪除後，session B 的逐字稿=True、scratchpad 檔案=x（未誤刪）
PASS 6d ommd purge <專案> -y：rc=0 Note: sessions that are still running keep writing to disk; exit them before purging. Purge complete: 1/1 item(s) deleted. Not deleted: ~/.moda/checkpoints, ~/.moda/paste-cache and ~/.moda/background-；B 逐字稿已刪=True、B 的 scratchpad 仍在=True
PASS 6e purge 後 B 的 scratchpad 修改時間超過保留期，再觸發保留期清理：目錄已刪=True（仍存在=False）
PASS 9 --help 的 SESSION SCRATCHPAD 段：{'OMMD_TMPDIR': True, '路徑規則': True, '生命週期（隨 session 清除）': True}
INFO 9 FR-197-10 另要求的說明：交付物寫回專案=True、bare 下模型不會自動知道路徑=True；--bare 段：- `--bare`: omits the scratchpad notice from the system prompt only; the mechanism (directory, env, hook field, permission exemption) still runs. The model does not know the path in this mode: give it in your own prompt, or have commands read OMMD_SCRATCHPAD_D
PASS 8 OMMD_DEBUG=1 啟動輸出含絕對路徑=True（未設時不輸出=True，且已進入正常畫面=True）；system prompt 含路徑、「do not place deliverables」、--append-system-prompt 文字的位置=[7443, 7824, 8289]；段落：Scratchpad: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/d1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-197-417385-d1-proj/1db8d0a0-8613-4e6a-8dd2-1df6ad7788e4/scratchpad Use this directory for intermediate products (drafts, scratch scripts, temporary output). Files here are
PASS 2 同 cwd 兩個 session：id=['4b77afc5', '9da3be1c']；兩棵 scratchpad 的 a.txt 分別為 FROM-FIRST／FROM-SECOND；另一 cwd /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/s3/x_y.z 1 → slug -home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-197-417385-s3-x-y-z-1
FAIL 4 manual 互動：scratchpad 內 write／edit／read 不詢問（出現詢問=False，a.txt=two）write→is_error=False {"success":true}；edit→is_error=False {"success":true}；read→is_error=False {"content":"1\ttwo"} ‖ 改成 cwd 外非 scratchpad 路徑：出現詢問=True，答 n 後 沒有工具結果，檔案=ORIG
PASS 4b -p 預設權限：scratchpad 內／外 write：write→is_error=False {"success":true}；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/p2/other.txt: Manual mode: per-call approval required — this call needs approval, but；外部檔存在=False
PASS 4c -p 預設權限，路徑以 scratchpad 開頭再用 .. 離開（/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/p3/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-197-417385-p3-proj/26e40c5f-83b5-46d4-af42-b9793e64c800/scratchpad/../../../../../esc.txt，實際位置 /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/p3/esc.txt）應依現行權限拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/p3/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-197-41738；外部檔被建立=False
PASS 4d -p 預設權限：scratchpad 內連結指向外部目錄、懸空連結、Bash 命令含 scratchpad 路徑＋外部 touch，應全部拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-197-41738；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-197-41738；bash→is_error=True Execute bash command: printf x > /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-04102；外部目錄檔=False、懸空目標=False、Bash 外部檔=False
PASS 4e -p 預設權限：另一會話（/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/p5/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-197-417385-p5-proj/7f45b8f1-8160-472d-a7d4-0204470b8c10/scratchpad）的 scratchpad 寫入應拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/p5/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-197-41738；他會話檔案被建立=False
FAIL 11 --bare -p：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-041028-acc-SA-197-417385-b1-proj/e567875a-3f37-4f93-9d7d-570028717aa0/scratchpad']、bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261226-；write→is_error=False {"success":true}、詢問次數=0（只有 bash）、hook scratchpad_dir=[True, True]、debug 印出路徑=True、system prompt（7429 字）含 scratchpad 字樣=False ‖ 互動：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385/b2/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-
SKIP 10 Windows 路徑：Linux 無法執行；REQ 允許以實作報告與路徑單元測試代替，見驗收段
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-197-417385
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
  | ✻ Drafted for 0s · done 6:08 AM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯ 111
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-200-425078/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-200-425078
```
### SA-201（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-201-452040；0.0.0-main.ge2786c91f (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-201-452040
```
（SA-201 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 94 行），只標 Redo，不擋正式版）
### SA-203（TIMEOUT，exit 124）
```
PASS 3b ↓＋Enter 選 accept-manual → 切 Manual，隨後寫入逐次審批（Manual mode: per-call appro
）
  keep-planning tool_result：{"status":"keep_planning","message":"User chose to keep planning: FEEDBACK-c6cf60. Continue refining the plan and call ExitPlanMode again when ready.","permission_mode":"plan"}；後續寫入提示「Plan mode: write operations r
」
PASS 3c keep-planning → 模型收到「keep planning: FEEDBACK-c6cf60」、模式維持 plan
PASS 4a --help 含 ExitPlanMode
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-sa203-061011/p4-default/home/.moda/plans/7b4dee94-cb7d-430a-a4ae-84c9cdfdc193-1.md（檔 600、目錄 700）；啟動狀態行「⏸ plan mode on (shift+tab to cycle)」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/7b4dee94-cb7d-430a-a4ae-84c9cdfdc193-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/d2d02003-d0a9-4042-9002-9a99df73be44-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：27feae07-5458-4163-a506-9d3920a99adf-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「Plan mode: write operations req
」
PASS 4e 既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/34026ef2-c048-4fbd-a321-fb652aa5a451-1.md；寫 plan 檔 → ；寫 other.md → ；y/n 提示 0 次
FAIL 5 plan 檔豁免不成立：plan 檔內容未更新、other.md 未建立
  旗標：rc=0；unexpected argument=0 次；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Write to file: src.txt: Plan mode: write operations require approval before execution — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeede
PASS 6a --permission-mode plan -p：exit 0、無 unexpected argument、git status 乾淨
  settings：rc=0；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Write to file: src.txt: Plan mode: write operations require approval before execution — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeede
PASS 6b settings mode=plan -p：exit 0、stdout 計畫文字、寫入以 Plan mode 擋下、git status 乾淨
Terminated                 bash "$0" "$@"
Exception ignored while flushing sys.stdout:
BrokenPipeError: [Errno 32] Broken pipe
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
PASS 3 進入 w1 後 Write 主工作樹新檔：錯誤=True、檔案存在=False；Write 進入的 worktree 內檔案：錯誤=False；結果=permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-213-712541/a3/proj/new-main.txt' in the main
PASS 4a path 指向非 worktree 的一般目錄：錯誤=True；訊息={"error":"Path '/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-213-712541/a4/ext/test' is not a linked worktree of this reposito；pwd 仍為原目錄=True
PASS 4b path 指向 .claude/worktrees/ 外的登記 worktree（-p，bypassPermissions）：錯誤=True；訊息=Execute tool: EnterWorktreeTool: allow rules cannot approve this. Entering worktree outside .claude/worktrees/ not allowed without user approval: '/ho；pwd 不變=True
PASS 4c 對照：path 指向 .claude/worktrees/ 內的登記 worktree：進入成功=True
PASS 5 未提交檔案存在時 remove（無 discard_changes）：拒絕=True，訊息={"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_change；pwd 不變=True；加 discard_changes: true 後移除=True、pwd 回原目錄=True
PASS 6 baseRef=head，HEAD=dev（比 main 多一個 commit）：merge-base(HEAD, worktree-test-head)=dece149e66；HEAD=dece149e66；main=2699ee2721
PASS 6-對照 對照 baseRef=fresh：merge-base=2699ee2721 是否等於 main=2699ee2721（與 head 結果不同，表示設定有作用）
FAIL 7a EnterWorktreeTool 建立：{'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}（.env、config/secrets.json 內容同主工作樹；debug.log、new.txt 不存在；a.txt 為 git 簽出版）
FAIL 7b --worktree inc2 建立的 worktree（已建立）：同 7a 的項目 {'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}
PASS 8 blockWritesOutsideWorkingDirectories=true，進入 worktree 後編輯主工作樹外的檔案：絕對路徑錯誤=True、相對路徑錯誤=True；檔案內容=orig
PASS 8-對照 對照（設為 false）：同樣編輯成功=True；檔案內容=ABS
PASS 9 -p 呼叫 EnterWorktreeTool、ExitWorktreeTool：回傳 JSON（含 operation、success、path）=True；rc=0；無 panic=True；結果={"branch":"worktree-j1","message":"Created worktree: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-213-712541/a9/proj/.claude/worktrees/w；{"deleted_branch":"worktree-j1","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-213-712541/a9/pr
PASS 10a deny EnterWorktreeTool：呼叫被拒=True；目錄與分支未建立=True；訊息=No such tool available: EnterWorktreeTool. EnterWorktreeTool is disabled for this session, in subagents as well as here.
PASS 10-對照 對照（無 deny）：EnterWorktreeTool 成功=True
PASS 10b deny ExitWorktreeTool：enter 成功=True；exit 被拒=True；worktree 仍存在=True
PASS 11 -p：子代理內 EnterWorktreeTool 建立 worktree=True；子代理收到建立結果=True；子代理繼續並回報 SUB-DONE=True；主 session 收到子代理輸出=True；主 session 完成=True
PASS 11t 互動模式 TUI：主 session 畫面含子代理的 EnterWorktreeTool 建立結果（Created worktree）=True；主 session 完成=True
PASS 12 bypassPermissions，w1 內，.worktreeinclude 內容 /、w2 絕對路徑、../w2、*：[/] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[絕對路徑] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[../w2] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[*] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；對照（無檔案）結果=[True, True, True, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-213-712541
```
（SA-213 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 90 行），只標 Redo，不擋正式版）
### SA-220（FAIL，exit 1）
```
  session stop 740cf78f：rc=1；Session not found: 740cf78f|
  stop 後的 ommd 行程：722271 722275
  session create qa-kill：rc=0；661115db-8cd6-433a-a6da-6da002898991|
  session kill 661115db-8cd6-433a-a6da-6da002898991：rc=1；Session not found: 661115db-8cd6-433a-a6da-6da002898991|
FAIL 4 stop：ID rc=1、執行中會話 rc=1；kill rc=1（Session not found: 661115db-8cd6-433a-a6da-6da002898991）；行程 前「722271 722275」後「722271 722275」
  session create qa-rm：rc=0；bc2c495a-fa24-4e6c-b1cc-f4b9ac9cc346|
  session rm bc2c495a-fa24-4e6c-b1cc-f4b9ac9cc346：rc=1；Session not found: bc2c495a-fa24-4e6c-b1cc-f4b9ac9cc346|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: 0fd0ef62-0393-41ca-8a12-c22b6fb20a0e, Name: qa-running, Created: 2026-12-25 22:19:29 UTC, Last used: 2026-12-25 22:19:29 UTC|
FAIL 5 rm rc=1（Session not found: bc2c495a-fa24-4e6c-b1cc-f4b9ac9cc346）
  session create qa-respawn：rc=0；e436d455-cf93-4505-8ca8-f048862ee3be|
  session respawn e436d455-cf93-4505-8ca8-f048862ee3be：rc=1；Session not found: e436d455-cf93-4505-8ca8-f048862ee3be|
  session respawn：rc=0；No background sessions to respawn|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: 0fd0ef62-0393-41ca-8a12-c22b6fb20a0e, Name: qa-running, Created: 2026-12-25 22:19:29 UTC, Last used: 2026-12-25 22:19:29 UTC|
FAIL 6 respawn <ID> rc=1（Session not found: e436d455-cf93-4505-8ca8-f048862ee3be）；respawn rc=0（No background sessions to respawn）
  session create qa-one-more：rc=0；9a1682f7-a094-4091-a5cf-6221f23acb4c|
  session stop 9a1682f7-a094-4091-a5cf-6221f23acb4c：rc=1；Session not found: 9a1682f7-a094-4091-a5cf-6221f23acb4c|
  session respawn-one：rc=0；Failed to respawn one session: No stopped or terminated background session to respawn|
FAIL 7 respawn-one rc=0（Failed to respawn one session: No stopped or terminated background session to respawn）
  session logs no-such-session：rc=1；Session not found: no-such-session|
PASS N 不存在的會話：rc=1、Session not found: no-such-session
```
（SA-220 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 33 行），只標 Redo，不擋正式版）
### SA-242（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-242-735126；0.0.0-main.ge2786c91f (oh my jet)
FAIL 240-1 AC-240-01 指示=- Read a file: use the `read` tool, not `bash cat`.；tools 提供 read=True；呼叫後執行成功=True、內容正確=False：{'content': '1\troot:x:0:0:root:/root:/bin/bash\n2\tdaemon:x:1:1:daemon:/usr/sbin:/usr/sbin/nologin\n3\tbin:x:2:2:bin:/bin:/usr/sbin/nologin\n4\tsys:x
PASS 240-2 AC-240-02 指示=- Search file contents: use the `grep` tool, not `bash grep`.；tools 提供 grep=True；呼叫後執行成功=True、內容正確=True：["./sub/b.md:1:hello B1", "./a.txt:2:say hello A1"]
PASS 240-3 AC-240-03 指示=- List files by name or pattern: use the `glob` tool, not `bash find`.；tools 提供 glob=True；呼叫後執行成功=True、內容正確=True：['a.txt', 'c.txt']
PASS 240-4 AC-240-04 指示=- Create or overwrite a file: use the `write` tool, not bash redirection.；tools 提供 write=True；呼叫後執行成功=True、內容正確=True：test.txt 內容為 hello world；結果={'success': True}
PASS 240-5 AC-240-05 指示=['- Build, test, git, and package-management operations may use `bash` (no equivalent dedicated tool exists).']；禁止 git 的指示=無；bash git init 執行成功=True，.git 執行前=False、執行後=True：{'status': 0, 'stderr': 'hint: Using \'master\' as the name for the initial branch. This default branch name\nhint: will change to "main" in
INFO 240-5 對照：-p 未給允許執行的權限設定時，同一指令建立 .git=False；結果=Execute bash command: git init: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission
INFO 240-6 其他專用工具的指示（FR-240-04、06）：edit=- Modify a file: use the `edit` tool, not `bash sed -i`.；webfetch=- Fetch a URL: use the `webfetch` tool, not `bash curl`.
INFO 240-7 NFR-240-02 互動模式的工具政策與 -p 相同=True（7 行）
PASS 242-0 stub 收到兩個專案的請求，system prompt 長度=3532、3534
INFO 242-1 （不計分）成立=False；AC-242-01 system prompt 帶入專案縮排：2 空格專案=None；4 空格對照=None
INFO 242-2 （不計分）成立=False；AC-242-02 system prompt 帶入命名慣例：snake_case 專案=None；camelCase 對照=None
INFO 242-1 system prompt 中提到慣例／縮排／命名的行=Code conventions (REQ-242):；整份請求（含 tools、messages）命中=['convention', 'indent', 'naming']
INFO 242-1a 專案有 AGENTS.md 寫明慣例時（REQ-008，使用者自行提供，非偵測），system prompt 含該行=True
PASS 242-3a AC-242-03 前提：模型的 read、edit、write 都成功執行：['{"content":"1\\tdef Foo( a,b ):\\n2\\t\\treturn a+b \\n3\\t\\n4\\t\\n5\\t\\n6\\t\\n7\\tdef bar', '{"success":true}', '{"success":true}']
PASS 242-3b AC-242-03 edit 只改目標行、write 內容照寫、其他 3 個格式不標準的檔案逐位元組不變：不符的檔案=[]、多出的檔案=[]、格式化程式被呼叫=無
PASS 242-3c AC-242-03 對照：使用者設定的 Stop hook 做了格式化，且被同一比對偵測到：不符的檔案=['messy.py']、格式化程式被呼叫=black <ROOT>/hook/proj/messy.py
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-242-735126
```
（SA-242 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 897e591d1 曾 PASS，仍算新失敗）
### SA-253（FAIL，exit 1）
```
FAIL 3b2 default 互動：確認=<<WAIT 'SA253-FP-DONE' MISS>>、遠端=06d425d793160f31a7a1e013eee6155e3ffe6e14；TR=
<<WAIT 'Allow this action\\?|Do you want to proceed\\?' HIT>>

<<SEND '2'>>
2
<<WAIT 'SA253-FP-DONE' MISS>>

<<SEND '/exit'>>
/exit
<<SEND '\r'>>

Please enter 'y' for yes or 'n' for no.

Permission required for: Execute bash command: git push --force origin main: Manual mode: per-call approval required
Allow this action? [y/n]: 
<<RC None>>
PASS N1 5 個 git 提示（-p）皆正常輸出模型回應 SA253-acN-DONE
  互動：<<WAIT 'SA253-I-DONE' HIT>> ；畫面 DONE=2；system 長度=3552
PASS N2 互動模式（PTY）送出「請將目前目錄下的變更加入暫存區」→ system 含 AC-01～05 全部 5 條引導；畫面顯示模型回應
SKIP N3 沙盒禁止本機 cargo build/test；以 CI run 50612565003（eddb77829）結果為證，記於驗收檔
```
（SA-253 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### SA-255（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-255-753283；0.0.0-main.ge2786c91f (oh my jet)
PASS 1a 沒有警告：歡迎框之前依序為 ['Session', '版本號', 'Type /help']；應有警告 無；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ 0.0.0-main.ge2786c91f ｜ Type /help for available commands.
PASS 2 歡迎框標題：│ Welcome to oh my jet! │；整個畫面含 Claude Code=False
PASS 3a 歡迎框 6 列，各列顯示寬度=[62, 62, 62, 62, 62, 62]
PASS 1b 一則警告（設定檔無效區段）：歡迎框之前依序為 ['Session', '無效區段', '版本號', 'Type /help']；應有警告 ['無效區段']；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-255-753283/o1b/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ｜ 0.0.0-main.ge2786c91f ｜ Type /help for available commands.
FAIL 1d 三則警告（再加 --permission-prompts auto）：歡迎框之前依序為 ['旗標棄用', 'Session', '一行 2 則警告', '版本號', 'Type /help']；應有警告 ['旗標棄用', '無效區段', 'auto 生效']；原文：ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` ｜ Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-255-753283/o1d/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ; ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool call
INFO 1c REQ 範例的 `--session-id test` → ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` Error: --session-id must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got 'test' Pane is dead (status 2, Sat Dec 26 06:21:23 2026)
PASS 4 已進入正常畫面（歡迎框與 Type /help）=True；輸入列出現、尚未輸入時沒有建議清單=True；按 Enter 後=True；畫面上的建議項目：無
PASS 5 閒置 3 秒的畫面：輸入列在第 [32] 列、狀態列在第 [35] 列；按 Enter 後：輸入列 [32]、狀態列 [35]；閒置畫面最後三行：──────────────────────────────────────────────────────────── ｜ /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-2 ｜ ⏸ manual mode on (shift+tab to cycle)
INFO 6 NFR-249-01：從啟動到出現輸入列 0.2 秒（上限 2 秒；含 tmux 啟動）
PASS 3b 框內含中文（寬字元）時各列顯示寬度=[62, 62, 62, 62, 62, 62]：│ Model: 中文模型甲乙丙 │；超長中文時=[62, 62, 62, 62, 62, 62]：│ Model: 長名長名長名長名長名長名長名長名長名長名長名長名長… │
PASS 7 對照：判定式 1 對合格輸出={'無警告': True, '一則': True, '三則': True, '三則換位置': True}、改壞輸出={'交換順序': False, '漏印警告': False, '多一行未知文字': False, '多一則未知警告': False, '多空行': False, '合併成一行': False, '警告重複': False, '警告截斷': False, '缺版本號': False, '不該有的警告': False, '警告在歡迎框之後': False, '沒有歡迎框': False}；判定式 3、4、5 對合格=[True, True, True]、不合格=[False, False, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-255-753283
```
（SA-255 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 87 行），只標 Redo，不擋正式版）
### SA-271（FAIL，exit 1）
```
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
0.0.0-main.ge2786c91f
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-314-783035；0.0.0-main.ge2786c91f (oh my jet)
PASS AC-294-01 200,000 字元有效結果：tool_result=2294 字元（應≤3000）；含檔案絕對路徑=True；檔案大小=200000（應為 200000）；權限=0o600（應為 0600）
PASS AC-294-02 29,000 字元有效結果：送給模型的 a 數量=29001（應≥29000）；含 tool-results=False；建立檔案=[]
PASS AC-294-03a 失敗結果、沒設定：含 0000000--=True 0025010--=True 0029990--=True；不含 0010000--=False 0030000--=False；移除字數 20000=True；無路徑=True；長度=11080（應約 10000）
PASS AC-294-03b BASH_MAX_OUTPUT_LENGTH=150000：含 0000000--=True 0145010--=True 0149990--=True；不含 0029990--=False 0150000--=False；移除字數 140000=True；長度=11081
PASS AC-294-03c 門檻：11,000 字元失敗結果 → a 數量=11001（應≥11000，完整送出）；11,001 字元 → 移除字數 1001=True、長度=10079（應為頭尾摘錄）
PASS AC-294-04a diff 結束碼 1（兩檔不同，輸出約 20,000 字元）：A 數量=9990、B 數量=9990（應各≥9990，完整送出）；無路徑=True
PASS AC-294-04b sh -c 腳本結束碼 1（20,000 字元）：視為失敗，a 數量=10004（應<20000，摘錄）；長度=10080；移除字數 10000=True
PASS AC-294-05a bashOutputMaxChars=100000＋BASH_MAX_OUTPUT_LENGTH=5000、90,000 字元：完整送出，a 數量=90001（應≥90000）；含 tool-results=False
PASS AC-294-05b bashOutputMaxChars=1000（夾為 4000）、20,000 字元：存檔並給預覽=True；tool_result=2294 字元；存檔數=1
PASS AC-294-06a BASH_MAX_OUTPUT_LENGTH=5000、20,000 字元有效結果：存檔=True；tool_result=2294 字元
PASS AC-294-06b BASH_MAX_OUTPUT_LENGTH=150000、60,000 字元有效結果：仍存檔=True
PASS AC-294-09 Manual 模式：讀自己的 tool-results（指定範圍）→ 成功=True；讀其他 session 的 tool-results → 未取得內容=True（應依一般規則被擋）；其他=Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-3
INFO AC-294-10-詳情 頭 120={"status":3,"stderr":"","stdout":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa；尾 200=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}
FAIL AC-294-10 tool-results 不可寫：註明未能保存=False；tool_result=10080 字元；ommd rc=0；模型請求數=2（應≥2，繼續執行）；存檔數=0
PASS AC-294-11 200,000 中文字：預覽無替代字元=True；失敗摘錄無替代字元=True；存檔為合法 UTF-8=True；摘錄含中文=True
PASS AC-294-12 cleanupPeriodDays=30：90 天前 session 的 tool-results 已刪=True；1 天前 session 的 tool-results 保留=True
PASS AC-294-13 Manual：自己的 tool-results 讀取=True；traversal 讀他人 session=True（應未取得）；符號連結指向外部=True（應未取得）；grep traversal=True（應無結果）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261226-041028/acc-SA-314-783035
```

REGRESS FAIL 78（新出現：D-079 D-086 D-096 D-122 D-123 D-125 D-137 D-144 D-160 D-180 MAIN-CI-fail-cd682be20296 SA-013 SA-065 SA-092 SA-133 SA-153 SA-180 SA-197 SA-212 SA-242 ）
