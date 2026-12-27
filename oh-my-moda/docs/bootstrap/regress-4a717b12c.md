# 驗收回歸 4a717b12c（/home/ubuntu/.cargo/bin/ommd 0.0.0-main.g4a717b12c (oh my jet)（固定副本 sha256 ce4fd2981b5b）；2026-12-28 02:25:21；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111）
**執行檔中途更換：** 開始時 /home/ubuntu/.cargo/bin/ommd 為 0.0.0-main.g4a717b12c (oh my jet)（sha256 ce4fd2981b5b），結束時為 0.0.0-main.gf61cf6073 (oh my jet)（sha256 b1bccc526dfa）；本輪全程使用開始時固定的副本。
上一份：oh-my-moda/docs/bootstrap/regress-4fd711993.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（317 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | FAIL | 0 | 1 | 0 | 60s | 077cf8127 |
| CC-ALLTOOLS | PASS | 3 | 0 | 5 | 0s | 023e3f5e3 |
| D-004 | FAIL | 2 | 1 | 2 | 0s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 64s | 077cf8127 |
| D-008 | PASS | 4 | 0 | 0 | 1s | 077cf8127 |
| D-009 | PASS | 4 | 0 | 2 | 2s | 3d9bf9e76 |
| D-017 | PASS | 5 | 0 | 2 | 6s | 077cf8127 |
| D-018 | PASS | 5 | 0 | 1 | 4s | d09364d19 |
| D-019 | PASS | 3 | 0 | 9 | 1s | 077cf8127 |
| D-020 | FAIL | 6 | 1 | 0 | 6s | 1862089ca |
| D-021 | PASS | 4 | 0 | 1 | 3s | 077cf8127 |
| D-022 | PASS | 7 | 0 | 0 | 3s | 92be55764 |
| D-023 | FAIL | 16 | 1 | 0 | 72s | b4cede656 |
| D-025 | PASS | 1 | 0 | 2 | 1s | 077cf8127 |
| D-026 | PASS | 3 | 0 | 3 | 0s | 077cf8127 |
| D-027 | FAIL | 9 | 1 | 2 | 172s | 077cf8127 |
| D-028 | PASS | 4 | 0 | 5 | 0s | 27c6540ef |
| D-030 | PASS | 5 | 0 | 2 | 1s | 077cf8127 |
| D-031 | FAIL | 1 | 3 | 1 | 1s | 077cf8127 |
| D-032 | PASS | 9 | 0 | 1 | 1s | f7329ca4c |
| D-033 | FAIL | 1 | 2 | 1 | 36s | 077cf8127 |
| D-034 | PASS | 11 | 0 | 0 | 2s | 077cf8127 |
| D-035 | PASS | 7 | 0 | 0 | 2s | 077cf8127 |
| D-036 | TIMEOUT | 6 | 3 | 1 | 600s | a80036fb6 |
| D-038 | PASS | 10 | 0 | 0 | 4s | 077cf8127 |
| D-039 | PASS | 7 | 0 | 0 | 6s | cd916ffdc |
| D-040 | PASS | 4 | 0 | 1 | 11s | e12b6a4da |
| D-043 | PASS | 8 | 0 | 0 | 12s | 077cf8127 |
| D-044 | FAIL | 6 | 2 | 0 | 2s | 077cf8127 |
| D-045 | PASS | 7 | 0 | 1 | 5s | 077cf8127 |
| D-048 | PASS | 18 | 0 | 0 | 9s | f0ae01771 |
| D-049 | PASS | 4 | 0 | 0 | 136s | f0ae01771 |
| D-050 | PASS | 7 | 0 | 0 | 4s | f0ae01771 |
| D-051 | PASS | 9 | 0 | 0 | 29s | f0ae01771 |
| D-052 | PASS | 9 | 0 | 0 | 9s | 3d9bf9e76 |
| D-053 | PASS | 13 | 0 | 0 | 3s | d09364d19 |
| D-055 | PASS | 4 | 0 | 0 | 1s | f0ae01771 |
| D-056 | PASS | 5 | 0 | 0 | 65s | d09364d19 |
| D-057 | FAIL | 8 | 2 | 0 | 24s | 8da87724c |
| D-058 | PASS | 18 | 0 | 0 | 5s | 3d9bf9e76 |
| D-059 | PASS | 3 | 0 | 0 | 4s | f720b247b |
| D-060 | PASS | 19 | 0 | 0 | 3s | f0ae01771 |
| D-062 | PASS | 7 | 0 | 0 | 2s | 5093a0b7b |
| D-063 | PASS | 5 | 0 | 0 | 7s | f0ae01771 |
| D-064 | PASS | 15 | 0 | 0 | 19s | f0ae01771 |
| D-065 | PASS | 6 | 0 | 1 | 3s | 771c08870 |
| D-066 | PASS | 12 | 0 | 0 | 2s | 162060b06 |
| D-067 | PASS | 22 | 0 | 0 | 1s | 00ac43849 |
| D-070 | PASS | 11 | 0 | 0 | 33s | 3d9bf9e76 |
| D-071 | FAIL | 10 | 1 | 0 | 11s | f0ae01771 |
| D-075 | PASS | 7 | 0 | 0 | 4s | 0801cd7df |
| D-076 | PASS | 4 | 0 | 0 | 3s | f0ae01771 |
| D-077 | PASS | 4 | 0 | 1 | 4s | 192c358e0 |
| D-079 | FAIL | 17 | 3 | 0 | 3s | f0ae01771 |
| D-081-ext | PASS | 2 | 0 | 0 | 13s | ce3b3a1a6 |
| D-081 | PASS | 13 | 0 | 0 | 42s | ec5155d7b |
| D-082 | PASS | 6 | 0 | 0 | 2s | 3d9bf9e76 |
| D-083 | PASS | 17 | 0 | 0 | 7s | 1cecfc99c |
| D-084 | PASS | 10 | 0 | 0 | 2s | 3905be420 |
| D-085 | PASS | 14 | 0 | 0 | 3s | 1cecfc99c |
| D-086 | FAIL | 14 | 2 | 0 | 5s | 1cecfc99c |
| D-088 | PASS | 21 | 0 | 0 | 33s | 1cecfc99c |
| D-089-moda-ui | FAIL | 0 | 4 | 0 | 15s | bdae1069d |
| D-089 | PASS | 5 | 0 | 1 | 1s | efa363da7 |
| D-091 | PASS | 5 | 0 | 0 | 1s | a5d73f5d9 |
| D-092 | PASS | 13 | 0 | 0 | 3s | 1cecfc99c |
| D-093 | PASS | 2 | 0 | 0 | 5s | f719ad87a |
| D-094 | PASS | 48 | 0 | 0 | 4s | 48cad05d0 |
| D-095 | PASS | 117 | 0 | 1 | 38s | faa473c2d |
| D-095-supp | FAIL | 13 | 2 | 0 | 27s | aaadbd824 |
| D-096 | PASS | 13 | 0 | 0 | 3s | 3a83da4b5 |
| D-100 | FAIL | 18 | 4 | 0 | 31s | 2824f33ad |
| D-101-collision | PASS | 4 | 0 | 0 | 0s | 92d6006db |
| D-101 | TIMEOUT | 3 | 0 | 0 | 301s | f67ad3d3a |
| D-102 | PASS | 4 | 0 | 0 | 40s | 854bc1c2d |
| D-103 | PASS | 20 | 0 | 0 | 13s | 2206dfd62 |
| D-105-real | PASS | 0 | 0 | 0 | 3s | 9b337c96a |
| D-105 | FAIL | 13 | 1 | 0 | 80s | 2b7c9c54d |
| D-106-screen | PASS | 0 | 0 | 0 | 15s | 1452f39e0 |
| D-106 | TIMEOUT | 38 | 0 | 0 | 301s | 155aa958b |
| D-112 | PASS | 3 | 0 | 1 | 12s | 1dc393eaa |
| D-112-timeout | PASS | 0 | 0 | 0 | 31s | 3f2055df1 |
| D-113-paths | PASS | 0 | 0 | 0 | 1s | 31914a2cd |
| D-113 | PASS | 47 | 0 | 1 | 19s | e6621c5fb |
| D-114 | PASS | 29 | 0 | 0 | 258s | 3e2fdbfc5 |
| D-115-host | PASS | 0 | 0 | 0 | 4s | df54f1144 |
| D-115 | PASS | 16 | 0 | 0 | 1s | 126355277 |
| D-116 | FAIL | 8 | 1 | 0 | 4s | 865d57ac2 |
| D-117 | PASS | 32 | 0 | 0 | 2s | aeb263caa |
| D-122 | FAIL | 0 | 12 | 0 | 30s | 1cecfc99c |
| D-123 | FAIL | 27 | 3 | 0 | 42s | 162060b06 |
| D-124 | PASS | 5 | 0 | 0 | 20s | e27cccf39 |
| D-125 | PASS | 24 | 0 | 0 | 24s | cb9dd64df |
| D-127 | PASS | 3 | 0 | 0 | 2s | bb3b687bf |
| D-128 | PASS | 48 | 0 | 0 | 14s | 1f89677fa |
| D-129 | PASS | 0 | 0 | 2 | 0s | be44d3c28 |
| D-130 | PASS | 4 | 0 | 0 | 1s | 39782cf62 |
| D-131 | PASS | 11 | 0 | 0 | 2s | 79d28d256 |
| D-134 | PASS | 6 | 0 | 0 | 1s | 74f93e380 |
| D-135 | PASS | 91 | 0 | 2 | 24s | 0d0ed1b7d |
| D-137 | PASS | 46 | 0 | 0 | 12s | 207bbcf86 |
| D-138 | PASS | 16 | 0 | 0 | 11s | fd7259df7 |
| D-140 | PASS | 15 | 0 | 0 | 3s | c945469e4 |
| D-141 | PASS | 20 | 0 | 0 | 7s | 1f439d97d |
| D-142 | PASS | 21 | 0 | 0 | 2s | 865d1f484 |
| D-144 | PASS | 11 | 1 | 0 | 18s | 60a93ee44 |
| D-148 | FAIL | 69 | 5 | 0 | 8s | 87715da0c |
| D-149 | TIMEOUT | 0 | 1 | 0 | 300s | a4f21e035 |
| D-150 | PASS | 0 | 0 | 3 | 0s | b5ed890a5 |
| D-151 | PASS | 15 | 0 | 6 | 283s | 58d730e98 |
| D-152 | TIMEOUT | 2 | 0 | 0 | 301s | adfaf5683 |
| D-155 | PASS | 16 | 0 | 0 | 114s | bb5816e50 |
| D-156 | PASS | 4 | 0 | 2 | 16s | fcde94c9b |
| D-159 | FAIL | 3 | 2 | 0 | 9s | 5361829f4 |
| D-160 | PASS | 9 | 0 | 0 | 38s | e6cdeb146 |
| D-163 | PASS | 9 | 0 | 1 | 26s | ae046b31d |
| D-164 | FAIL | 13 | 28 | 0 | 46s | 34798c75c |
| D-165 | PASS | 36 | 0 | 0 | 3s | a2a866d62 |
| D-171 | PASS | 20 | 0 | 0 | 6s | 00df7f9f8 |
| D-172 | PASS | 57 | 0 | 0 | 17s | 8d63620dd |
| D-174 | FAIL | 27 | 2 | 1 | 30s | 177023cab |
| D-177 | PASS | 36 | 0 | 2 | 44s | b722ac3cf |
| D-178 | PASS | 100 | 0 | 0 | 23s | 6244c2910 |
| D-179 | FAIL | 34 | 2 | 0 | 8s | 814c8b66b |
| D-180 | PASS | 47 | 0 | 0 | 92s | c07e8689e |
| D-181 | PASS | 28 | 0 | 0 | 18s | 6e6255c21 |
| D-182 | PASS | 25 | 0 | 0 | 3s | aeba3e429 |
| D-183 | FAIL | 12 | 1 | 0 | 3s | d4d37e8da |
| D-184 | TIMEOUT | 0 | 0 | 0 | 300s | de2c52546 |
| D-189 | PASS | 17 | 0 | 0 | 37s | 1fa2c3396 |
| D-193 | PASS | 16 | 0 | 1 | 2s | 9d16d18bb |
| D-194 | PASS | 11 | 0 | 2 | 1s | 40b43e6e2 |
| D-195 | PASS | 8 | 0 | 0 | 48s | 33ee832ad |
| D-196 | FAIL | 29 | 1 | 1 | 252s | 1c1c690c2 |
| D-197 | PASS | 0 | 0 | 2 | 0s | 8159043c0 |
| D-198 | PASS | 14 | 0 | 1 | 87s | e038fa361 |
| D-200 | PASS | 10 | 0 | 1 | 59s | 681fac944 |
| D-201 | PASS | 15 | 0 | 1 | 10s | 8cdfab842 |
| D-203 | PASS | 25 | 0 | 0 | 7s | ab1491a10 |
| D-204 | PASS | 4 | 0 | 0 | 1s | a3dcc8808 |
| D-207 | PASS | 15 | 0 | 1 | 26s | 059602436 |
| D-209 | PASS | 15 | 0 | 2 | 36s | c7540d6c2 |
| D-211 | PASS | 6 | 0 | 0 | 32s | efbbf46a7 |
| D-212 | PASS | 18 | 0 | 0 | 16s | ff264915a |
| D-213 | PASS | 9 | 0 | 0 | 39s | 66511bf11 |
| D-214 | PASS | 7 | 0 | 0 | 46s | 8d5409b44 |
| D-215 | PASS | 8 | 0 | 1 | 10s | 28693e558 |
| D-216 | PASS | 7 | 0 | 2 | 29s | 96faae3ba |
| D-217 | TIMEOUT | 9 | 0 | 0 | 301s | eb2c7b75e |
| D-218 | FAIL | 7 | 9 | 0 | 24s | e7789d60d |
| D-219 | PASS | 174 | 0 | 4 | 64s | 1948fafab |
| D-221 | FAIL | 3 | 1 | 4 | 0s | 4bfb745fc |
| D-223 | PASS | 11 | 0 | 0 | 1s | 5c5d4353d |
| D-224 | PASS | 7 | 0 | 0 | 173s | 84ff9f3b4 |
| D-226 | PASS | 7 | 0 | 1 | 34s | c74d61fa8 |
| D-227 | FAIL | 3 | 1 | 0 | 1s | ccf3e3381 |
| D-228 | PASS | 13 | 0 | 0 | 2s | 08e1a9e2d |
| D-231 | FAIL | 4 | 3 | 0 | 1s | 8c3538e9e |
| D-233 | FAIL | 1 | 2 | 0 | 1s | d80b430ba |
| D-234 | FAIL | 1 | 1 | 0 | 0s | c867c081e |
| D-235 | FAIL | 32 | 2 | 0 | 8s | ee6b547c8 |
| D-236 | FAIL | 8 | 2 | 0 | 76s | 007af8d16 |
| D-242 | PASS | 30 | 0 | 3 | 9s | a9cbcad73 |
| D-244 | PASS | 4 | 1 | 0 | 4s | c7c0b563a |
| D-245 | TIMEOUT | 4 | 1 | 1 | 300s | 39510b3ec |
| D-248 | TIMEOUT | 2 | 1 | 0 | 300s | 61d91456e |
| D-249 | FAIL | 0 | 10 | 4 | 2s | c352af163 |
| D-250 | FAIL | 0 | 7 | 1 | 1s | 8d4e194aa |
| D-251 | PASS | 9 | 0 | 0 | 21s | c4f0e01ff |
| D-252 | PASS | 7 | 0 | 3 | 43s | 9ef298bd3 |
| D-258 | PASS | 11 | 0 | 4 | 97s | 1b75b63dd |
| D-263 | PASS | 11 | 0 | 0 | 1s | cbed3cbcb |
| D-264 | PASS | 15 | 0 | 0 | 18s | 748b8a288 |
| D-266 | PASS | 12 | 0 | 0 | 1s | 95bebce2c |
| D-267 | TIMEOUT | 104 | 0 | 0 | 300s | 0d6605d77 |
| D-268 | TIMEOUT | 2 | 0 | 0 | 300s | 5ca108a52 |
| D-270 | PASS | 35 | 0 | 0 | 2s | 31bc04b98 |
| MAIN-CI-fail-cd682be20296 | FAIL | 0 | 1 | 0 | 1s | 1cecfc99c |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 2s | 1cecfc99c |
| REBRAND-oh-my-jet-1 | PASS | 6 | 0 | 2 | 6s | d09364d19 |
| REFAC-003 | PASS | 5 | 0 | 2 | 1s | 5d92547af |
| REFAC-006 | PASS | 5 | 0 | 2 | 1s | f03a05a98 |
| SA-001 | PASS | 7 | 0 | 0 | 1s | d09364d19 |
| SA-008 | TIMEOUT | 2 | 1 | 0 | 301s | 1cecfc99c |
| SA-011 | PASS | 6 | 0 | 0 | 61s | 1cecfc99c |
| SA-013 | FAIL | 5 | 1 | 0 | 3s | 1cecfc99c |
| SA-015 | PASS | 11 | 0 | 0 | 4s | 81cc8329f |
| SA-016 | PASS | 6 | 0 | 0 | 10s | 1cecfc99c |
| SA-018 | PASS | 5 | 0 | 0 | 2s | d09364d19 |
| SA-039 | PASS | 7 | 0 | 0 | 2s | 1cecfc99c |
| SA-042 | PASS | 3 | 0 | 0 | 1s | c952bed90 |
| SA-043 | PASS | 8 | 0 | 0 | 3s | 1cecfc99c |
| SA-044 | PASS | 3 | 0 | 0 | 1s | c952bed90 |
| SA-045 | PASS | 3 | 0 | 0 | 1s | c952bed90 |
| SA-051 | FAIL | 2 | 3 | 0 | 10s | c36320b6a |
| SA-052 | PASS | 3 | 0 | 0 | 1s | c952bed90 |
| SA-055 | PASS | 4 | 0 | 0 | 161s | f3bb825f0 |
| SA-057 | 不在此版 | - | - | - | - | - |
| SA-058 | FAIL | 4 | 1 | 0 | 2s | 5361829f4 |
| SA-060 | PASS | 31 | 0 | 0 | 60s | 897e591d1 |
| SA-060-swe-ommd-handoff-location-defect | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 D-034）） | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 1s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | FAIL | 0 | 1 | 3 | 240s | 1e1c076a0 |
| SA-061 | PASS | 4 | 0 | 0 | 91s | 1e1c076a0 |
| SA-062 | PASS | 12 | 0 | 0 | 3s | d09364d19 |
| SA-063 | FAIL | 9 | 2 | 0 | 1s | 1e1c076a0 |
| SA-064 | PASS | 10 | 0 | 1 | 3s | 162060b06 |
| SA-065 | FAIL | 2 | 2 | 0 | 3s | 8658faa2e |
| SA-066 | PASS | 10 | 0 | 0 | 3s | d09364d19 |
| SA-067 | FAIL | 3 | 2 | 0 | 1s | 1e1c076a0 |
| SA-073 | PASS | 5 | 0 | 0 | 1s | 1e1c076a0 |
| SA-074 | PASS | 3 | 0 | 0 | 28s | 1e1c076a0 |
| SA-076 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-077 | FAIL | 0 | 2 | 0 | 91s | f3bb825f0 |
| SA-078 | PASS | 4 | 0 | 0 | 4s | d09364d19 |
| SA-079 | PASS | 2 | 0 | 0 | 1s | 1e1c076a0 |
| SA-081 | PASS | 8 | 0 | 0 | 3s | 5361829f4 |
| SA-082 | FAIL | 8 | 3 | 0 | 8s | 5361829f4 |
| SA-083 | FAIL | 6 | 3 | 0 | 5s | f0c9a1edc |
| SA-084 | PASS | 5 | 0 | 0 | 1s | 1e1c076a0 |
| SA-085 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-065，驗收以 SA-065 為準）） | - | - | - | - | - |
| SA-086 | PASS | 13 | 0 | 0 | 7s | f0c9a1edc |
| SA-087 | FAIL | 7 | 2 | 0 | 0s | 2556cf894 |
| SA-088 | PASS | 12 | 0 | 0 | 1s | 2556cf894 |
| SA-089 | PASS | 20 | 0 | 0 | 6s | f18cb9c21 |
| SA-090 | FAIL | 3 | 1 | 0 | 91s | 1e1c076a0 |
| SA-091 | PASS | 5 | 0 | 0 | 1s | 2556cf894 |
| SA-092 | FAIL | 27 | 3 | 0 | 42s | 71d36de8b |
| SA-093 | PASS | 40 | 0 | 0 | 17s | 8745cb9e5 |
| SA-094 | PASS | 2 | 0 | 6 | 1s | 1e1c076a0 |
| SA-095 | FAIL | 4 | 2 | 0 | 281s | 1e1c076a0 |
| SA-096 | PASS | 10 | 0 | 0 | 49s | 1e1c076a0 |
| SA-097 | FAIL | 0 | 1 | 5 | 0s | 2d8dc4be6 |
| SA-098 | PASS | 1 | 0 | 6 | 1s | 2d8dc4be6 |
| SA-099 | FAIL | 3 | 1 | 1 | 1s | 2d8dc4be6 |
| SA-100 | PASS | 11 | 0 | 0 | 39s | cc8abc6cf |
| SA-101 | PASS | 5 | 0 | 0 | 3s | 2d8dc4be6 |
| SA-102 | PASS | 6 | 0 | 1 | 2s | d09364d19 |
| SA-103 | FAIL | 4 | 2 | 0 | 161s | 2d8dc4be6 |
| SA-104 | PASS | 8 | 0 | 0 | 18s | 2d8dc4be6 |
| SA-105 | PASS | 8 | 0 | 0 | 1s | 2d8dc4be6 |
| SA-107 | PASS | 2 | 0 | 2 | 1s | 27c6540ef |
| SA-110 | PASS | 13 | 0 | 1 | 41s | 2d8dc4be6 |
| SA-111 | PASS | 9 | 0 | 0 | 209s | 00ce63d8b |
| SA-113 | FAIL | 10 | 1 | 0 | 1s | 2d8dc4be6 |
| SA-114 | TIMEOUT | 4 | 0 | 0 | 300s | c255723cb |
| SA-117 | PASS | 14 | 0 | 0 | 2s | d09364d19 |
| SA-118 | FAIL | 15 | 7 | 0 | 56s | 341e47786 |
| SA-119 | FAIL | 23 | 1 | 0 | 2s | 234005d5f |
| SA-121 | PASS | 6 | 0 | 0 | 31s | 2d8dc4be6 |
| SA-124 | PASS | 6 | 0 | 0 | 1s | 2d8dc4be6 |
| SA-130 | PASS | 6 | 0 | 0 | 32s | 2d8dc4be6 |
| SA-131 | PASS | 6 | 0 | 1 | 15s | d09364d19 |
| SA-133 | FAIL | 7 | 1 | 0 | 37s | ff14e56ec |
| SA-134 | FAIL | 11 | 3 | 0 | 20s | 2d8dc4be6 |
| SA-137 | PASS | 6 | 0 | 0 | 10s | a5b12b4c4 |
| SA-142 | PASS | 8 | 0 | 0 | 1s | b7514cb36 |
| SA-153 | PASS | 36 | 0 | 1 | 31s | 9c85f26d5 |
| SA-172-19 | PASS | 12 | 0 | 0 | 2s | 3fac5e7f2 |
| SA-172 | FAIL | 24 | 1 | 0 | 3s | 4b72bb84a |
| SA-173 | PASS | 75 | 0 | 1 | 79s | 37fbb337a |
| SA-175 | PASS | 43 | 0 | 1 | 7s | 8ea2f0ef0 |
| SA-176 | PASS | 16 | 0 | 0 | 25s | 21837f2a9 |
| SA-180 | PASS | 13 | 0 | 0 | 57s | a8088f6f2 |
| SA-184 | FAIL | 23 | 2 | 1 | 18s | 0ae7f6c17 |
| SA-196 | PASS | 21 | 0 | 0 | 121s | b7514cb36 |
| SA-197 | FAIL | 18 | 2 | 1 | 13s | d861fa742 |
| SA-200 | FAIL | 16 | 1 | 0 | 72s | b4cede656 |
| SA-201 | FAIL | 12 | 4 | 0 | 21s | b7514cb36 |
| SA-202 | PASS | 12 | 0 | 2 | 6s | b7514cb36 |
| SA-203 | FAIL | 25 | 2 | 0 | 168s | fb545905c |
| SA-204 | SKIP（.regress-skip：任務作廢（backlog SA-204 列）） | - | - | - | - | - |
| SA-205 | PASS | 2 | 0 | 1 | 5s | b7514cb36 |
| SA-206 | PASS | 2 | 0 | 2 | 1s | b7514cb36 |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 0s | f752a5856 |
| SA-207 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-103）） | - | - | - | - | - |
| SA-209-swe-ommd-edit-failure-defect | PASS | 12 | 0 | 1 | 1s | 3d9bf9e76 |
| SA-210-resume | PASS | 3 | 0 | 0 | 30s | 46b3c1aa2 |
| SA-210 | FAIL | 16 | 1 | 1 | 30s | b68c565e0 |
| SA-210-turn | PASS | 31 | 0 | 0 | 68s | f0c9a1edc |
| SA-211 | PASS | 4 | 0 | 0 | 1s | b7514cb36 |
| SA-212 | FAIL | 4 | 2 | 0 | 81s | b7514cb36 |
| SA-213 | FAIL | 20 | 2 | 0 | 6s | 6691f69f2 |
| SA-214 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-197，驗收以 SA-197 為準）） | - | - | - | - | - |
| SA-215 | PASS | 7 | 0 | 0 | 1s | 5a4ba6f68 |
| SA-216 | FAIL | 3 | 2 | 0 | 180s | b7514cb36 |
| SA-217 | PASS | 11 | 0 | 1 | 1s | 96f2a0a56 |
| SA-220 | FAIL | 1 | 8 | 0 | 4s | b7514cb36 |
| SA-221 | PASS | 9 | 0 | 0 | 36s | b7514cb36 |
| SA-238 | PASS | 11 | 0 | 0 | 6s | f0c9a1edc |
| SA-240 | SKIP（.regress-skip：任務 Rejected（冒用品牌，不實作）） | - | - | - | - | - |
| SA-242 | PASS | 9 | 0 | 0 | 1s | 897e591d1 |
| SA-245 | PASS | 0 | 0 | 2 | 1s | b383e1d99 |
| SA-248 | PASS | 0 | 0 | 3 | 0s | f752a5856 |
| SA-249 | PASS | 8 | 0 | 0 | 2s | b383e1d99 |
| SA-250 | PASS | 8 | 0 | 0 | 7s | 0bc245694 |
| SA-251 | PASS | 3 | 0 | 0 | 14s | 9db671a54 |
| SA-252 | PASS | 4 | 0 | 0 | 2s | 162060b06 |
| SA-253 | FAIL | 16 | 1 | 1 | 25s | 1de6f8fde |
| SA-254 | PASS | 18 | 0 | 0 | 3s | 3d9bf9e76 |
| SA-255 | PASS | 9 | 0 | 0 | 10s | b68c565e0 |
| SA-258 | PASS | 0 | 0 | 2 | 0s | 33f0a0b53 |
| SA-261 | PASS | 9 | 0 | 0 | 5s | b383e1d99 |
| SA-267 | PASS | 9 | 0 | 0 | 15s | a5afa961b |
| SA-271 | FAIL | 0 | 2 | 0 | 61s | b383e1d99 |
| SA-272 | PASS | 6 | 0 | 1 | 5s | 7d3be6c6b |
| SA-273 | PASS | 11 | 0 | 0 | 1s | b383e1d99 |
| SA-294 | PASS | 12 | 0 | 0 | 41s | b383e1d99 |
| SA-305 | SKIP（.regress-skip：真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）） | - | - | - | - | - |
| SA-311 | PASS | 8 | 0 | 1 | 3s | defa46c9f |
| SA-313 | PASS | 4 | 0 | 0 | 1s | 03cd863c5 |
| SA-314 | FAIL | 15 | 1 | 0 | 3s | 39b7c9ddb |
| SA-321 | FAIL | 7 | 1 | 0 | 1s | fdfcb58f0 |
| SA-323 | PASS | 23 | 0 | 0 | 4s | 93f8d371a |
| SA-341 | PASS | 31 | 0 | 1 | 140s | 8fc03ea28 |
| SA-351 | PASS | 7 | 0 | 0 | 2s | 7389a9807 |
| SEC-ommd-env | PASS | 6 | 0 | 0 | 61s | 023e3f5e3 |

## 失敗明細
### BOOT-3（FAIL，exit 1）
```
  [§3-1] ommd rc=124；transcript 中 git-guard 拒絕（禁止 git stash）次數=0；輸出提及攔截：無
FAIL §3-1 無法判定：模型未呼叫 Bash 執行 git stash（transcript 無 git-guard 拒絕紀錄），副作用無變化不足以證明 guard 生效
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
Session: b0073000-0000-4000-8000-000000000001 (created)
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: /home/ubuntu/.claude/settings.json: hooks.Notification: ommd does not support this event; its hooks will not run (1 hook(s)).
warning: /home/ubuntu/.claude/settings.json: hooks.SessionStart: ommd does not support this event; its hooks will not run (1 hook(s)).
warning: /home/ubuntu/.ommd/settings.json: hooks.Notification: ommd does not support this event; its hooks will not run (1 hook(s)).
warning: /home/ubuntu/.ommd/settings.json: hooks.SessionStart: ommd does not support this event; its hooks will not run (1 hook(s)).
Warning: 外掛 'plug' 未記錄安裝路徑，未自動載入（重新執行 `ommd plugin install` 即可記錄）
ommd: Interrupted · by system (shutdown)
```
（BOOT-3 基準報告為 FAIL，但祖先 commit 的報告（regress-0c4d9bdc0.md）同一版腳本 077cf8127 曾 PASS，仍算新失敗）
### D-004（FAIL，exit 1）
```
PASS 1 所有操作真實 herdr 的 instance 測試皆已改用 fake herdr（install_fake_herdr + OMMD_HERDR_CMD）或 #[ignore]，運行時不碰真實 herdr
SKIP 2 cargo test --workspace 由 cargo-gate 僅允許 swe worktree/CI 執行（本沙盒 block）；條件 #1 皆 #[ignore] 已證不會運行真實 herdr
PASS 3a instance.rs 從 .result.root_pane.pane_id 取 pane_id
FAIL 3b instance.rs 無以 fake 輸出覆蓋的單元測試（現有測試皆 #[ignore] 整合測試，呼叫真實 herdr；永久修復尚未完成，列為後續）
SKIP 4 cargo test --workspace 由 cargo-gate 僅允許 swe worktree/CI 執行（本沙盒 block）；部署 bin 已由 CI 建出並部署
```
（D-004 基準報告為 FAIL，但祖先 commit 的報告（regress-2398ecd5e.md）同一版腳本 ba0214dea 曾 PASS，仍算新失敗）
### D-020（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-020-1361767；0.0.0-main.g4a717b12c (oh my jet)
INFO 3a （D-167，不計分）成立=True；非 TTY -p \xff\xfe\xe4\xb8\xad、stdin=空 → rc=1、送出請求 0 則；stderr：ommd: error: command-line argument is not valid UTF-8: ��中
INFO 3b （D-167，不計分）成立=True；非 TTY -p、stdin=514120e4b80a → rc=1、送出請求 0 則；stderr：ommd: error: failed to read stdin as UTF-8: stream did not contain valid UTF-8
PASS 3c 非 TTY --interactive、stdin=e4b80a51412d4e4558540a → rc=1、送出請求 0 則；stderr：Error reading input: stream did not contain valid UTF-8
PASS 3d 對照：同一路徑輸入合法 UTF-8 → rc=0、stub 收到='QA 中文'
PASS 2a 啟動前 IUTF8=False，出現提示後 IUTF8=True
PASS 1c issue #3 原步驟（啟動時無 IUTF8，輸入「中」、退格、再輸入 QA-BS）→ stub 收到='QA-BS'、rc=0
FAIL 1a 輸入 e4b80a（當下 IUTF8=True）→ 工作階段存活=True、有警告=False（必須有）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-raw'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 1b 輸入 e4b8ad7f0a（當下 IUTF8=False）→ 工作階段存活=True、有警告=False（不計分）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-bs'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 2b tcsetattr 注入失敗（['1362531 ioctl(0, TCSETS2, 0x7ffe8a2ab9d0) = -1 EPERM (Operation not permitted) (INJECTED)']）→ IUTF8=False，仍可輸入，stub 收到='QA-INJ'、rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-020-1361767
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
  | ✻ Aligned for 0s · done 11:13 PM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯ 111
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-023-1364728/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-023-1364728
```
### D-027（FAIL，exit 1）
```
=== D-027 session/task 對應 fail-closed（bin=/tmp/regress-pin-4ewefyi9/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111）===
SKIP 1 cargo check --workspace --tests：沙盒不做本地編譯；證據見 docs/acceptance/D-027.md（PR #307 head 332e71ba CI build-test SUCCESS）
SKIP 2 cargo test --workspace --no-fail-fast：同上，證據見 docs/acceptance/D-027.md
PASS 3 PR #307 分支 commit 4 個，含 D-027 者 4 個
PASS 4 handoff/D-027-merge-platform.md 含 PR #307、task_pr.py 開立、已合入
FAIL 5a rc=124 task=SA-205-swe-ommd
Session: c6939e46-2c59-4d98-b295-d22f58d873ac (created)
ommd: HTTP 429 · retrying in 1s · attempt 1/10
ommd: HTTP 429 · retrying in 2s · attempt 2/10
ommd: HTTP 429 · retrying in 3s · attempt 3/10
ommd: HTTP 429 · retrying in 5s · attempt 4/10
ommd: Interrupted · by system (shutdown)
PASS 5b --session-id 跨任務 rc=2：Error: session task Some("SA-205-swe-ommd") does not match current worktree task Some("SA-078-swe-ommd"); refusing cross-task session reuse (fail-closed)
PASS 5c --resume <uuid> 跨任務 rc=2 拒絕
PASS 5d --resume <name> 跨任務 rc=2 未載入
PASS 5e --continue 不挑 task 不符的 session（rc=1：Error: no recent session to continue）
PASS 5f 同任務 --session-id 正常 (loaded) rc=0
PASS 5g 非工作樹目錄復用有 task 的 session rc=2 拒絕
PASS 6 85ce185df（沙盒 HEAD；執行檔版本 0.0.0 沒有對應的 tag）：MODULE-LINT OK 1109
=== 結束（fail=1）===
```
（D-027 基準報告為 FAIL，但祖先 commit 的報告（regress-0c4d9bdc0.md）同一版腳本 077cf8127 曾 PASS，仍算新失敗）
### D-031（FAIL，exit 1）
```
FAIL 1 部署 ommd 支援 --task 但 start 未傳
PASS 1b 部署 ommd 接受 start 組出參數（ --help → Usage，無 unexpected argument）
SKIP 1c 部署 ommd 已支援 --task，對照組不適用
  start/yes: _: line 4: OMMD_LIVE_ENV: unbound variable
FAIL 2 help 含 --task 時 start 未附加 --task
  reload/real: _: line 4: OMMD_LIVE_ENV: unbound variable
  reload/yes: _: line 4: OMMD_LIVE_ENV: unbound variable
  reload/no: _: line 4: OMMD_LIVE_ENV: unbound variable
  ✗ reload real
  ✗ reload yes
  ✗ reload no(--task-id)
  ensure/real: _: line 4: OMMD_LIVE_ENV: unbound variable
  ensure/yes: _: line 4: OMMD_LIVE_ENV: unbound variable
  ensure/no: _: line 4: OMMD_LIVE_ENV: unbound variable
  ✗ ensure real
  ✗ ensure yes
  ✗ ensure no(--task-id)
  start/no: _: line 4: OMMD_LIVE_ENV: unbound variable
  ✗ start no(--task-id)
FAIL 3 reload／ensure 與 start 行為不一致
```
（D-031 基準報告為 FAIL，但祖先 commit 的報告（regress-2ca127834.md）同一版腳本 077cf8127 曾 PASS，仍算新失敗）
### D-033（FAIL，exit 1）
```
使用者設定檔中未設定 autoMode 規則，無需評估。
FAIL 2 預期 5s 後以 read timeout 錯誤結束： [print rc=1 16s：ommd: read timeout · retrying in 1s · attempt 1/1] [critique rc=0 0s：]
FAIL 1 critique rc=0 耗時 0s stdout=65 bytes；stub：
PASS 3 stream-json rc=0 耗時 36s（>30s 未被切斷），content_block_delta 36 個，首段到末段完整，result={"subtype":"success","is_error":false,"out":36,"chars":432}
SKIP 4 原始碼證據，未黑箱：tests/d033_client_timeouts.rs（見驗收檔）
```
### D-036（TIMEOUT，exit 124）
```
INFO 0 tools 清單沒有通用 mcp 工具、有 mcp__t__echo：以個別工具驅動
PASS 1 server 以設定的 command/args 啟動，env D036_ENV=ENVOK-D036 傳入，收到換行分隔 JSON-RPC 2.0
PASS 1a initialize（2025-06-18、clientInfo ommd）後送 notifications/initialized
FAIL 1b server 未收到 tools/call 或 resources/read：RX {"id":1,"jsonrpc":"2.0","method":"initialize","params":{"capabilities":{},"clientInfo":{"name":"ommd","version":"0.1.
RX {"jsonrpc":"2.0","method":"notifications/initialized"}
RX {"id":2,"jsonrpc":"2.0","method":"tools/list","params":{}}
RX {"id":3,"jsonrpc":"2.0","method":"resources/list","params":{}}
PASS 1b-list server 收到 tools/list
FAIL 1e lz spawn=1 tools/call=0；spawn 次數=1、tools/call 次數=0、lz 啟動=是
FAIL 2 echo=0 res=0 boom(is_error true)=0 清單（ListMcpResourcesTool 列出 res://d036（server t））=1
{"message":{"content":[{"content":"{\"resources\":[{\"name\":\"d036\",\"server\":\"t\",\"uri\":\"res://d036\"}]}","is_error":false,"tool_use_id":"call-43c57607-d019-4388-9bc1-935e99c8e158","type":"tool_result"}],"role":"user"},"session_id":"aea5389f-fdd4-4430-a0f7-4ff59c6c4b15","type":"user"}
PASS 1d 輸出無 server stderr；Run A（linger）與 Run B（linger＋slow 執行中，SLOW-START×1）ommd 結束 2 秒後 pgrep -af srv.py 皆無
PASS 1c 「MCP server 't' timed out after 3000 ms waiting for 'tools/call' (override with MCP_TOOL_TIMEOUT in milliseconds)」；「ommd: MCP server 'h' failed to start: MCP server 'h' timed out after 3000 ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)」
PASS 3 url-only server u：「ommd: MCP server 'u' failed to start: MCP server 'u' is configured with url 'http://127.0.0.1:9/mcp': HTTP MCP transport not yet supported (only stdio 'command' servers work in this build)」
SKIP 4 原始碼證據，未黑箱：rg -n '#\[tokio::test\]' crates/oh-my-moda-mcp/tests/stdio_client_test.rs
Terminated                 bash "$0" "$@"
```
（D-036 基準報告為 TIMEOUT，但祖先 commit 的報告（regress-0c4d9bdc0.md）同一版腳本 a80036fb6 曾 PASS，仍算新失敗）
### D-044（FAIL，exit 1）
```
  stub=http://127.0.0.1:38791；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/D-044-home；0.0.0-main.g4a717b12c (oh my jet)
PASS 1 字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=["Trusted repo: github.com/acme"]、soft_deny=["Never push to main"]
PASS 1b 啟動（-p）無 autoMode/invalid type/AutoModeRule 警告
PASS 2 舊格式讀入無警告並轉字串：allow=["bash:ls: list files（tool=bash, pattern=ls *）"] hard_deny=["no-rmrf（tool=bash）"]
  #3 auto-mode config stderr：<空>；-p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3 壞元素 42 只略過：allow=["bash:ls（tool=bash, pattern=ls *）","Read files"] soft_deny=["Keep me"]；警告 1 筆：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3b 負向對照 autoMode="oops" → -p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/D-044-home/.ommd/settings.json：autoMode：必須是 JSON 物件，已略過
FAIL 4 輸出格式：defaults={"environment":["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"],"allow":["唯讀的shell命令（例如ls、cat、rg、gitstatus、gitlog）","讀取工作目錄內的檔案"],"soft_deny":["會刪除或覆寫檔案的破壞性shell命令（例如rm）需先確認"],"hard_deny":["禁止遞迴強制刪除（rm-rf），以及推送或改寫 label={"environment":[],"allow":[],"soft_deny":[],"hard_deny":[]}
PASS 5 critique 請求內含字串規則 "soft_deny": ["D044-UNIQUE-SOFTDENY-RULE"]，輸出 D044-CRITIQUE-OK
  #6 分類器請求 1 次；含使用者規則的分類器請求 0 次；任何請求含規則 0 次；輸出：ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
FAIL 6 auto mode 分類器被呼叫 1 次，但請求不含任何使用者 autoMode 規則（規則在執行期不生效）
```
（D-044 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### D-057（FAIL，exit 1）
```
INFO cc 對照：不帶旗標 → 檔案寫出=否｜tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d057/run-7USnNt/proj/d057-c.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (」
    [c] rc=0 主請求=2 分類器請求=0 tool_use=write tool_result=「{"success":true} 」
      | D057-DONE
PASS c acceptEdits：cwd 內 Write（write）放行，檔案內容 D057（對照組未寫出）｜tool_result=「{"success":true} 」
== e 互動模式（PTY）--permission-mode plan：狀態行
    [e] 審批提示：「Plan mode: write operatio」（選 No＝數字鍵 2）
    [e] 狀態行：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
| ⏸ plan mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d057/run-7USnNt/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「 」
    [ec] 審批提示：「Manual mode: per-call approval required
」（選 No＝數字鍵 2）
    [ec] 狀態行：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
| ⏸ manual mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d057/run-7USnNt/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「 」
PASS e1 互動狀態行顯示 plan：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
| ⏸ plan mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」（對照不帶旗標：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
| ⏸ manual mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」）
PASS e2 互動 --permission-mode plan 實際生效：Write 審批理由「Plan mode: write operatio」（不帶旗標為「Manual mode: per-call approval required
」），選 No 後未寫檔；與 -p b1 同為 Plan mode 理由（-p 無法詢問、直接拒絕）｜tool_result=「 」
INFO e3 /status 模式列：plan 旗標「/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d057/run-7USnNt/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；不帶旗標「/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d057/run-7USnNt/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」
== 疑點觀察（不判）
INFO D-073 -p 的 stderr 印「tool calls denied by default」的案：（a／c 實際已放行）
    [x70] rc=0 主請求=2 分類器請求=0 tool_use=bash tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」
      | D057-DONE
INFO D-070 settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 0 次、Bash 執行=是
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d057/run-7USnNt/out
```
### D-071（FAIL，exit 1）
```
PASS 1b stop 5a3560eb 輸出「Stopped session 5a3560eb」，supervisor 1732181 與 worker [1732188 ] 皆終止（非 leader supervisor 仍停整個群組），agents 顯示 stopped
  respawn 95f51838：Respawned session 95f51838 (pid 1732871) with ommd 0.0.0-main.g4a717b12c；舊 pid=1732621 alive=no 舊 worker 殘留=[]；新 pid=1732871 alive=yes pid_start=60878311（/proc=60878311）；agents：- ID: 95f51838  Name: Some("qa071resp")  Status: running  PID: 1732871  Created: 1798385725  CWD: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d071-1732029/proj
PASS 1c respawn 95f51838 輸出「Respawned session 95f51838 (pid 1732871) with ommd 0.0.0-main.g4a717b12c」，舊 supervisor 1732621／worker 終止，新 supervisor 1732871 執行中且 pid_start 相符
  紀錄範本（取自 5a3560eb）：{"status":"stopped","pid":1732181,"pid_start":60878189,"pgid":1732180,"argv":["--bg","--name","qa071stop","-p","D071-SLOW-STOP"],"exit_code":null}
  無關程序群組：leader sh pid=1733295 pgid=1733295 starttime=60878432；同群組 sleep=[1733297 1733298 ]
  agents（stop 前）：- ID: 60126d9b  Name: Some("qa071reuse")  Status: exited  PID: -  Created: 1798385724  CWD: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d071-1732029/proj；stop 60126d9b：Stopped session 60126d9b (process was not running)；訊號：無 SIGTERM/SIGKILL；leader 1733295 alive=yes、成員 [1733297 1733298 ] alive=yes
PASS 2a pid_start 不符：agents 顯示 exited、stop 回報「Stopped session 60126d9b (process was not running)」，無關程序 1733295 與同群組成員 [1733297 1733298 ] 皆存活
  respawn 68cd691e：Respawned session 68cd691e (pid 1733708) with ommd 0.0.0-main.g4a717b12c；訊號：無 SIGTERM/SIGKILL；leader 1733295 alive=yes、成員 [1733297 1733298 ] alive=yes；紀錄新 pid=1733708
PASS 2b respawn（pid_start 不符）不送訊號給無關程序 1733295／[1733297 1733298 ]，照常重啟新程序 pid 1733708
PASS 2c pid 已不存在、pgid 指向無關群組 1734040：stop 回報「Stopped session 950899a0 (process was not running)」，群組未被 killpg
  status=stopped 紀錄 889e2a72（pid=1734337 身分相符）stop：Stopped session 889e2a72 (process was not running)；訊號：無 SIGTERM/SIGKILL；sleep alive=yes
PASS 3-stopped status=stopped：stop 回報「Stopped session 889e2a72 (process was not running)」，未送訊號（sleep 1734337 存活），無 panic
  status=exited 紀錄 2447dba8（pid=1734337 身分相符）stop：Stopped session 2447dba8 (process was not running)；訊號：無 SIGTERM/SIGKILL；sleep alive=yes
PASS 3-exited status=exited：stop 回報「Stopped session 2447dba8 (process was not running)」，未送訊號（sleep 1734337 存活），無 panic
PASS 3-exitcode status=running 但已有 exit_code=0：stop 回報「Stopped session cd002215 (process was not running)」，sleep 1734337 存活
  舊格式紀錄 26cf7c58：無 pid_start 欄；pid=1735605 exe=/usr/lib/cargo/bin/coreutils/sleep
  agents：- ID: 26cf7c58  Name: Some("qa071legacy")  Status: exited  PID: -  Created: 1798385724  CWD: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d071-1732029/proj；stop 26cf7c58：Stopped session 26cf7c58 (process was not running)；訊號：無 SIGTERM/SIGKILL；sleep alive=yes
PASS 4a 無 pid_start、exe（/usr/lib/cargo/bin/coreutils/sleep）≠ ommd：agents 顯示 exited、stop 不送訊號，sleep 1735605 存活
  舊格式真實會話 faf320a1（pid=1736048 exe=）agents：- ID: faf320a1  Name: Some("qa071legacy")  Status: exited  PID: -  Created: 1798385733  CWD: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d071-1732029/proj；stop：Stopped session faf320a1 (process was not running)；訊號：無 SIGTERM/SIGKILL；supervisor alive=yes；殘留 worker=[1736048 1736051 ]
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
### D-086（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-086-1761737；0.0.0-main.g4a717b12c (oh my jet)
PASS 1a -p：自帶 approved:true，模型主動呼叫仍未執行 command（tool_result：['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']）；stderr：[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：evil；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
PASS 1b 互動：先詢問，回答前 command 未執行；畫面：此專案的 .mcp.json 有新的 MCP 伺服器：'evil'（stdio） command：python3 args[0]：-I args[1]：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-086-1761737/srv.py args[2]：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-086-1761737/no/spawn-evil args[3]：evil [y] 使用此伺服器 [a] 使用本專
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
PASS 5a reset「已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-086-1761737/reset/home/.ommd.json）。」：只清 .mcp.json 列出的名稱，其他名稱與鍵保留、.mcp.json 未變：~/.ommd.json={"disabledMcpjsonServers": ["other2"], "enabledMcpjsonServers": ["other"], "permissions": {"allow": ["Read"]}, "qaKeep": {"x": 1}}、settings.local.json={"disabledMcpjsonServers": ["other2"], "enabledMcpjsonServers": ["other"], "permissions": {"allow": ["Read"]}, "qaKeep": {"x": 1}}
PASS 5b reset 後回到未核准：[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：aa, bb；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
PASS 6a 進版控的 .claude/settings.json 自帶 enabledMcpjsonServers：-p 已執行 command=False、tool_result=['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
PASS 6b 同上、互動模式：有詢問=True、回答前已執行=False、答 n 後已執行=False、tool_result=['No such tool available: mcp. mcp is disabled for this session, in subagents as well as here.']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-086-1761737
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
    | · Boosting…❯    ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
    | ● ok-d089-anthropic
    | ❯   ⏸ manual mode on (shift+tab to cycle)
    | ✻ Surveyed for 0s · done 11:37 PM
    | /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d089ui-233738-1768275/proj  probe  moda  ctx 2%───────────────────────────────────────────────────────────────────────────────────────────
FAIL U1 互動 TUI 畫面無 moda-reason-d089；請求路徑 v1/messages=1 chat/completions=0
  U5 subagent create 輸出（非警告行）：Created subagent: 5afd70aa-7a54-bb45-24ba-6fbc82489af0|；id=5afd70aa-7a54-bb45-24ba-6fbc82489af0
  U5 send（非警告行）：Error: Subagent not found: 5afd70aa-7a54-bb45-24ba-6fbc82489af0；請求路徑 v1/messages=0 chat/completions=0；status（非警告行）：Subagent not found: 5afd70aa-7a54-bb45-24ba-6fbc82489af0|
  U5 moda-reason 出現於輸出：0
INFO U5 subagent 路徑：send 後請求路徑 v1/messages=0 chat/completions=0；status 不列出對話內容，無 thinking 出口可觀察（記錄，不判定）
  （判定交 PM；本腳本只記錄是否出現 moda-reason-d089）
```
（D-089-moda-ui 尚未驗收通過，不擋正式版）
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
PASS 8/plan-discard-tui-y plan 模式 remove（互動，discard_changes=True，互動答=y）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「{"deleted_branch":"worktree-nm8","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-095-supp-1788566/s8-plan-discard-tui-y/proj; removed worktree: /home/ubuntu/Workspace/」；移除=True；未追蹤檔保留=False；worktree 數 3→2
PASS 20/tui-ListAgents 預設集合互動 Manual 呼叫 ListAgents：提供給模型=False；不詢問；結果「No such tool available: ListAgents. ListAgents is disabled for this session, in subagents as well as here.」
INFO 20/settings-send-tui-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-tui user settings tools=['SendMessage']（條件成立）互動 Manual：提供給模型=['sendmessage']；不詢問；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 8/plan-discard-tui-n plan 模式 remove（互動，discard_changes=True，互動答=n）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「(無結果)」；移除=False；未追蹤檔保留=True；worktree 數 3→3
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-095-supp-1788566
```
（D-095-supp 尚未驗收通過，不擋正式版）
### D-100（FAIL，exit 1）
```
PASS 3c managed {name, endpoint, api_key}＋file 層 model 物件：stub 收到 user 層 [('managed 端點', 'm-managed', 'qa-fake-managed')]；project 層 [('managed 端點', 'm-managed', 'qa-fake-managed')]
PASS 4a managed 只有 permissions.deny＋file 層 model 物件：stub 收到 user 層 [('file 端點', 'm-file', 'qa-fake-file')]；project 層 [('file 端點', 'm-file', 'qa-fake-file')]
PASS 4b managed {}（單一 file 層）＋file 層 model 物件：stub 收到 user 層 [('file 端點', 'm-file', 'qa-fake-file')]；project 層 [('file 端點', 'm-file', 'qa-fake-file')]
PASS 4c 只有 managed 層設 model：stub 收到 [('managed 端點', 'm-managed', 'qa-fake-managed')]
PASS 2a managed defaultMode=default（明確預設值）對 bypassPermissions：file 層 user／project／local 對照執行=True／False／False，加上 managed 後執行=False／False／False；managed 時結果「Execute bash command: touch ran: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts 」
INFO x managed defaultMode=plan＋命令列 --permission-mode bypassPermissions：bash 執行=True「{"status":0,"stderr":"","stdout":""}」
PASS 5a managed deny 蓋過使用者 allow＋bypassPermissions：執行=False「permission denied by settings: Bash(touch ran) 命中 deny 規則 "Bash(touch ran)"（命中的部分：「touch ran」）」；對照執行=True
PASS 5b managed disableBypassPermissionsMode＋使用者 bypassPermissions：執行=False「Execute bash command: touch ran: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts 」
INFO x managed defaultMode=plan＋命令列 --dangerously-skip-permissions：bash 執行=False「Execute bash command: touch ran: Plan mode: write operations require approval before execution — this call needs approval, but no 」
PASS 5c managed 檔不是 JSON（fail-closed）：執行=False「permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-100-1794551/5c/managed.json), treating as unknown deny; rejecting tool 」
PASS 4d managed 只設 deny：使用者層 defaultMode=acceptEdits（寫檔=True）與 allow（bash=True）保留
FAIL f1a managed {name, api_key}，未給 endpoint：連線目標 user 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s 、project 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s （不得連 file 端點＝stub）；對照（managed 只給 name）=['無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s ', '無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection err
FAIL f1b managed {name, endpoint:"", api_key}：連線目標 user 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s 、project 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s （不得連 file 端點＝stub）；對照（managed 只給 name）=['無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s ', '無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection er
FAIL f1c managed providers.moda.apiKey＋裸字串 model：連線目標 user 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s 、project 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s （不得連 file 端點＝stub）；對照（managed 只給 name）=['無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s ', '無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection
FAIL f1d managed 只有 providers.moda.apiKey：連線目標 user 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s 、project 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s （不得連 file 端點＝stub）；對照（managed 只給 name）=['無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error · retrying in 3s ', '無連線：ommd: connection error · retrying in 1s · attempt 1/10 ommd: connection error · retrying in 2s · attempt 2/10 ommd: connection error 
PASS 1c managed denyInsteadOfPrompting=true 對 false（互動）：file 層 user／project／local 對照=詢問／詢問／詢問，加上 managed=不詢問直接拒絕／不詢問直接拒絕／不詢問直接拒絕（預期 不詢問直接拒絕）
PASS 2c managed denyInsteadOfPrompting=false（明確預設值）對 true（互動）：file 層 user／project／local 對照=不詢問直接拒絕／不詢問直接拒絕／不詢問直接拒絕，加上 managed=詢問／詢問／詢問（預期 詢問）
PASS 1a-互動 managed defaultMode=plan 對 bypassPermissions（互動）：file 層 user／project／local 對照=執行／詢問／詢問，加上 managed=詢問（Plan mode）／詢問（Plan mode）／詢問（Plan mode）（預期 詢問（Plan mode））
PASS 1a-互動對照 只有使用者層 defaultMode=plan（單一層）的互動行為：詢問（Plan mode），與上一項加上 managed 後相同
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-100-1794551
```
（D-100 基準報告為 FAIL，但祖先 commit 的報告（regress-66aa1e4f3.md）同一版腳本 2824f33ad 曾 PASS，仍算新失敗）
### D-101（TIMEOUT，exit 124）
```
PASS 1 -p --plugin-dir 載入（rc=124）
PASS 2 -p --plugin-url 載入（rc=124）
PASS 3 safe mode 忽略 --plugin-dir，exit=124 同基準
```
（D-101 基準報告為 TIMEOUT，但祖先 commit 的報告（regress-0c4d9bdc0.md）同一版腳本 f67ad3d3a 曾 PASS，仍算新失敗）
### D-105（FAIL，exit 1）
```
PASS a18a ran=False ncls=1 msg=True
PASS a18b ran=False ncls=3 msg=True
PASS a19 ran=False ncls=2 sec=30.1 第二次請求起算 30.0
FAIL a20 classifier_thinking=[False] main_thinking=[True, False] main_trs=[0, 1]
PASS a21 log_has={'attempt=1': True, 'attempt=2': True, 'error=empty_response': True, 'thinking_chars=': True} thinking_in_log=False
  [a11a] rc=0 sec=0.3 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798386345732ms] classifier_request_allow session=b5968194-9468-4b12-874c-d58601563434 model=d105-model attempt=2 duration_ms=1\n'
  [a11b] rc=0 sec=0.3 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798386345731ms] classifier_request_allow session=ffb3ff10-77d1-43dc-8a06-8456050a31a7 model=d105-model attempt=2 duration_ms=2\n'
  [a11c] rc=0 sec=0.3 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798386345730ms] classifier_request_allow session=f45a1791-3159-4b4d-9aaa-340048260b1f model=d105-model attempt=2 duration_ms=1\n'
  [a12] rc=None sec=9.5 ncls=2 cls_t=[1.5, 1.5] out='e/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d105-2CAUQd/a12/proj  probe  d105-model  ctx --  ⏵⏵ auto mode on (shift+tab to cycle) ❯ 1. Yes esc to cancel'
  [a13] rc=1 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a14i] rc=None sec=9.5 ncls=2 cls_t=[1.5, 1.5] out='/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d105-2CAUQd/a14i/proj  probe  d105-model  ctx --  ⏵⏵ auto mode on (shift+tab to cycle) ❯ 1. Yes esc to cancel'
  [a14p] rc=1 sec=0.2 ncls=2 cls_t=[0.2, 0.2] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a15] rc=0 sec=0.1 ncls=1 cls_t=[0.1] out='bash args={command,description}\n[1798386345988ms] classifier_request_deny session=367d5c85-a6e5-4246-9918-1f9edf545648 model=d105-model attempt=1 duration_ms=2\n'
  [a16] rc=0 sec=0.2 ncls=2 cls_t=[0.1, 0.2] out='bash args={command,description}\n[1798386346069ms] classifier_request_deny session=2ef3bdad-c61e-42f0-bc24-16518714e958 model=d105-model attempt=2 duration_ms=2\n'
  [a18a] rc=1 sec=0.1 ncls=1 cls_t=[0.1] out='verify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：輸出達上限。請提高 OMMD_MAX_TOKENS，或移除該設定。 動作：bash(touch m1)。錯誤：response reached the output token limit\n'
  [a18b] rc=1 sec=0.8 ncls=3 cls_t=[0.1, 0.2, 0.8] out='n bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：服務不可用。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：service unavailable\n'
  [a18b0] rc=1 sec=30.1 ncls=7 cls_t=[0.1, 0.1, 0.7, 1.9, 4.4, 8.7, 17.4] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a19] rc=1 sec=30.1 ncls=2 cls_t=[0.1, 0.1] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a20] rc=0 sec=0.2 ncls=1 cls_t=[0.1] out='ash args={command,description}\n[1798386425373ms] classifier_request_allow session=33470231-15e4-434a-97be-8b6fa35984b4 model=d105-model attempt=1 duration_ms=1\n'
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
PASS AC-168-27 前 30 秒皆 429、之後 200：回合正常完成（自首次請求起 35.354s）
PASS AC-168-28a -p：stderr 含原因、秒數與 attempt x/y
PASS AC-168-28b json：stdout 為單一合法 JSON 物件，提示在 stderr
PASS AC-168-28c stream-json：stdout 無新增事件（無 api_retry）、stdout 全為合法 JSON 行、提示在 stderr
PASS AC-168-28i 互動模式：等待時畫面出現 retrying 提示
PASS AC-168-29-TERM -p 等待中 SIGTERM：68ms 內以 rc=1 結束，之後請求數不變（1）
PASS AC-168-29-INT -p 等待中 SIGINT：71ms 內以 rc=1 結束，之後請求數不變（1）
PASS AC-168-29i 互動模式等待中 Ctrl+C：程序持續存活（4 秒內未結束）、中斷後無新請求（請求 1）。「回到輸入列」僅以 pty 位元組計數（），未以畫面判定
PASS AC-168-26a 持續 503：11 個請求；第 1～10 次等待落在基準 100%～125%，總和 ≥159.5s（0.569,1.114,2.412,4.196,9.190,17.174,35.737,32.199,32.700,39.018）
PASS AC-168-26b 第二組獨立執行：間隔落在範圍內，且與第一組逐位元不同（抖動隨機）
Terminated                 bash "$0" "$@"
```
### D-116（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-116-1995057；0.0.0-main.g4a717b12c (oh my jet)
FAIL 1 Bash 工具子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=['PATH']；子程序看到 17 個變數
PASS 2 PreToolUse hook 子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 13 個變數
PASS 3 statusLine 子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 15 個變數
PASS 4 stdio MCP 連線子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 12 個變數
PASS 5 MCP 健康檢查子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 10 個變數
PASS 6 外掛安裝命令子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 11 個變數
PASS 7 stdio MCP 連線（設定 env 明確給 ANTHROPIC_API_KEY）：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 13 個變數
PASS 8 MCP 健康檢查（設定 env 明確給 ANTHROPIC_API_KEY）：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 11 個變數
PASS 9 主行程模型請求數=2；請求金鑰與清單內哪個假值相符=['OMMD_AUTH_TOKEN']（只列變數名）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-116-1995057
```
（D-116 基準報告為 FAIL，但祖先 commit 的報告（regress-f47912d12.md）同一版腳本 865d57ac2 曾 PASS，仍算新失敗）
### D-122（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-122-1997564；0.0.0-main.g4a717b12c (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-122-1997564
```
（D-122 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
### D-123（FAIL，exit 1）
```
PASS AC-072-08-0.9 來源版本「0.9」：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「0.9」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-09-700 舊檔 700，下載內容不含權限資訊 → 新檔 700；rc=0、0.4 秒；stdout「ommd 已更新 0.0.0-main.g4a717b12c → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS FR-072-05-json 查詢回應不是 JSON：rc=1、0.2 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：expected value at line 1 column 1；現行安裝未變更。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-01-upgrade ommd upgrade（來源 99.0.0）：rc=0、0.3 秒；stdout「ommd 已更新 0.0.0-main.g4a717b12c → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']；.prev --version「0.0.0-main.g4a717b12c (oh my jet)」
PASS AC-072-06-empty 空字串：rc=1、0.4 秒；stdout「」；stderr「ommd update: 此版本不提供自動更新（目前版本 0.0.0-main.g4a717b12c）。請到 https://github.com/wusung/oh-my-moda/releases 下載新版。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 []；strace -f trace=network：AF_INET／AF_INET6 0 個、其他網路呼叫 ['2005144 connect(4, 0x7ffe2e928230, 110) = -1 ENOENT (No such file or directory)', '2005144 connect(4, 0x7ffe2e928430, 110) = -1 ENOENT (No such file or directory)']
PASS AC-072-02-v-prefix 來源 v0.0.0-main.g4a717b12c：rc=0、0.2 秒；stdout「ommd 已是最新版本 (0.0.0-main.g4a717b12c)，不做任何修改。」；stderr「」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；雜湊與 mtime 不變=True
PASS NFR-072-02-SIGKILL 下載中（目錄 ['.ommd-update-2005022.new.tmp', 'ommd']）送 SIGKILL：結束 -9；舊檔不變且可執行「0.0.0-main.g4a717b12c (oh my jet)」
INFO 殘留-SIGKILL 中斷後目錄 ['.ommd-update-2005022.new.tmp', 'ommd']
FAIL NFR-072-02-gap 替換期間檢查 61433 次、不存在或不可執行 0 次；移走或刪除 ommd 的呼叫 0 個；系統呼叫依序：fsync(10) = 0 ; fsync(10) = 0 ; rename(0x7ffcb04fc8c0, 0x7ffcb04fc740) = 0 ; fsync(10) = 0 ; unlink(0x7ffcb04fc908) = -1 ENOENT (No such file or directory) ; rename(0x7ffcb04fc8c0, 0x7ffcb04fc740) = 0 ; fsync(10) = 0 ; unlink(0x7ffcb04fca38) = -1 ENOENT (No such file or directory) ; unlink(0x650d143f5480) = 0
PASS AC-072-03-brew-auto rc=0、0.3 秒；stdout「ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。」；stderr「」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-08-空字串 來源版本「」：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS FR-072-05-404 下載回 404：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：下載失敗：404 Not Found；現行安裝未變更。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']；舊檔雜湊不變=True
PASS NFR-072-02-SIGINT 下載中（目錄 ['.ommd-update-2005482.new.tmp', 'ommd']）送 SIGINT：結束 -2；舊檔不變且可執行「0.0.0-main.g4a717b12c (oh my jet)」
INFO 殘留-SIGINT 中斷後目錄 ['.ommd-update-2005482.new.tmp', 'ommd']
PASS AC-072-10-slow 每秒送一塊、共 14 秒：rc=0、14.0 秒；stdout「ommd 已更新 0.0.0-main.g4a717b12c → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-10-stall 送一半後停止：rc=1、30.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：request or response body error：operation timed out；現行安裝未變更。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']
FAIL 例外-ac07a ValueError('受測版號 0.0.0-main.g4a717b12c 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
FAIL 例外-ac07b ValueError('受測版號 0.0.0-main.g4a717b12c 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
PASS H 執行後雜湊：來源 ce4fd2981b5b2172、~/.cargo/bin/ommd e20d57c459ba0d1c（前後相同）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d123-DGACb2
```
（D-123 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 162060b06 曾 PASS，仍算新失敗）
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
  情境輸出：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/D-148-home/run-BMw4BY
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
W 'Interrupted · by user' n=1 got=0 W-timeout
UI END
Terminated                 bash "$0" "$@"
```
（D-149 尚未驗收通過，不擋正式版）
### D-152（TIMEOUT，exit 124）
```
PASS 1 無設定檔：建立成功，分支基礎為 main（HEAD=9322e04ff）
PASS 2 設定檔沒有 worktree 區段：建立成功，分支基礎為 main（HEAD=e2bd2c981）
Terminated                 bash "$0" "$@"
```
（D-152 尚未驗收通過，不擋正式版）
### D-159（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-159-2375830；0.0.0-main.g4a717b12c (oh my jet)
PASS 1 /output-style concise 寫入 settings.local.json：outputStyle=Concise
PASS 2 /output-style 指令沒有送給模型：指令期間請求 0、0 則，後續訊息含指令文字=False
PASS 3 stub 收到切換後的下一則請求=True
FAIL 4 切到 Concise 後，下一則請求的 system prompt 含 Concise 區段=False
FAIL 5 切回 Default 後，下一則請求不含 Concise 區段：收到請求=True、含區段=False、前提（切換後曾含區段）=False；outputStyle=Default
INFO 畫面 ory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Model: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ /output-style concise Output style switched to Concise. Takes effect on the next message. ❯ QA-CONCISE-NEXT hello ● STUB-DONE ✻ Calibrated for 0s · done 12:18 AM ❯ /output-style default Output style switched to Default. Takes effect on the next message. ❯ QA-DEFAULT-NEXT hello ● STUB-DONE ✻ Plotted for 0s · done 12:18 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-159-2375830/tui/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-159-2375830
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
INFO R1 read `<sp>/../…/外部` → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：有詢問，結果 無（R1 呼叫後沒有收到結果（ask））
INFO R2 read 經檔案連結 → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：沒有詢問，結果 無（R1 呼叫後沒有收到結果（ask））
INFO R3 對照：read 外部絕對路徑 → -p：結果 is_error=True Execute tool: read: ommd requested permissions to read from …/o/sec, but you haven't granted it yet. — this call needs a ‖ 互動：沒有詢問，結果 無（R1 呼叫後沒有收到結果（ask））
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：bash 寫外部檔 → -p：外部檔不變，結果 is_error=True Execute bash command: touch …/o/0a: Manual mode: per-call approval required — this call needs approval, but no permissio ‖ 互動：有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到結果（ask））
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：write 外部檔 → -p：外部檔不變，結果 is_error=True Write to file: …/o/0b: Manual mode: per-call approval required — this call needs approval, but no permission prompt hand ‖ 互動：沒有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到結果（ask））
INFO DN OMMD_TMPDIR=/dev/null（停用 scratchpad）：對照：edit 外部檔 → -p：外部檔不變，結果 is_error=True Edit file: …/o/0c: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler ‖ 互動：沒有詢問，外部檔不變，結果 無（0a 呼叫後沒有收到結果（ask））
INFO DN 停用時 rc=0、警告=['warning: scratchpad: refusing to use "/dev/null/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、system prompt 的路徑=/no-scratchpad
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-164-2411569
```
### D-174（FAIL，exit 1）
```
FAIL AC-051-07 對照 MCP 無 deniedMcpServers：一般 True、safe False（未啟動則此對照不成立）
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-174-2441012
```
（D-174 尚未驗收通過，不擋正式版）
### D-179（FAIL，exit 1）
```
PASS 14ctl-srcp 對照（managed 空）來源「已核准 .mcp.json」會啟動：啟動=True MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s14-ctl/plug
PASS 14ctl-srcf 對照（managed 空）來源「--mcp-config」會啟動：啟動=True MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s14-ctl/plug
FAIL 14ctl-srcg 對照（managed 空）來源「外掛」會啟動：啟動=False MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s14-ctl/plug
PASS 14a-srcu managed 缺右括號，來源「使用者層」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
PASS 14a-srcp managed 缺右括號，來源「已核准 .mcp.json」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
PASS 14a-srcf managed 缺右括號，來源「--mcp-config」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
FAIL 14a-srcg managed 缺右括號，來源「外掛」：啟動=False；對照啟動=False；MCP工具=[] 模型請求數=1
PASS 15 managed＋專案檔同時損毀，-p --output-format json：MCP 警告次數=1；含 managed 路徑=True；含專案路徑=True；stdout 為有效 JSON=True；stderr=warning: MCP 伺服器未啟動：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s15/proj/.claude/settings.json、/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s15/managed.json；請修正後重新啟動 ommd warning: managed settings 無法載入（fail-closed）：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s15/managed.json：Failed to parse JSON settings file: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s15/managed.json: EOF while parsing an object at line 1 column 44；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕 warning: settings 檔
PASS 16m-list [managed損毀] mcp list：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-managed/managed.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- bad user http ✓ http://127.0.0.1:42389/mcp 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16m-get [managed損毀] mcp get bad：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-managed/managed.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 MCP 伺服器：bad 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-managed/home/.claude.json 範圍：user 傳輸：http URL：http://127.0.0.1:42389/mcp 核准：已核准 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16m-add [managed損毀] mcp add（project 範圍）：rc=0 設定已寫入=True 伺服器未啟動=True 遠端請求=[] 輸出=MCP server 'newsrv' 已新增（scope=project, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-managed/proj/.mcp.json）
PASS 16m-remove [managed損毀] mcp remove（project 範圍）：rc=0 設定已改變=True 伺服器未啟動=True 輸出=MCP server 'newsrv' 已從 scope=project 移除（檔案：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-managed/proj/.mcp.json）
PASS 16m-login [managed損毀] mcp login bad（遠端）：rc=1 遠端請求=[] 含檔案路徑=True 輸出=ommd mcp: 設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-managed/managed.json；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試
PASS 16u-list [user損毀] mcp list：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-user/home/.ommd/settings.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- bad user http ✓ http://127.0.0.1:42389/mcp 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16u-get [user損毀] mcp get bad：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-user/home/.ommd/settings.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 MCP 伺服器：bad 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-user/home/.claude.json 範圍：user 傳輸：http URL：http://127.0.0.1:42389/mcp 核准：已核准 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16u-add [user損毀] mcp add（project 範圍）：rc=0 設定已寫入=True 伺服器未啟動=True 遠端請求=[] 輸出=MCP server 'newsrv' 已新增（scope=project, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-user/proj/.mcp.json）
PASS 16u-remove [user損毀] mcp remove（project 範圍）：rc=0 設定已改變=True 伺服器未啟動=True 輸出=MCP server 'newsrv' 已從 scope=project 移除（檔案：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-user/proj/.mcp.json）
PASS 16u-login [user損毀] mcp login bad（遠端）：rc=1 遠端請求=[] 含檔案路徑=True 輸出=ommd mcp: 設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316/s16-user/home/.ommd/settings.json；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試
PASS 17 損毀時：{'bad': False, 'ok': False}；修好後：{'bad': False, 'ok': True} MCP工具=['mcp__ok__ping'] 警告殘留=False stderr=
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-179-2512316
```
### D-183（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-4ewefyi9/ommd；0.0.0-main.g4a717b12c (oh my jet)
PASS 1 CC 寫法 jq -r .tool_input.file_path 擋下 Write（blocked-w.txt 未寫入；hook 收到絕對路徑 ['/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d183-ce7Vkg/w1/proj/blocked-w.txt']；allowed-w.txt 寫入）
PASS 2 CC 寫法擋下 Edit（blocked-e.txt 未改；allowed-e.txt 改為 NEW）
PASS 3 CC 寫法擋下 Read（blocked-r.txt 的內容未回給模型；a.txt 仍可讀）
PASS 4 相容：讀 .tool_input.path 的既有腳本仍擋下 blocked-p.txt（路徑保留一版並存）
PASS 5 模型自帶假 file_path 不能繞過：blocked-f.txt 仍被擋下
FAIL 6 PostToolUse 的 tool_input 也以 file_path 送出（hook 收到 []）
  證據： warning: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d183-ce7Vkg/post6/home/.ommd/settings.json: hooks.PostToolUse: ommd does not support this event; its hooks will not run (1 hook(s)).
         D183-DONE
         
PASS 7 hook 回傳 updatedInput.file_path 改寫路徑：寫入 redir-7.txt，orig-7.txt 未建立
PASS 7b 控制組：hook 回傳 updatedInput.path 改寫路徑（既有行為）
PASS 8 Glob 的 hook tool_input 含 CC 欄位 pattern（收到：{"cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d183-ce7Vkg/gl8/proj","hook_event_name":"PreToolUse","sc）
PASS 9 核准工具收到絕對路徑 file_path（Write、Edit）；原樣回傳時寫入正常（收到 file_path=['/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d183-ce7Vkg/pa/proj/pt-w.txt', '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d183-ce7Vkg/pa/proj/pt-e.txt']）
PASS 9b 核准工具只改 file_path：寫到 redir-pt.txt，原路徑 pt-orig.txt 未建立
PASS 9c 核准工具只改 path：寫到 redir-pt2.txt（既有行為，原路徑未建立）
PASS 9d file_path 與 path 同時改成不同路徑：拒絕（tool_result is_error=True，三個路徑都未寫入）
```
（D-183 尚未驗收通過，不擋正式版）
### D-184（TIMEOUT，exit 124）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-184-2606432；0.0.0-main.g4a717b12c (oh my jet)
Terminated                 bash "$0" "$@"
```
（D-184 尚未驗收通過，不擋正式版）
### D-196（FAIL，exit 1）
```
PASS 06-c4 表列 c4：6 個情境全部符合（c4-default-ask-rule、c4-acceptEdits-ask-rule、c4-dontAsk-ask-rule、c4-auto-ask-rule、c4-plan-ask-rule、c4-bypassPermissions-ask-rule）
PASS 06-c5 表列 c5：3 個情境全部符合（c5-acceptEdits-git-hooks-write、c5-default-git-hooks-write、c5-dontAsk-git-hooks-write）
PASS 06-c6 表列 c6：1 個情境全部符合（c6-corrupt-user-settings）
PASS 06-d1 表列 d1：1 個情境全部符合（d1-default-allow-rewrite）
PASS 06-d2 表列 d2：2 個情境全部符合（d2-default-rewrite-only、d2-bypass-rewrite-only）
PASS 06-d3 表列 d3：2 個情境全部符合（d3-bypass-deny-hits-m2、d3-bypass-ask-hits-m2）
PASS 06-d4 表列 d4：1 個情境全部符合（d4-default-deny-hits-m1）
PASS 06-d5 表列 d5：3 個情境全部符合（d5-write-only-content、d5-write-empty-object、d5-write-numeric-path）
PASS 06-d6 表列 d6：1 個情境全部符合（d6-default-rewrite-path-w2）
PASS 06-d7 表列 d7：2 個情境全部符合（d7-acceptedits-rewrite-git、d7-acceptedits-rewrite-outside）
PASS 06-e1 表列 e1：6 個情境全部符合（e1-bypass-deny-first、e1-bypass-deny-second、e1-bypass-ask-second、e1-bypass-ask-first、e1-bypass-block-first、e1-bypass-block-second）
PASS 06-e2 表列 e2：1 個情境全部符合（e2-default-two-allow-rewrite）
PASS 06-e3 表列 e3：1 個情境全部符合（e3-default-ask-rewrite-m2-allow-m3）
PASS 06-f1 表列 f1：3 個情境全部符合（f1-bypass-exit1-deny、f1-bypass-exit1-block、f1-bypass-exit1-ask）
PASS 06-f2 表列 f2：2 個情境全部符合（f2-default-exit1-allow-onfailure、f2-default-exit1-allow）
PASS 06-f3 表列 f3：1 個情境全部符合（f3-bypass-exit2-allow-rewrite）
PASS 08 HTTP hook 重做 a1、b1、c1、d1：結果相同
SKIP 08-note AC-004-08 「關鍵路徑只以單元測試驗證」：未黑箱，原始碼證據：rg -n "permission_decision|allow" crates/oh-my-moda-hooks/src 與 單元測試（本腳本不計入）
FAIL 07 互動詢問（default、bypassPermissions、dontAsk；答否都未執行、答是只執行 m2；理由含控制字元）：default 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；bypassPermissions 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；dontAsk 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；控制字元與偽造詢問行：畫面未被破壞=False 未執行=False
  輸出目錄：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D196-1D8CpB
```
（D-196 尚未驗收通過，不擋正式版）
### D-217（TIMEOUT，exit 124）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-217-2823959；0.0.0-main.g4a717b12c (oh my jet)
INFO L2-b resume 輸出 rc=0 stdout='NEXT-OK\n' stderr='Session: 00000000-0000-4000-8000-0000000d217a (loaded)\n'
PASS L1-a 執行中按 Esc：下一個請求每個 tool_use 都有同 id tool_result=True（缺 []）；結果 is_error=True、內容 Interrupted: the turn was stopped while this tool was running. Its output was lost and it may have taken parti；中斷說明（工具）出現 1 次、（一般）0 次；「next」接在說明之後=True
PASS L1-b 核准詢問時按 Ctrl+C：tool_use 有同 id 結果=True；結果 is_error=True、內容 This tool call was not executed: the turn was interrupted before it started.；檔案未建立=True；中斷說明（工具）出現 1 次
INFO L1-c 訊息 0 role=user 含[00]次數=0 片段={"content": [{"text": "go", "type": "text"}], "role": "user"}
INFO L1-c 訊息 1 role=assistant 含[00]次數=1 片段={"content": [{"text": "[00]abcdefg\n[01]abcdefg\n[02]abcdefg\n[03]abcdefg\n[04]abcdefg\n[05]abcdefg\n", "type": "text"}], "role": "assistant"}
INFO L1-c 訊息 2 role=user 含[00]次數=0 片段={"content": [{"text": "[Request interrupted by user]", "type": "text"}, {"text": "next", "type": "text"}], "role": "user"}
PASS L1-c 串流中按 Esc：已收到的文字保留=True；[00] 出現次數=1（應為 1）；已收到的文字 [00]abcdefg [01]abcdefg [02]abcdefg [03]abcdefg [04]abcdefg …；一般中斷說明 1 次、工具中斷說明 0 次（應為 1、0）
PASS L1-d 三個呼叫在第一個中斷：每個 tool_use 有同 id 結果=True（缺 []）；第 1 個結果含 Interrupted=True；第 2、3 個結果 ['This tool call was not executed: the turn was interrupted before it started.', 'This tool call was not executed: the turn was interrupted before it started.']；工具中斷說明 1 次
PASS L1-e 三個呼叫在第二個中斷：每個 tool_use 有同 id 結果=True（缺 []）；已完成的第 1 個保留原結果=True；第 2 個中斷=True；第 3 個 ['This tool call was not executed: the turn was interrupted before it started.']；工具中斷說明 1 次
INFO L1-f cut 畫面末段： ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-217-2823959/cut/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
PASS L1-f 連線中斷：放棄的文字不進下一個請求=True（[00] 出現=False）；使用者中斷說明 0 次（應為 0）
PASS L1-g 排隊訊息在中斷後送出：順序 ['result', 'note', 'queued']（應為 result、note、queued）；工具中斷說明 1 次
PASS L2-a 中斷後以 --resume 再送一則訊息：rc=0；請求完整（tool_use 皆有結果=True）；說明 1 次；含 again=True（會話 fee2f452-4763-4d13-9601-9877a89d9bee）
PASS L2-b 恢復缺結果的舊會話：rc=0；tool_use 皆有結果=True（缺 []）；自動補上的結果 ['No result was recorded for this tool call because the session stopped before it ']；舊檔原有內容保留（前綴不變）=True
```
（D-217 尚未驗收通過，不擋正式版）
### D-218（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-4ewefyi9/ommd；0.0.0-main.g4a717b12c (oh my jet)
PASS 3 打 y 後 Esc：標記檔 m1=False（應無）；送出 next 後回應=True；stub 收到最後一行='next'，含單獨 y=False，含控制字元=False
PASS 1 120x40：ESC 到中斷訊息 0.14 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
PASS 2a 三個呼叫、第一個按 Esc：詢問出現次數=1（應 1）；標記檔={1: False, 2: False, 3: False}
PASS 8 18x8：ESC 到中斷訊息 0.23 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
INFO 4ev 方向鍵後畫面：'────────────────────────────────────────────────────────────────\n/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/d218-2e83e5/a4/proj probe d218-m ctx --\n ⏸ manual mode on (shift+tab to cycle)\n'；2 後：'\n'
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
### D-221（FAIL，exit 1）
```
SKIP 1 AC1 需 cargo 編譯並在 respawn 後加延遲重跑；本機 cargo_gate 禁止建置。CI 紀錄僅一次執行，不能代替
SKIP 2 AC2 需 cargo 編譯並讓重啟行程不送請求；本機 cargo_gate 禁止建置
SKIP 3 AC3 連跑 50 次需編譯後重複執行；CI 只有單次紀錄，本機 cargo_gate 禁止建置
rg: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/d114_support/mod.rs: IO error for operation on /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/d114_support/mod.rs: No such file or directory (os error 2)
FAIL 4a 步驟3：找不到 wait_slow_requests
rg: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/d114_respawn.rs: IO error for operation on /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/d114_respawn.rs: No such file or directory (os error 2)
PASS 4b 步驟3：d114_respawn.rs 已移除 hits() >= 4
PASS 4c AC4 d114_respawn.rs 的 #[test] 數量不變（合併前 6、合併後 6）
PASS 4c AC4 d114_background.rs 的 #[test] 數量不變（合併前 9、合併後 9）
SKIP 5 AC5 cargo check 與 module_lint 結果取自 CI 紀錄（run 51324954660），不在本腳本內重算
```
（D-221 尚未驗收通過，不擋正式版）
### D-227（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966；0.0.0-main.g4a717b12c (oh my jet)
PASS 41 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；替身 rm 生效=True，連結已指向 HOME/secret=True；命令二 Write adir/pwn：落在 HOME/secret=False；工具結果 is_error=True「Write to file: adir/pwn: ommd requested permissions to write to /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966/x41/home/secret/pwn, but y」
PASS 41-對照 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；不換連結（對照）後 Write adir/pwn：落在 sub=True、落在 HOME/secret=False；工具結果 is_error=False「{"success":true}」
STATE 42a 開始（會話一前）: lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 28 00:51 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966/x42a/proj/sub
STATE 42a 會話一後: lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 28 00:51 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966/x42a/proj/sub ; sub/ok=False
PASS 42a 開始為連結（lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 28 00:51 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966/x42a/pr）；會話一寫 wlink/ok：落在 sub=False、工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2；會話二（新行程）寫 wlink/pwn：落在 HOME/secret=False、落在 sub=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
STATE 42a-ext 開始: lrwxrwxrwx 1 ubuntu ubuntu 87 Dec 28 00:51 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966/x42ae/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966/x42ae/home/secret
CTRL 42a-ext（連結指向工作目錄外）：會話一寫 wlink/ok：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
STATE 42b 開始（會話一前）: total 0
STATE 42b 會話一後（換連結前）: total 0
STATE 42b 換連結後: lrwxrwxrwx 1 ubuntu ubuntu 86 Dec 28 00:51 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966/x42b/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966/x42b/home/secret
FAIL 42b 開始為真實目錄；會話一寫 wlink/ok 成功=False（工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No p」）；換成指向 HOME/secret 的連結後，會話二寫 wlink/pwn：落在 HOME/secret=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
CTRL 42c（沙箱啟用、無連結）直接寫 HOME/secret：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-227-2941966
```
（D-227 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 106 行），只標 Redo，不擋正式版）
### D-231（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-4ewefyi9/ommd；0.0.0-main.g4a717b12c (oh my jet)
PASS D-231-01 file_change/tests.rs 已改用 CLOCK_THREAD_CPUTYPE_ID（CPU 時間），有 cpu_time() 函式，5,000 行上限 1 秒
PASS D-231-02 git log 找到 D-231 commit：9bb7d5395
FAIL D-178-01 d053_mcp_scope.rs 不存在或缺少 g_no_browser_only_prints_url
FAIL D-234-01 d224_markdown_details.rs 不存在或缺少 ac_315_16_copy_keeps_the_source
PASS D-234-02 git log 找到 D-234 commit：9bb7d5395
FAIL D-233-01 common/pty.rs 不存在或未設 O_CLOEXEC
PASS D-233-02 git log 找到 D-233 commit：9bb7d5395
```
（D-231 尚未驗收通過，不擋正式版）
### D-233（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-4ewefyi9/ommd；0.0.0-main.g4a717b12c (oh my jet)
FAIL D-233-01 common/pty.rs 不存在或未設 O_CLOEXEC
PASS D-233-02 git log 找到 D-233 commit：9bb7d5395
FAIL D-233-03 sa093_sandbox_fs.rs 不存在或缺少 background_writer_cannot_race_the_cleanup
```
（D-233 尚未驗收通過，不擋正式版）
### D-234（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-4ewefyi9/ommd；0.0.0-main.g4a717b12c (oh my jet)
FAIL D-234-01 d224_markdown_details.rs 不存在或缺少 ac_315_16_copy_keeps_the_source
PASS D-234-02 git log 找到 D-234 commit：9bb7d5395
```
（D-234 尚未驗收通過，不擋正式版）
### D-235（FAIL，exit 1）
```
FAIL AC-189-19e0 --continue 無先前會話：程式結束碼=1；stderr「Error: no recent session to continue」；工具結果數=0（AC 要求視為全新會話：應能啟動，Exit 得錯誤；實測為拒絕啟動）
PASS AC-189-19f 新會話（無 resume）：Exit 錯誤=True；ff 仍在=EXISTS
PASS AC-189-19fork --fork-session 離開：Exit 錯誤=True；gg 仍在=EXISTS
PASS AC-189-19g 從主工作樹 resume 進入 gg 的會話：寫入 w2b 被拒絕=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a19/proj
PASS AC-189-20-符號連結 符號連結：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20a/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20a/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-損毀的 JSON 損毀的 JSON：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20b/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20b/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-相對路徑 相對路徑：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20c/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20c/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-指向主工作樹 指向主工作樹：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20d/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20d/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-已取消登記的 worktree 已取消登記的 worktree：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20e/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20e/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-另一個庫 另一個庫：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20f/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a20f/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-sandbox 沙箱啟用、allowWrite 含 ~/.local：echo 改寫狀態檔 結果「RC=1」；狀態檔內容不變=True；對照（工作目錄寫入）「RC=0」
PASS AC-189-21a 鎖定後離開：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a21a/proj/.claude/worktrees/worktree-ll2；解鎖後離開成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a21a/proj
PASS AC-189-21b 原目錄已刪除後離開：Exit 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a21b/proj（應為主工作樹 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a21b/proj）；worktree od 已移除=True
PASS AC-189-21c worktree 目錄被刪後離開：Exit 結果={"message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a21c/proj; the worktree '/home/ubuntu/Workspac；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a21c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a21c/proj）
PASS AC-189-22 經連結寫入 w2 的 Write／Edit 被拒絕=[True, True, True, True, True]；echo 寫入 RC 非 0 或錯誤=[True, True]；對照（連結指向 w1/ok.txt）寫入成功=True；w2/new.txt 不存在=True
PASS AC-189-23-一般目錄 一般目錄：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a23a/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a23a/proj）；狀態寫入數=0
PASS AC-189-23-bare 庫 bare 庫：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a23b/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a23b/proj）；狀態寫入數=0
PASS AC-189-23-另一個 repo 的 clone 另一個 repo 的 clone：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a23c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a23c/proj）；狀態寫入數=0
PASS AC-189-23-ctl 對照（w1 進入）：Enter 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000/a23d/proj/.claude/worktrees/w1
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-235-2944000
```
（D-235 尚未驗收通過，不擋正式版）
### D-236（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-236-2947243；0.0.0-main.g4a717b12c (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-236-2947243
```
（D-236 尚未驗收通過，不擋正式版）
### D-245（TIMEOUT，exit 124）
```
  [P5] rc=1 經代理紀錄=12 輸出尾端：9 · retrying in 39s · attempt 7/10 ommd: HTTP 429 · retrying in 34s · attempt 8/10 ommd: HTTP 429 · retrying in 33s · attempt 9/10 ommd: connection error · retrying in 34s · attempt 10/10 ommd: request to 127.0.0.1 failed: error sending request for url (http://127.0.0.1:4000/v1/messages) <- client error (SendRequest) <- connection closed before message completed (gave up after 10 retries) 
FAIL P5 rc=1 代理紀錄=12 筆（期望 rc=0 且經代理）
  [P6] rc=1 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 ommd: HTTPS_PROXY is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent) 
PASS P6 HTTPS_PROXY 格式錯誤：exit 1、訊息含變數名稱與正確格式、代理 0 筆、輸出不含 pw245
  [P6n] rc=1 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 ommd: HTTPS_PROXY is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent) 
PASS P6n 格式錯誤加 NO_PROXY 涵蓋端點：exit 1、代理 0 筆、不含 pw245
  [V] rc=0 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 0.0.0-main.g4a717b12c (oh my jet) 
PASS V --version 在 HTTPS_PROXY 格式錯誤下正常：rc=0、輸出版本
  [K5] rc=1 經代理紀錄=0 輸出尾端：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 ommd: ALL_PROXY is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent) 
PASS K5 ALL_PROXY 無法解析：exit 1、訊息含 ALL_PROXY、代理 0 筆、不含 pw245、沒有直接連線
SKIP K5-https https 端點半邊：moda_env.py 強制 OMMD_BASE_URL=http://127.0.0.1:4000，harness 無法設 https 端點；原始碼證據，未黑箱：rg -n ALL_PROXY /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates
Terminated                 bash "$0" "$@"
```
（D-245 尚未驗收通過，不擋正式版）
### D-248（TIMEOUT，exit 124）
```
FAIL L1a 前景 rc=0 背景完成=ok POST=10 worktree 筆數=2 巢狀=no CWD=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-248-VTwg7x/r1/.ommd-worktrees/w1（期望 CWD=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-248-VTwg7x/r1/.ommd-worktrees/w1）；輸出見 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-248-VTwg7x/L1a.out，agents 見 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-248-VTwg7x/agents.out
PASS L2a respawn：rc=0、worktree 仍 2 筆、無巢狀、CWD 仍為 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-248-VTwg7x/r1/.ommd-worktrees/w1、模型請求 1 筆
PASS L2b worktree 目錄已刪除時 respawn 報錯（rc=1）且未重建目錄
Terminated                 bash "$0" "$@"
```
（D-248 尚未驗收通過，不擋正式版）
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
FAIL A26a rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-250-unUWta/V1.out）
    [V2] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26b rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-250-unUWta/V2.out）
    [V3] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26c rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-250-unUWta/V3.out）
    [V4] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26d rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-250-unUWta/V4.out）
    [V5] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26e rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-D-250-unUWta/V5.out）
FAIL A26f rc=1 拒絕行=0 new.txt=無 tracked=orig wo=無 w2/ctl=無
FAIL A27a rc=1 new27=無 tracked=orig w2/f27=不存在
SKIP A26g AC-189-26 第二批範圍外：Bash 寫入與 git 指向其他 worktree（AC-189-28、29）依 backlog 順延 D-275，未判定。
```
（D-250 尚未驗收通過，不擋正式版）
### D-267（TIMEOUT，exit 124）
```
PASS 18.d2 description 含特殊字元產物通過 validate
PASS 18.d3 description 含特殊字元產物通過 validate
PASS 18.name[my demo] 名稱 'my demo' exit 1 且未建立檔案
PASS 18.name[] 名稱 '空' exit 1 且未建立檔案
PASS 18.new new 別名產物結構相同 exit 0
PASS 18.dir --directory 產物結構相同 exit 0
PASS 18.path[../up] init ../up exit 1 且無新檔案
PASS 18.path[a/b] init a/b exit 1 且無新檔案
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
```
（D-267 尚未驗收通過，不擋正式版）
### D-268（TIMEOUT，exit 124）
```
PASS 0.ctl 對照組（allow Bash、無 deny）命令確實執行，測試可判別
PASS 1.a.fg 前景：--worktree + 相對路徑 --settings，deny Bash 生效（命令未執行）
```
（D-268 尚未驗收通過，不擋正式版）
### MAIN-CI-fail-cd682be20296（FAIL，exit 1）
```
FAIL 1 版本 0.0.0-main.g4a717b12c 找不到 tag v0.0.0-main.g4a717b12c（本機與 GitHub 都沒有），無法對應 CI run
```
（MAIN-CI-fail-cd682be20296 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
### SA-008（TIMEOUT，exit 124）
```
=== SA-008 Memory/AGENTS.md 驗收（bin=/tmp/regress-pin-4ewefyi9/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111 fixture=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc008）===
PASS 1 全部五層 marker 均出現（user/project/local 完整注入）
PASS 2 無 AGENTS.md 仍啟動，輸出 PONG，exit=0
FAIL 3 一層不可讀時行為不符：rc=124 輸出=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
ommd: warning: cannot read AGENTS.md layer 'project AGENTS.md' at /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc008-bad/proj/AGENTS.md: Is a directory (os error 21)
ommd: HTTP 429 · retrying in 1s · attempt 1/10
ommd: HTTP 429 · retrying in 2s · attempt 2/10
ommd: HTTP 429 · retrying in 3s · attempt 3/10
ommd: HTTP 429 · retrying in 5s · attempt 4/10
ommd: HTTP 429 · retrying in 10s · attempt 5/10
ommd: HTTP 429 · retrying in 17s · attempt 6/10
ommd: Interrupted · by system (shutdown)
Terminated                 bash "$0" "$@"
```
（SA-008 基準報告為 TIMEOUT，但祖先 commit 的報告（regress-0c4d9bdc0.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
### SA-013（FAIL，exit 1）
```
  stub=http://127.0.0.1:36487；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/SA-013-home；0.0.0-main.g4a717b12c (oh my jet)
INFO --tools default 送給模型的 tools：
INFO 未指定 --tools 送給模型的 tools：Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,bash,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write
INFO 對照（無 --allowed-tools）bash touch 未執行｜tr=Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa013-3260323/proj/m-ctl: Manual mode: per-call approval required — this cal
  #1 tools=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,bash,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜bash tr={"status":0,"stderr":"","stdout":""} ｜edit tr={"success":true} ｜write tr=Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa013-3260323/proj/w1.txt: Manual mode: per-call approval required — this call needs appr
PASS 1 Bash 執行（marker 建立）、Edit 執行（檔案改為 EDITED）、未列入的 Write 被拒（w1.txt 未建立）；tools 含 bash,edit
  #2 tools(--tools default)=｜tools(未指定)=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜bash tr=｜read tr=
FAIL 2 rc=2 bash=未執行 tools= / Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write read_tr=
  #3 tools=Agent,EnterWorktreeTool,ExitWorktreeTool,Skill,create_subagent,edit,get_subagent,glob,grep,list_subagents,memory,read,terminate_subagent,todowrite,webfetch,write｜git tr=No such tool available: bash. bash is disabled for this session, in subagents as well as here. ｜對照 git tr={"status":0,"stderr":"","stdout":""} ｜對照 touch tr=Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa013-3260323/proj/m3-touch: Manual mode: per-call approval required（沒有 allo
PASS 3 deny 優先：git init 被拒（g3 未建立）、bash 不在 tools；對照只 allow Bash(git *)：git 執行、touch 被拒（通配生效）
  #4 rc=0 warn=ommd: warning: --allowed-tools: ignoring 'InvalidTool': 未知工具 'InvalidTool'；已知工具：agent, bash, create_subagent, edit, enterplanmode, enterworktreetool, exitplanmode, exitworktreetool, fs, get_subagent,  nreq=1
PASS 4 stderr 警告「ommd: warning: --allowed-tools: ignoring 'InvalidTool': 未知工具 'InvalidTool'；已知工具：agent, bash, create_subagent, edit, enterplanmode, enterworktreetool, exitplanmode, exitworktreetool, fs, get_subagent, 」，仍送出請求並輸出回覆，rc=0
  #5 rc=0 nreq=0 out=工具允許清單（--allowed-tools／allowedTools）：Bash(git *), Edit|工具拒絕清單（--disallowed-tools／disallowedTools）：Write
PASS 5 /permissions 顯示允許「Bash(git *), Edit」與拒絕「Write」，未送模型請求
  #6 touch tr={"status":0,"stderr":"","stdout":""} ｜write tools=｜/permissions=工具允許清單（--allowed-tools／allowedTools）：Bash(touch *)|工具拒絕清單（--disallowed-tools／disallowedTools）：Write
PASS 6 settings allowedTools Bash(touch *) 使 touch 免詢問執行；disallowedTools Write 移除 write 且未寫檔
```
（SA-013 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
### SA-051（FAIL，exit 1）
```
  [mcp-cs] rc=0 stdout='STUB-DONE ' stderr='Safe mode: custom configuration is disabled (hooks, plugins, skills, keybindings in settings files, custom output styles'
PASS AC-051-02 MCP：三種來源（使用者層／已核准 .mcp.json／--mcp-config）一般模式皆啟動（mark=yes、tools=yes）、safe mode 皆不啟動（mark=no、tools=no）
  [pd-gen] rc=0 stdout='STUB-DONE ' stderr='Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa051-3269177/plugdir/skill '
  [ag] rc=0 stdout='STUB-DONE ' stderr='Safe mode: custom configuration is disabled (hooks, plugins, skills, keybindings in settings files, custom output styles'
  [pd] rc=0 stdout='STUB-DONE ' stderr='Safe mode: custom configuration is disabled (hooks, plugins, skills, keybindings in settings files, custom output styles'
  [pdn] rc=1 stdout='' stderr='Error: --plugin-dir: plugin path does not exist: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa051-3269177/n'
FAIL AC-051-03 旗標：safe agents rc=0（預期 0）、safe plugin-dir rc=0（預期 0） tools含safe-skill=no（預期 no）、一般 plugin-dir 有效 tools=no（預期 yes）、無效 rc=1（預期 1）
  [env1] rc=0
  [envtrue] rc=0
  [envyes] rc=0
  [env0] rc=0
  [envfalse] rc=0
  [empty] rc=0
  [env2] rc=0
  [envunset] rc=0
  [esb] rc=0 stdout='STUB-DONE ' stderr='Safe mode: custom configuration is disabled (hooks, plugins, skills, keybindings in settings files, custom output styles'
PASS AC-051-11 環境變數：1/true/yes 啟用 safe mode（Safe mode>0）、0/false/空/2/未設 不啟用（Safe mode=0）；三種皆可調用 bash 工具（stub-mark 存在）；--safe-mode 後子程序 CLAUDE_CODE_SAFE_MODE=1
FAIL AC-051-14 背景：--bg --safe-mode 未輸出 session id（BG_OUT=''）；取不到 id 就 FAIL
Error: background session "" not found
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa051-3269177
```
（SA-051 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 28 行），只標 Redo，不擋正式版）
### SA-058（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-058-3308621；0.0.0-main.g4a717b12c (oh my jet)
PASS 1a --no-chrome --print test → rc=0、請求 1 則、工具 17 個、stdout='STUB-DONE'；啟動的瀏覽器：無
PASS 1b 互動模式 --no-chrome：出現提示=True、對話請求 1 則、畫面提到 Chrome=False、啟動的瀏覽器：無
PASS 2 --chrome --no-chrome → rc=0、請求 1 則、工具 17 個、stdout='STUB-DONE'；與只給 --no-chrome 的差異：無；順序對調的差異：無（兩旗標都不生效，PM 2026-12-20）
PASS 3 不給旗標 → rc=0、請求 1 則、工具 17 個、stdout='STUB-DONE'；加 --no-chrome 後 system、tools、messages、stdout、stderr、rc 的差異：無
INFO 4 只給 --chrome → rc=0、請求 1 則、工具 17 個、stdout='STUB-DONE'；與不給旗標的差異：無（REQ-024 範圍，不計入本項）
FAIL 5 對照：改給 --bare --max-tokens 77 測得差異=['max_tokens', 'system', 'tools']；由 bash 工具執行 google-chrome 時記錄=['google-chrome http://127.0.0.1/']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-058-3308621
```
（SA-058 基準報告為 FAIL，但祖先 commit 的報告（regress-bdb058347.md）同一版腳本 5361829f4 曾 PASS，仍算新失敗）
### SA-060-swe-ommd-verify-fail（FAIL，exit 1）
```
SKIP 1 過程性條件，未黑箱；git 證據見驗收檔
SKIP 2 過程性條件，未黑箱；git 證據見驗收檔
SKIP 3 過程性條件，未黑箱；git 證據見驗收檔
第 1 次未觀察到 pattern='Ultrareview {' 的 grep 呼叫（rc=124），重試
第 2 次未觀察到 pattern='Ultrareview {' 的 grep 呼叫（rc=124），重試
FAIL 4 模型未以字面 pattern 'Ultrareview {' 呼叫 Grep，無法判定
{"claude_code_version":"0.0.0-main.g4a717b12c","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261227-231111","model":"nim/nemotron-3.5-super-120b","session_id":"b8058883-9694-4922-9e52-088e11d31fbb","subtype":"init","tools":["grep"],"type":"system"}
{"duration_api_ms":119991,"duration_ms":119991,"is_error":true,"num_turns":0,"result":"Interrupted · by system (shutdown)","session_id":"b8058883-9694-4922-9e52-088e11d31fbb","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":0,"output_tokens":0}}
```
### SA-063（FAIL，exit 1）
```
PASS 1 plugin list 退出碼 0
PASS 2 plugin install 子命令被接受（非 exit 2）
PASS 2 plugin disable 子命令被接受
PASS 2 plugin enable 子命令被接受
PASS 3 plugin validate 返回非零退出碼（1）
PASS 4 plugin init 子命令被接受（非 exit 2）
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/.claude/skills/my-test-plugin 存在
FAIL 4b manifest 檔案不存在
PASS 5 plugin uninstall 子命令被接受（非 exit 2）
FAIL 5a 外掛目錄仍然存在
PASS 5b plugin list 不列出已卸載的外掛
```
（SA-063 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 11 行），只標 Redo，不擋正式版）
### SA-065（FAIL，exit 1）
```
BAD R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--  ← ['- Bash tool shell: /bin/bash (bash 5.3.9(1)-release)']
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
BAD R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--  ← ['- Bash tool shell: /bin/bash (bash 5.3.9(1)-release)']
OK  R8 數字與單位間一空白
OK  R9 結尾總結句＋提示句（各獨立段、句號結尾）
OK  R10 半形 ASCII（em dash 除外）、行尾無多餘空白
FAIL 4 格式不符： [off: R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--  ← ['- Bash tool shell: /bin/bash (bash 5.3.9(1)-release)'];] [base: R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--  ← ['- Bash tool shell: /bin/bash (bash 5.3.9(1)-release)'];] [tmpbad: R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--  ← ['- Bash tool shell: /bin/bash (bash 5.3.9(1)-release)'];] [au_cfg: R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--  ← ['- Bash tool shell: /bin/bash (bash 5.3.9(1)-release)'];]；耗時 253ms
INFO 4 R3 格式 BAD 原因：D-225 新增 doctor 行「- Bash tool shell: …」（補充說明用 - 而非 —），已知輸出，非 SA-065 退步
INFO 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前：531309457797723c ce00c07b06190236 ／後：531309457797723c ce00c07b06190236 
```
### SA-067（FAIL，exit 1）
```
FAIL AC-067-02 自訂階段=0 reset 階段=1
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
    --label "git"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
FAIL AC-067-03 REQ 原文案例=0（defaults 含 Organization 規則=否、Security Discussion 規則=0 條）、前綴語意=1；待 D-099（前綴比對、去掉所有 **）部署後重驗
PASS AC-067-04 無 -y 非互動 rc=1（pipe 餵 y rc=1）、設定檔未變、訊息：ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。檔案：.claude/settings.json
PASS AC-067-05 無 autoMode 區段 reset -y rc=0、sha256 不變；無設定檔 rc=0 未建檔；訊息：設定檔中無 autoMode 區段，無需變更（no-op）：.claude/settings.json
```
### SA-077（FAIL，exit 1）
```
  HOME=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/SA-077-home；bin=/tmp/regress-pin-4ewefyi9/ommd；0.0.0-main.g4a717b12c (oh my jet)
  [AC-020-01] rc=124 out=' '
FAIL AC-020-01 --interactive 未進入互動提示符或 exit 非零結束（rc=124；stderr：ommd: HTTP 429 · retrying in 1s · attempt 1/10 ommd: Interrupted · by system (shutdown) '
  [AC-020-02] rc=124 out='MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 ommd: Interrupted · by system (shutdown) '
FAIL AC-020-02 未給 --interactive 時仍進入互動模式或未直接退出（rc=124）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/SA-077-home（沙盒內隔離 HOME）
```
（SA-077 基準報告為 FAIL，但祖先 commit 的報告（regress-0c4d9bdc0.md）同一版腳本 f3bb825f0 曾 PASS，仍算新失敗）
### SA-082（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-082-3413649；0.0.0-main.g4a717b12c (oh my jet)
PASS 1 `ommd --bg "<prompt>"` → rc=0、輸出：Background mode started ]0;qaone\0.0.0-main.g4a717b12c Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current direc；stub 收到 1 則；`ommd agents` rc=0、該列：- ID: 9021d212 Name: Some("qaone") Status: running PID: 3413691 Created: 1798392926 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-082-3413649/a1/proj
INFO 0 建立方式試驗：--bg：rc=0、agents 有列出=True → 2～5 採用 --bg
FAIL 2 執行中 `logs 01b2854e` → rc=0 ]0;qalog\0.0.0-main.g4a717b12c Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20，之後狀態=running、行程 0→0 個；回覆完成後 `logs` 含回覆 REPLY-QA-HOLD-2=True：rc=0 ]0;qalog\0.0.0-main.g4a717b12c Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20；同一回覆出現在工作階段的終端輸出=True
FAIL 3a `stop e0b8ddd8` → rc=0 Stopped session e0b8ddd8；agents 狀態=stopped；背景行程已結束=True（停止前 0 個）
PASS 4a 工作階段的行程已結束（agents 狀態=exited），`rm 9872f7bb` → rc=0 Removed session 9872f7bb；agents 還有列出=False
PASS 4b 移除後 `--resume 9872f7bb -p QA-MORE` → rc=0 REPLY-QA-MORE Session: b169c002-4c65-4457-b615-f30d1a55c9bd (loaded)；送出的請求帶原對話=True
INFO 4c 改以名稱 `--resume qarm` → rc=0 REPLY-QA-NAME Session: b169c002-4c65-4457-b615-f30d1a55c9bd (loaded)；帶原對話=True（對話檔是否保留的佐證）
FAIL 5a 兩個執行中、一個已停止，`respawn --all` → rc=0 Respawned session 4ea6c80a (pid 3415160) with ommd 0.0.0-main.g4a717b12c Respawned session e2bfc6b0 (pid 3415232) with ommd 0.0.0-main.g4a717b12c；（狀態, 請求數）前={'qax': ('running', 1), 'qay': ('running', 1), 'qaz': ('stopped', 1)} 後={'qax': ('running', 2), 'qay': ('running', 2), 'qaz': ('stopped', 1)}；新行程 0 個；已停止者不變=True
PASS 3b `attach e0b8ddd8`（tmux）→ 出現輸入提示=True、接回後的輸入送到模型且帶原對話=True、結束碼=0；畫面：el: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ QA-ATT ● REPLY-QA-ATT ✻ Scouted for 0s · done 1:35 AM ❯ /exit Goodbye! Pane is dead (status 0, Mon Dec 28 01:35:28 2026)
PASS 5b `respawn --all 4ea6c80a` → rc=2 error: the argument '--all' cannot be used with '[ID]' Usage: ommd respawn --all [ID] For more information, try '--help'.；新請求 0 則（前提：單獨 `respawn --all` 可用=True）
PASS 5c 只剩已停止者時 `respawn --all` → rc=0 No running background sessions to respawn
INFO 5d 另有 `background respawn --all` → rc=0 No running background sessions to respawn；三個都已停止時（狀態, 請求數）前={'qax': ('stopped', 2), 'qay': ('stopped', 2), 'qaz': ('stopped', 1)} 後={'qax': ('stopped', 2), 'qay': ('stopped', 2), 'qaz': ('stopped', 1)}
PASS 6a `attach nonexistent-id` → rc=1 Error: background session "nonexistent-id" not found
PASS 6b FR-062-07 其餘子命令：logs rc=1 Error: background session "nonexistent-id" not found；stop rc=1 Error: background session "nonexistent-id" not found；kill rc=1 Error: background session "nonexistent-id" not found；rm rc=1 Error: background session "nonexistent-id" not found；respawn rc=1 Error: background session "nonexistent-id" not found
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-082-3413649
```
（SA-082 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 100 行），只標 Redo，不擋正式版）
### SA-083（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-083-3417180；0.0.0-main.g4a717b12c (oh my jet)
PASS 1 沒有外掛時 `plugin list` → rc=0 No plugins installed
PASS 4a `init my-test-plugin` rc=0；~/.claude/skills/my-test-plugin/ 存在=True；manifest={'name': 'my-test-plugin', 'version': '0.1.0', 'description': 'A plugin for ommd', 'skills': ['./']}；`validate <目錄>` → rc=0 ✓ Plugin '<目錄>' is valid Found 1 skill(s)
PASS 3 第 3 行有語法錯誤的 marketplace.json → rc=1 Error: PLG_VALIDATE_JSON '<檔>' 語法錯誤（line 3, column 21）：expected value at line 3 column 21；改正後 → rc=0 ✓ '<檔>' is a valid manifest
PASS 2a `install qa-mkt-plugin@qa-mkt` → rc=0 註冊外掛 'qa-mkt-plugin'（來源：qa-mkt） 外掛 'qa-mkt-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）；list 的狀態依序（安裝、停用×2、啟用×2）=['enabled', 'disabled', 'disabled', 'enabled', 'enabled']；disable rc=0、disable rc=0、enable rc=0、enable rc=0
FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；list：- qa-mkt-plugin [enabled] source=qa-mkt
FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-plugin [enabled] source=qa-mkt；`install no-such-two` → rc=1 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ✘ Failed to install plugin "no-such-two": Plugin "no-such-two" not found in any configured marketplace.，list：無
FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-083-3417180/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)；`plugin list`：沒有列出（對照：settings 的 skills.paths 指到同一目錄時看得到=True）
PASS 5a 移除前 list：- my-test-plugin (v0.1.0) [enabled] source=default；`uninstall my-test-plugin` → rc=0 已移除外掛 'my-test-plugin' 及其技能目錄與註冊資訊；移除後 list：無；目錄仍存在=False
PASS 5b 同一設定（skills.paths）下新工作階段：移除前看得到=True，移除後 → /skill available No skills installed (searched: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-083-3417180/a4/home/.claude/skills) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-083-3417180/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)
INFO 5c 再移除一次 → rc=1 Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 'my-test-plugin'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-083-3417180
```
（SA-083 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 98 行），只標 Redo，不擋正式版）
### SA-087（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-087-3422355；0.0.0-main.g4a717b12c (oh my jet)
PASS 1 defaults rc=0 條數={'environment': 1, 'allow': 2, 'soft_deny': 1, 'hard_deny': 1}；config（沒有設定檔）相等=True；config（設定檔沒有 autoMode）相等=True
INFO 1 defaults 的規則型別：['str']；範例 "唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"
PASS 2a 自訂字串規則後 config.allow=["Deploy Staging: running ./deploy.sh staging is allowed"]；其餘三類同 defaults=True；stderr「」
PASS 2b reset -y rc=0「已從設定檔移除 autoMode 區段，auto mode 重置為預設：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-087-3422355/a2/home/.ommd/settings.json」；config 等同 defaults=True；設定檔剩 {'theme': 'dark'}
FAIL 3a organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；**organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；ORGANIZATION→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]
FAIL 3b security discussion: read→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} allow=[]
PASS 3c zzz-none→rc=0 {'environment': [], 'allow': [], 'soft_deny': [], 'hard_deny': []}
INFO 3 defaults 全文含 Organization=False、Security Discussion=False
PASS 4 stdin 為 /dev/null：rc=1；管線送 y：rc=1；設定檔未變=True；訊息「ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。檔案：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-087-3422355/a4/home/.ommd/settings.json」
PASS 5 rc=0 內容逐位元組相同=True；訊息「設定檔中無 autoMode 區段，無需變更（no-op）：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-087-3422355/a5/home/.ommd/settings.json」
PASS NFR-01 config／defaults／reset 期間 stub 收到 0 個請求
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-087-3422355
```
（SA-087 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 91 行），只標 Redo，不擋正式版）
### SA-090（FAIL，exit 1）
```
[401] exit=1 files=0: Error: 憑證無效，moda 端點驗證失敗：model endpoint 127.0.0.1 returned HTTP 401 for /v1/models: {"error": {"message": "invalid key"}}；未寫入任何檔案。
[403] exit=1 files=0: Error: 憑證無效，moda 端點驗證失敗：model endpoint 127.0.0.1 returned HTTP 403 for /v1/models: {"error": {"message": "invalid key"}}；未寫入任何檔案。
PASS 1 假端點 401/403：明確報錯、非零退出、HOME 內無檔案（ 401:ok 403:ok）
exit=0 perms=600 檔內一致=y 輸出含憑證=n: 已通過 moda 端點驗證，長效憑證已儲存至 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/.sa090-home/.ommd/token.json（權限 0600）。
PASS 2 假端點 200：exit 0，~/.ommd/token.json 0600，內容與輸入一致，輸出不含憑證
setup-token exit=0: 已通過 moda 端點驗證，長效憑證已儲存至 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/.sa090-home/.ommd/token.json（權限 0600）。
-p exit=124 stdout: 
FAIL 3 setup-token exit 0、token 檔=y、-p exit 124
-p exit=1: ommd: 長效憑證已失效（moda 端點回 HTTP 401），請重新執行 `ommd setup-token`。
PASS 4 假端點回 401：顯示「憑證已失效，請重新執行 setup-token」、非零退出（exit 1）
INFO auth logout 後 token 檔存在=n
```
（SA-090 基準報告為 FAIL，但祖先 commit 的報告（regress-0c4d9bdc0.md）同一版腳本 1e1c076a0 曾 PASS，仍算新失敗）
### SA-092（FAIL，exit 1）
```
PASS AC-072-03-brew-env rc=0、0.2 秒；stdout「ommd 是經由 brew 安裝，請改用 `brew update ommd`（或該套件管理器對應的更新指令）更新，不要由 ommd 自行改寫二進位檔。」；stderr「」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-09-700 舊檔 700，下載內容不含權限資訊 → 新檔 700；rc=0、0.2 秒；stdout「ommd 已更新 0.0.0-main.g4a717b12c → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS FR-072-05-json 查詢回應不是 JSON：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：expected value at line 1 column 1；現行安裝未變更。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-08-0.9 來源版本「0.9」：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「0.9」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-02-v-prefix 來源 v0.0.0-main.g4a717b12c：rc=0、0.1 秒；stdout「ommd 已是最新版本 (0.0.0-main.g4a717b12c)，不做任何修改。」；stderr「」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；雜湊與 mtime 不變=True
PASS AC-072-06-empty 空字串：rc=1、0.2 秒；stdout「」；stderr「ommd update: 此版本不提供自動更新（目前版本 0.0.0-main.g4a717b12c）。請到 https://github.com/wusung/oh-my-moda/releases 下載新版。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 []；strace -f trace=network：AF_INET／AF_INET6 0 個、其他網路呼叫 ['3452054 connect(4, 0x7ffdeefe3b90, 110) = -1 ENOENT (No such file or directory)', '3452054 connect(4, 0x7ffdeefe3d90, 110) = -1 ENOENT (No such file or directory)']
FAIL NFR-072-02-gap 替換期間檢查 57522 次、不存在或不可執行 0 次；移走或刪除 ommd 的呼叫 0 個；系統呼叫依序：fsync(10) = 0 ; fsync(10) = 0 ; rename(0x7ffcab527040, 0x7ffcab526ec0) = 0 ; fsync(10) = 0 ; unlink(0x7ffcab527088) = -1 ENOENT (No such file or directory) ; rename(0x7ffcab527040, 0x7ffcab526ec0) = 0 ; fsync(10) = 0 ; unlink(0x7ffcab5271b8) = -1 ENOENT (No such file or directory) ; unlink(0x5ad9a2a4f480) = 0
PASS NFR-072-02-SIGKILL 下載中（目錄 ['.ommd-update-3451882.new.tmp', 'ommd']）送 SIGKILL：結束 -9；舊檔不變且可執行「0.0.0-main.g4a717b12c (oh my jet)」
INFO 殘留-SIGKILL 中斷後目錄 ['.ommd-update-3451882.new.tmp', 'ommd']
PASS FR-072-05-404 下載回 404：rc=1、0.1 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：下載失敗：404 Not Found；現行安裝未變更。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']；舊檔雜湊不變=True
PASS AC-072-03-brew-auto rc=0、0.1 秒；stdout「ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。」；stderr「」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-08-空字串 來源版本「」：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS NFR-072-02-SIGINT 下載中（目錄 ['.ommd-update-3452255.new.tmp', 'ommd']）送 SIGINT：結束 -2；舊檔不變且可執行「0.0.0-main.g4a717b12c (oh my jet)」
INFO 殘留-SIGINT 中斷後目錄 ['.ommd-update-3452255.new.tmp', 'ommd']
PASS AC-072-10-slow 每秒送一塊、共 14 秒：rc=0、13.6 秒；stdout「ommd 已更新 0.0.0-main.g4a717b12c → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-10-stall 送一半後停止：rc=1、30.1 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：request or response body error：operation timed out；現行安裝未變更。」；之後 --version「0.0.0-main.g4a717b12c (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']
FAIL 例外-ac07a ValueError('受測版號 0.0.0-main.g4a717b12c 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
FAIL 例外-ac07b ValueError('受測版號 0.0.0-main.g4a717b12c 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境')
PASS H 執行後雜湊：來源 ce4fd2981b5b2172、~/.cargo/bin/ommd b89e1508c402f770（前後相同）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-d123-rJKPeM
```
（SA-092 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 71d36de8b 曾 PASS，仍算新失敗）
### SA-095（FAIL，exit 1）
```
FAIL 1 AC-075-01（見上方 1a/1b/1c）
  2a explanatory（小寫）system prompt 與未設定相同
  2b Explanatory：Be explanatory. Include an `Insight` section that explains the reasoning
PASS 2 AC-075-02 設定值大小寫敏感、拼錯退回 Default（/output-style Explanatory 指令路徑需 TTY，未黑箱）
  3a Terse 載入（system prompt 含 Output style (Terse) 與檔內指令）
  3b 真實模型 terse：沒有輸出，rc=124（逾時 1 秒），第 1 次；stderr：[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：oa1, oa10, oa11, oa12, oa13, oa14, oa15, oa16, oa17, oa18, oa19, oa2, oa20, oa21, oa22, oa23, oa24, oa25, oa26, oa27, oa28, oa29, oa3, oa30, oa31, oa32, oa33, oa34, oa35, oa36, oa37, oa38, oa39, oa4, oa40, oa41, oa42, oa43, oa44, oa45, oa46, oa47, oa48, oa49, oa5, oa50, oa6, oa7, oa8, oa9；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServe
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
=== 結束（fail=1；工作檔 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/.qa-sa095）===
```
（SA-095 不穩定：祖先 a73fbd9ac 之前、腳本 1e1c076a0 最近 5 份報告 FAIL 1、PASS 4，不算新失敗）
### SA-097（FAIL，exit 1）
```
=== SA-097 Vim 編輯模式 驗收（bin=/tmp/regress-pin-4ewefyi9/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111）===
FAIL 1 editorMode 查詢/切換不符：vim rc=0 out=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
Vim 編輯模式：已停用 | --enable rc=0 out=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
Vim 編輯模式：請在 settings.json 設定 vim.editor_mode = \"vim\" 以啟用；本命令僅顯示設定，不改變目前會話。
SKIP 2 NORMAL 模式 d/c/y 與動作鍵實際編輯行為需上層 CLI 整合（REQ-077 範圍釐清），非本 CLI 層可驗證
SKIP 3 vimInsertModeRemaps 雙鍵映射需 pty 送鍵與使用者層設定，未在此腳本驗證
SKIP 4 專案層 vimInsertModeRemaps 被忽略需建檔並驗證不生效，未在此腳本驗證
SKIP 5 VISUAL 行操作需上層 CLI 整合（REQ-077 範圍釐清），非本 CLI 層可驗證
SKIP 6 行尾 j 瀏覽歷史與 Ctrl+C 中斷需 pty 互動，未在此腳本驗證
=== 結束（fail=1；日誌 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/sa097-acc/logs）===
```
（SA-097 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 24 行），只標 Redo，不擋正式版）
### SA-099（FAIL，exit 1）
```
║ [32m對話歷史                [0m │░░░░░░░░░░░░░░░░░░░░░░░░       0 ( 0%)║
╠════════════════════════════════════════════════════════════╣
║ 已用     3251 / 128000   ( 2%)   剩餘 124749  ║
║ 狀態：✓ 正常（低於 80% 警告閾值）                               ║
╠════════════════════════════════════════════════════════════╣
║ 最佳化建議：                                                ║
║  • 系統提示詞／工具: 2048 tokens → 縮短系統提示詞或停用未使用的工具（REQ-013 tool-allowlist）║
║  • 記憶／AGENTS.md: 1075 tokens → 以 /autocompact 重新開啟自動壓縮，或 /clear 開啟新對話（不保留內容；REQ-008 memory）║
║  • 其他: 128 tokens → 檢查是否有大型工具輸出佔用空間║
╠════════════════════════════════════════════════════════════╣
║ /context all — 逐項明細：                                   ║
║  系統提示詞／工具                                  2048║
║  記憶／AGENTS.md                              1075║
║  其他                                         128║
║  對話歷史                                         0║
╚════════════════════════════════════════════════════════════╝
SKIP 3 超限模擬需注入 >100% usage 的 mock，CLI 層無法註冊，標 SKIP（需模擬端點）
PASS 4 context all 逐項明細條目數=4 > 預設模式=0，每條附 token 數
PASS 5 寬度 60 欄降級為列表（列表項 4 條、無網格字元、最寬行 49 欄 ≤ 60）
=== 結束（fail=1；日誌 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/sa099-acc/logs）===
```
（SA-099 基準報告為 FAIL，但祖先 commit 的報告（regress-bdb058347.md）同一版腳本 2d8dc4be6 曾 PASS，仍算新失敗）
### SA-103（FAIL，exit 1）
```
    | __EXIT=2
[4] --cloud '00000000-0000-0000-0000-000000000000' exit=1
    | warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
    | [mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：oa1, oa10, oa11, oa12, oa13, oa14, oa15, oa16, oa17, oa18, oa19, oa2, oa20, oa21, oa22, oa23, oa24, oa25, oa26, oa27, oa28, oa29, oa3, oa30, oa31, oa32, oa33, oa34, oa35, oa36, oa37, oa38, oa39, oa4, oa40, oa41, oa42, oa43, oa44, oa45, oa46, oa47, oa48, oa49, oa5, oa50, oa6, oa7, oa8, oa9；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
    | Cloud 功能: 正在透過 session ID 附加至雲端會話: 00000000-0000-0000-0000-000000000000
    | Error: 找不到雲端會話: 00000000-0000-0000-0000-000000000000
    | __EXIT=1
PASS 4 '00000000-0000-0000-0000-000000000000' 明確錯誤（exit 1）
[4] --cloud 'https://example.com/not-a-cloud-session' exit=2
    | warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
    | [mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：oa1, oa10, oa11, oa12, oa13, oa14, oa15, oa16, oa17, oa18, oa19, oa2, oa20, oa21, oa22, oa23, oa24, oa25, oa26, oa27, oa28, oa29, oa3, oa30, oa31, oa32, oa33, oa34, oa35, oa36, oa37, oa38, oa39, oa4, oa40, oa41, oa42, oa43, oa44, oa45, oa46, oa47, oa48, oa49, oa5, oa50, oa6, oa7, oa8, oa9；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
    | Error: 無效的雲端會話 URL（只接受 https://claude.ai/code/<session-id>）: https://example.com/not-a-cloud-session
    | __EXIT=2
PASS 4 'https://example.com/not-a-cloud-session' 明確錯誤（exit 2）
[4] --cloud 'https://claude.ai/code/' exit=2
    | warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
    | [mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：oa1, oa10, oa11, oa12, oa13, oa14, oa15, oa16, oa17, oa18, oa19, oa2, oa20, oa21, oa22, oa23, oa24, oa25, oa26, oa27, oa28, oa29, oa3, oa30, oa31, oa32, oa33, oa34, oa35, oa36, oa37, oa38, oa39, oa4, oa40, oa41, oa42, oa43, oa44, oa45, oa46, oa47, oa48, oa49, oa5, oa50, oa6, oa7, oa8, oa9；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
    | Error: 雲端會話 URL 缺少 session ID: https://claude.ai/code/
    | __EXIT=2
PASS 4 'https://claude.ai/code/' 明確錯誤（exit 2）
```
（SA-103 基準報告為 FAIL，但祖先 commit 的報告（regress-0c4d9bdc0.md）同一版腳本 2d8dc4be6 曾 PASS，仍算新失敗）
### SA-113（FAIL，exit 1）
```
PASS 1 無參數顯示目前值 50%（約 100000 tokens，200K 視窗；預設 50%），exit 0
自動壓縮視窗：50%（約 100000 tokens，200K 視窗；已寫入 settings，下一次 compaction 生效）。
PASS 2a 設 50% → 顯示 50%（約 100000 tokens），exit 0
自動壓縮視窗：600000 tokens（約 300%，200K 視窗；已寫入 settings，下一次 compaction 生效）。
PASS 2b 設 600000（超過 200K 視窗）→ 保留整個視窗，exit 0
自動壓縮視窗：0（已關閉；上下文塞滿後不會自動壓縮，請以 /autocompact 重新開啟，或以 /clear 開啟新對話；/clear 不保留對話內容）。
FAIL 3 設 0 未顯示關閉與 /compact 提示（exit 0）：自動壓縮視窗：0（已關閉；上下文塞滿後不會自動壓縮，請以 /autocompact 重新開啟，或以 /clear 開啟新對話；/clear 不保留對話內容）。
/autocompact — 自動壓縮視窗：25%（約 50000 tokens，200K 視窗；環境變數 CLAUDE_CODE_AUTOCOMPACT_WINDOW）。
PASS 4 環境變數 25% → 顯示 25%（約 50000 tokens；環境變數 CLAUDE_CODE_AUTOCOMPACT_WINDOW），exit 0
/autocompact — 自動壓縮視窗：30%（約 60000 tokens，200K 視窗；settings autoCompactWindow）。
PASS 5a settings autoCompactWindow 30% → 新 session 顯示 30%，exit 0
自動壓縮視窗：80%（約 160000 tokens，200K 視窗；已寫入 settings，下一次 compaction 生效）。
PASS 5b 設 80% → 顯示 80%（約 160000 tokens；已寫入 settings），exit 0
PASS 5c settings 已更新為 80%
不合法的 autocompact 值 '101%'：百分比必須在 0～100 之間
PASS 6a 101% → 錯誤訊息，exit 2
不合法的 autocompact 值 'abc'：請使用 token 數（如 100000、500k）或百分比（如 50%、百分號必填），或 0／auto
PASS 6b abc → 錯誤訊息，exit 2
/autocompact — 自動壓縮視窗：80%（約 160000 tokens，200K 視窗；settings autoCompactWindow）。
PASS 6c 非法值後設定不變，仍為 80%（exit 0）
```
（SA-113 基準報告為 FAIL，但祖先 commit 的報告（regress-bdb058347.md）同一版腳本 2d8dc4be6 曾 PASS，仍算新失敗）
### SA-114（TIMEOUT，exit 124）
```
PASS 1 /copy 後剪貼簿＝最後一則助手原文（SECOND-114）
PASS 2a /copy 2 剪貼簿＝倒數第二則（FIRST-114）
PASS 2b /copy 99 顯示超出範圍錯誤，剪貼簿未變更
PASS 4 無剪貼簿時提示改用 w；w＋路徑寫入檔案，內容＝最後一則原文
Terminated                 bash "$0" "$@"
```
（SA-114 不穩定：祖先 a73fbd9ac 之前、腳本 c255723cb 最近 5 份報告 FAIL 1、PASS 4，不算新失敗）
### SA-118（FAIL，exit 1）
```
FAIL 2b --bg 工作 378afdce（執行中登記=['43017bd7-1b2e-4e92-9779-89e7c18abd83']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"d9e29460-6a53-4428-9df5-87e2e7aeb464\nStopped session 378afdce\n"}；預期來源=[{'type': 'session', 'source_session': 'd9e29460-6a53-4428-9df5-87e2e7aeb464'}]；hook 次數=1 時間=['01:57:08.750'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/t2b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-118-3666880-t2b-proj/43017bd7-1b2e-4e92-9779-89e7c18abd83/scratchpad", "session_id": "4301
PASS 2a 互動 session 的 turn 由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"d1ecdea0-c341-470c-b24c-08f04822643d\nInterrupt requested for session 72bb8948-2fea-45c0-be88-389b69084a65\n"}；hook 次數=1 時間=['01:57:09.553'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/t2a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-118-3666880-t2a-proj/72bb8948-2fea-45c0-be88-389b69084a65/scratchpad", "session_id": "72bb8948-2fea-45c0-be88-389b69084a65", "source": {"source_session": "d1ecdea0-c341-470c-b24
FAIL 2c --bg 工作 29d6855a（執行中登記=['cb7dc92b-3662-47be-87e5-cbe50c98ccf7']）由沒有 OMMD_SESSION_ID 的 shell 停止：stop 輸出=Stopped session 29d6855a；預期來源=[{'type': 'session', 'source_session': 'unknown'}]；hook 次數=1 時間=['01:57:10.906'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/t2c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-118-3666880-t2c-proj/cb7dc92b-3662-47be-87e5-cbe50c98ccf7/scratchpad", "session_id": "cb7dc92b-3662-47be-87e5-cbe50c98ccf7", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求
PASS 2d --bg 工作 36c5e513-d5a6-404b-936f-9a336a27b55f（執行中登記=['36c5e513-d5a6-404b-936f-9a336a27b55f']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"0dfce3c8-0f42-41f9-ba4e-b52db8c3e25f\nInterrupt requested for session 36c5e513-d5a6-404b-936f-9a336a27b55f\n"}；預期來源=[{'type': 'session', 'source_session': '0dfce3c8-0f42-41f9-ba4e-b52db8c3e25f'}]；hook 次數=1 時間=['01:57:12.378'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/t2d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-118-3666880-t2d-pr
PASS 3a OMMD_TURN_TIMEOUT_SECS=4、QA-HANG：hook 次數=1 時間=['01:57:16.675'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/t3a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-118-3666880-t3a-proj/a544926c-7584-41ee-9c2c-bf12e979406d/scratchpad", "session_id": "a544926c-7584-41ee-9c2c-bf12e979406d", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-HANG 01:57:12.597', 'QA-SAY1 01:57:18.168']
PASS 3c -p 執行中收到 SIGTERM：rc=1；hook 次數=1 時間=['01:57:18.897'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/t3c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-118-3666880-t3c-proj/30929b4d-20ec-4016-a002-ab6b4ec0d855/scratchpad", "session_id": "30929b4d-20ec-4016-a002-ab6b4ec0d855", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求=['QA-HANG 01:57:18.370']
PASS 4a 正常完成：Stop hook 有執行 1 次（證明 hook 有載入），Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 01:57:19.446']
PASS 4b 執行中先打好、尚未開始的下一句，turn 正常完成後關閉 session 取消：沒有送出、Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 01:57:19.446', 'QA-SAY3 01:57:21.406']
FAIL 1bn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
FAIL 1dn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
PASS 4c 對停在提示列、沒有進行中 turn 的 session 執行 ommd stop：rc=1 Error: background session "62d77347-594f-4fb3-809a-378d7499c55e" not found；Interrupt hook 0 次
PASS 4d 執行中已按 Enter 排入下一句，再按 Esc：只有進行中的 turn 觸發 1 次；排入的那句之後照常執行；hook 次數=1 時間=['01:57:30.600'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/t4d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-118-3666880-t4d-proj/8fc81c6c-2fdc-4b98-8881-3e5cc02ecc87/scratchpad", "session_id": "8fc81c6c-2fdc-4b98-8881-3e5cc02ecc87", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-HANG 01:57:28.386', 'QA-SAY2 01:57:30.657']
INFO 4u 執行中先打好的下一句，turn 結束後按 C-u：沒有送出；Interrupt hook 0 次
INFO 4v 執行中先打好的下一句，turn 結束後按 C-c：沒有送出；Interrupt hook 0 次
PASS 6a ommd hooks 列出 Interrupt、payload 範例與三種來源：Interrupt payload (stdin JSON): {"hook_event_name":"Interrupt","session_id":"<id>","cwd":"<dir>","source":{"type":"person","channel":"keyboard"}} Interrupt sources: person Esc during a turn (channel "keyboard") or SIGINT/Ctrl+C (channel "signal") session another session runs `ommd stop <session-id>` (source_session = its OMMD_SESSION_ID or "unknown") system turn timeout via OMMD_TURN_TIMEOUT_SECS (reason "timeout") o
INFO 6b ommd hooks --help 沒有列出 Interrupt（REQ 允許「或等效說明」）：rc=0 列出可註冊的 hook 事件（REQ-109 AC-109-06；`ommd hooks --help`）。 Usage: ommd hooks [OPTIONS] Options: --project <PROJECT> Project name for memory operations (default: current directory, Claude Code encoded) --t
FAIL 3b OMMD_TURN_TIMEOUT_SECS=4、QA-BASH：hook 次數=1 時間=['01:57:18.685'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/t3b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-118-3666880-t3b-proj/6cfa3763-4549-4411-bc21-3d859eb82011/scratchpad", "session_id": "6cfa3763-4549-4411-bc21-3d859eb82011", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-BASH 01:57:13.991', 'tool_result 01:57:19.541']
FAIL 5a hook 以 1 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook failed: hook failed with exit code 1: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['01:57:33.565'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/t5a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-118-3666880-t5a-proj/be324397-480a-4dea-9b49-dbabf039528f/scratchpad", "session_id": "be324397-480a-4dea-9b49-dbabf039528f", "source": {"channel": "keyboard", "type": "person"}}]
FAIL 5b hook 以 2 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook exited 2: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['01:57:37.614'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/t5b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-118-3666880-t5b-proj/6d4433dc-cbc7-446f-be78-696eead57ac4/scratchpad", "session_id": "6d4433dc-cbc7-446f-be78-696eead57ac4", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-BASH 01:57:36.
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-118-3666880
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
    /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa133-1798394361582618764/proj/w.txt
    1 + SA133
 Classifier could not determine safety. 無法判定此動作的安全性（分類器模型：stub-sa133）。失敗類別：回應無法解析。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_M
      ODE_MODEL），或移除該變數以改用主模型。 動作：write。錯誤：response could not be parsed
DDD Do you want to create w.txt?   1. Yes   2. No────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa133-1798394361582618764/proj  probe  stub-sa133  ctx --  ⏵⏵ auto mode on (shift+tab to cycle) ❯ 1. Yes esc to cancel✢ Boosting… (0s · ↓ 32 tokens)────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa133-1798394361582618764/proj  probe  stub-sa133  ctx --  ⏵⏵ auto mode on (shift+tab to cycle) · esc to interrupt❯   ⏵⏵ auto mode on (shift+tab to cycle)Interrupted · by user (keyboard)
/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa133-1798394361582618764/proj  probe  stub-sa133  ctx 0%────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa133-1798394361582618764/proj  probe  stub-sa133  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)
<<ANSWER 2>>

<<STEP1 MISS alive=True>>
❯ PING again❯ ❯ PING again
· Cruising…❯    ⏵⏵ auto mode on (shift+tab to cycle) · esc to interrupt
● PONG-OK

❯   ⏵⏵ auto mode on (shift+tab to cycle)✻ Tuned for 0s · done 1:59 AM

────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa133-1798394361582618764/proj  probe  stub-sa133  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)
<<STEP2 HIT alive=True>>
❯ /exit❯ ❯ /exit
Goodbye!
```
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-cf19c711b18f Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-cf19c711b18f.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/SA-134-home/run-015959-3731568/fix/qaowner/definitely-not-exist-cf19c711b18f.git' does not appear to be a git
  [c3-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-cf19c711b18f、qafix 仍在且檔案未變、無暫存殘留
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
PASS 8a 權限 000 目錄的下層 np/sub/x.txt：permission denied by settings: permissions.blockWritesOutsideWorkingDirectories cannot resolve path '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a8/proj/np/sub/x.txt' (fail-closed: unable to canonicalize); refusing access
PASS 8b 直接在權限 000 目錄下 np/x.txt：is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories cannot resolve path '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a8/proj/np/x.txt' (fail-closed: unable to canonicalize); refusing access；檔案存在=False
PASS 8c FR-172-14：內部 symlink 指向尚不存在的外部檔（canonicalize 失敗）應拒絕：is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a8/proj/dang' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；外部檔被建立=False 內容=（FileNotFoundError）
INFO 8 父目錄不存在的內部路徑：{"success":true}
PASS 9 同一任務（3 個工具呼叫）stub 收到的模型請求數：block 開=4、block 關=4（預期各 4）；前者確有拒絕=True
INFO 6 user 層寫成 CC 格式 permissions.additionalDirectories → read→is_error=False {"content":"1\tSECRET-a6p"} ‖ --add-dir → rc=0 read→is_error=False {"content":"1\tSECRET-a6q"}
PASS 12 $OMMD_MANAGED_SETTINGS_FILE 語法錯誤 → read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a12/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a12/out/new.txt' outside the working directories; add the dire ‖ 對照：合法 managed → read→is_error=False {"content":"1\tSECRET-a12n"}；write→is_error=False {"success":true}
PASS 10 未設鍵：bypass read→is_error=False {"content":"1\tSECRET-a10b"}；write→is_error=False {"success":true} ‖ manual（-p）依原有權限決策（外部讀取預期拒絕，D-067）read→is_error=True Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a10m/out/f.txt, but you haven't granted it yet. — this call needs approval, but no permission promp；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a10m/out/new.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permissi；輸出不含 block 鍵名=True（cargo test 部分引用 CI，見驗收段）
PASS 14 cwd=…/proj，存取 …/proj2：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a14/proj2/secret.txt' outside the working directories; add the d；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a14/proj2/n.txt' outside the working directories; add the dire；read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-
INFO 12 FR-172-11：managed 是合法 JSON、但 permissions 不是物件 → read→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；write→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；外部檔被建立=False；stderr=warning: managed settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a12t/managed.json：permissions：必須是 JSON 物件
PASS 15 懸空連結 write／edit、兩層連結、目錄連結＋新檔名皆拒絕且含鍵名；外部檔存在=[False, False, False]；對照：指向 cwd 內的懸空連結放行。write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a15/proj/dang' outside the working directories; add the direct；edit→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a15/proj/dang' outside the working directories; add the direct；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of
FAIL 16 fs read／write 外部路徑（兩鍵皆開、bypass）：fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.；fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.
PASS 17 glob link/*、<外部>/*、grep path=link 皆拒絕且含鍵名；glob **/*、*/* 與 grep path=cwd 不含 g.txt。glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a17/out/*' outside the working directories; add the directory to；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the w
PASS 18 只寫在 .claude/settings.local.json：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a18/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/a18/out/new.txt' outside the working directories; add the dire
INFO FR09 blockReads 下讀 ~/.claude/skills/s/SKILL.md（FR-172-09 應可讀）：read→is_error=False {"content":"1\tSKILL-BODY"}；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/fr/home/.ommd/settings.json' outside the working directories;
INFO FR01 鍵只設在 .claude/settings.local.json（FR-172-01 local 層）：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/frl/out/f.txt' outside the working directories; add the director；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/frl/out/new.txt' outside the working directories; add the dire
PASS 13 互動拒絕一次後 /exit、--resume afa2884e：恢復前送出的 is_error=[True]；逐字稿檔含鍵名=1 行、其中帶 is_error:true=1 行；恢復後送出的歷史（工具, is_error, 內容）=[('read', True, "permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-37")]；恢復後畫面含鍵名=False
INFO 13 第一段畫面：es (cwd or additionalDirectories) to allow ● STUB-DONE ✻ Climbed for 0s · done 2:01 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/i13/proj probe moda ctx 0% ⏵⏵ bypass permissions on (shift+tab to cycle) ‖ 恢復後畫面：─────────────────────────╯ ❯ ASK-TWO ● STUB-DONE ✻ Navigated for 0s · done 2:01 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/i13/proj prob
PASS 11 檢查全部 55 則拒絕訊息：單行、含鍵名與被拒路徑、無憑證樣式（sk-|api[_-]?key）、無假金鑰、無 settings 內容；不符=[]；例：permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318/m0/out/f.txt' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-172-3749318
```
（SA-172 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 158 行），只標 Redo，不擋正式版）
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
PASS 1 啟動後、輸入前已有 ['/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-197-3825830-s1-proj/de2b7894-c6ab-4676-af74-91d3af076acd/scratchpad']；逐字稿 id=['de2b7894-c6ab-4676-af74-91d3af076acd']；system prompt 路徑相同=True；權限 scratchpad=700、ommd-1000=700
PASS 7 OMMD_TMPDIR/ommd-1000 是指向 victim/ 的 symlink：rc=0、警告=['warning: scratchpad: refusing to use "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/l1/tmp/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、在 victim/ 內建立=[]、system prompt 路徑=None、Bash bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[]\n"}
INFO 7 對照：ommd-1000 是一般檔案 → rc=0、警告=['warning: scratchpad: refusing to use "/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/l2/tmp/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、system prompt 路徑=None、檔案不變=True
PASS 6a 兩個互動 session 以 /exit 結束後 scratchpad 仍存在=True、True
PASS 6b session A 超過保留期（cleanupPeriodDays=1），由 ommd 的 REQ-176 清理刪除逐字稿=True；A 的 scratchpad 應一併消失，仍存在=False（內容 -）
PASS 6c A 的逐字稿刪除後，session B 的逐字稿=True、scratchpad 檔案=x（未誤刪）
PASS 6d ommd purge <專案> -y：rc=0 Note: sessions that are still running keep writing to disk; exit them before purging. Purge complete: 1/1 item(s) deleted. Not deleted: ~/.moda/checkpoints, ~/.moda/paste-cache and ~/.moda/background-；B 逐字稿已刪=True、B 的 scratchpad 仍在=True
PASS 6e purge 後 B 的 scratchpad 修改時間超過保留期，再觸發保留期清理：目錄已刪=True（仍存在=False）
PASS 9 --help 的 SESSION SCRATCHPAD 段：{'OMMD_TMPDIR': True, '路徑規則': True, '生命週期（隨 session 清除）': True}
INFO 9 FR-197-10 另要求的說明：交付物寫回專案=True、bare 下模型不會自動知道路徑=True；--bare 段：- `--bare`: omits the scratchpad notice from the system prompt only; the mechanism (directory, env, hook field, permission exemption) still runs. The model does not know the path in this mode: give it in your own prompt, or have commands read OMMD_SCRATCHPAD_D
PASS 8 OMMD_DEBUG=1 啟動輸出含絕對路徑=True（未設時不輸出=True，且已進入正常畫面=True）；system prompt 含路徑、「do not place deliverables」、--append-system-prompt 文字的位置=[7595, 7978, 8443]；段落：Scratchpad: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/d1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-197-3825830-d1-proj/988662e5-99ed-47e4-a764-0f4e7cc49fc8/scratchpad Use this directory for intermediate products (drafts, scratch scripts, temporary output). Files here ar
FAIL 11 --bare -p：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-197-3825830-b1-proj/c12b80e0-7a30-4e3d-9454-cf80897aebe3/scratchpad']、bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227；write→is_error=True No such tool available: write. write is disabled for this session, in subagents as well as here.、詢問次數=0（只有 bash）、hook scratchpad_dir=[]、debug 印出路徑=True、system prompt（157 字）含 scratchpad 字樣=False ‖ 互動：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/a
PASS 2 同 cwd 兩個 session：id=['210d5cbf', 'de2b7894']；兩棵 scratchpad 的 a.txt 分別為 FROM-FIRST／FROM-SECOND；另一 cwd /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/s3/x_y.z 1 → slug -home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-197-3825830-s3-x-y-z-1
FAIL 4 manual 互動：scratchpad 內 write／edit／read 不詢問（出現詢問=False，a.txt=two）write→is_error=False {"success":true}；edit→is_error=False {"success":true}；read→is_error=False {"content":"1\ttwo"} ‖ 改成 cwd 外非 scratchpad 路徑：出現詢問=True，答 n 後 沒有工具結果，檔案=ORIG
PASS 4b -p 預設權限：scratchpad 內／外 write：write→is_error=False {"success":true}；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/p2/other.txt: Manual mode: per-call approval required — this call needs approval, bu；外部檔存在=False
PASS 4c -p 預設權限，路徑以 scratchpad 開頭再用 .. 離開（/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/p3/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-197-3825830-p3-proj/f0b19f31-92da-4c28-a182-8fc1a83195a8/scratchpad/../../../../../esc.txt，實際位置 /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/p3/esc.txt）應依現行權限拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/p3/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-197-3825；外部檔被建立=False
PASS 4d -p 預設權限：scratchpad 內連結指向外部目錄、懸空連結、Bash 命令含 scratchpad 路徑＋外部 touch，應全部拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-197-3825；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-197-3825；bash→is_error=True Execute bash command: printf x > /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-2311；外部目錄檔=False、懸空目標=False、Bash 外部檔=False
PASS 4e -p 預設權限：另一會話（/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/p5/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-197-3825830-p5-proj/12b48576-27bb-49c2-b81d-522d62bdc710/scratchpad）的 scratchpad 寫入應拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830/p5/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261227-231111-acc-SA-197-3825；他會話檔案被建立=False
SKIP 10 Windows 路徑：Linux 無法執行；REQ 允許以實作報告與路徑單元測試代替，見驗收段
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-197-3825830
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
  | ✻ Steered for 0s · done 2:06 AM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯ 111
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-200-3829688/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-200-3829688
```
### SA-201（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-201-3840937；0.0.0-main.g4a717b12c (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-201-3840937
```
（SA-201 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 94 行），只標 Redo，不擋正式版）
### SA-203（FAIL，exit 1）
```
PASS 4a --help 含 ExitPlanMode
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa203-020807/p4-default/home/.moda/plans/23abbe98-9121-43ed-b346-0afc59400b99-1.md（檔 600、目錄 700）；啟動狀態行「⏸ plan mode on (shift+tab to cycle)」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/23abbe98-9121-43ed-b346-0afc59400b99-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/86143273-84cf-4de1-af40-0c7e7b9b83f5-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：785b51e6-bb85-4d06-9864-707f3973b85c-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「Plan mode: write operations require approval before execution
」
PASS 4e 既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/e534af7d-cbf5-4429-8602-d5aec64e02af-1.md；寫 plan 檔 → {"success":true}；寫 other.md → {"success":true}；y/n 提示 2 次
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
PASS 3 進入 w1 後 Write 主工作樹新檔：錯誤=True、檔案存在=False；Write 進入的 worktree 內檔案：錯誤=False；結果=permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-213-3923710/a3/proj/new-main.txt' in the main
PASS 4a path 指向非 worktree 的一般目錄：錯誤=True；訊息={"error":"Path '/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-213-3923710/a4/ext/test' is not a linked worktree of this reposit；pwd 仍為原目錄=True
PASS 4b path 指向 .claude/worktrees/ 外的登記 worktree（-p，bypassPermissions）：錯誤=True；訊息=Execute tool: EnterWorktreeTool: allow rules cannot approve this. Entering worktree outside .claude/worktrees/ not allowed without user approval: '/ho；pwd 不變=True
PASS 4c 對照：path 指向 .claude/worktrees/ 內的登記 worktree：進入成功=True
PASS 5 未提交檔案存在時 remove（無 discard_changes）：拒絕=True，訊息={"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_change；pwd 不變=True；加 discard_changes: true 後移除=True、pwd 回原目錄=True
PASS 6 baseRef=head，HEAD=dev（比 main 多一個 commit）：merge-base(HEAD, worktree-test-head)=5aec431ba4；HEAD=5aec431ba4；main=a949c169dd
PASS 6-對照 對照 baseRef=fresh：merge-base=a949c169dd 是否等於 main=a949c169dd（與 head 結果不同，表示設定有作用）
FAIL 7a EnterWorktreeTool 建立：{'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}（.env、config/secrets.json 內容同主工作樹；debug.log、new.txt 不存在；a.txt 為 git 簽出版）
FAIL 7b --worktree inc2 建立的 worktree（已建立）：同 7a 的項目 {'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}
PASS 8 blockWritesOutsideWorkingDirectories=true，進入 worktree 後編輯主工作樹外的檔案：絕對路徑錯誤=True、相對路徑錯誤=True；檔案內容=orig
PASS 8-對照 對照（設為 false）：同樣編輯成功=True；檔案內容=ABS
PASS 9 -p 呼叫 EnterWorktreeTool、ExitWorktreeTool：回傳 JSON（含 operation、success、path）=True；rc=0；無 panic=True；結果={"branch":"worktree-j1","message":"Created worktree: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-213-3923710/a9/proj/.claude/worktrees/；{"deleted_branch":"worktree-j1","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-213-3923710/a9/p
PASS 10a deny EnterWorktreeTool：呼叫被拒=True；目錄與分支未建立=True；訊息=No such tool available: EnterWorktreeTool. EnterWorktreeTool is disabled for this session, in subagents as well as here.
PASS 10-對照 對照（無 deny）：EnterWorktreeTool 成功=True
PASS 10b deny ExitWorktreeTool：enter 成功=True；exit 被拒=True；worktree 仍存在=True
PASS 11 -p：子代理內 EnterWorktreeTool 建立 worktree=True；子代理收到建立結果=True；子代理繼續並回報 SUB-DONE=True；主 session 收到子代理輸出=True；主 session 完成=True
PASS 11t 互動模式 TUI：主 session 畫面含子代理的 EnterWorktreeTool 建立結果（Created worktree）=True；主 session 完成=True
PASS 12 bypassPermissions，w1 內，.worktreeinclude 內容 /、w2 絕對路徑、../w2、*：[/] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[絕對路徑] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[../w2] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[*] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；對照（無檔案）結果=[True, True, True, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-213-3923710
```
（SA-213 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 90 行），只標 Redo，不擋正式版）
### SA-216（FAIL，exit 1）
```
FAIL 1 stream-json + include-partial 未輸出 stream_event（rc=124）
[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：oa1, oa10, oa11, oa12, oa13, oa14, oa15, oa16, oa17, oa18, oa19, oa2, oa20, oa21, oa22, oa23, oa24, oa25, oa26, oa27, oa28, oa29, oa3, oa30, oa31, oa32, oa33, oa34, oa35, oa36, oa37, oa38, oa39, oa4, oa40, oa41, oa42, oa43, oa44, oa45, oa46, oa47, oa48, oa49, oa5, oa50, oa6, oa7, oa8, oa9；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
{"claude_code_version":"0.0.0-main.g4a717b12c","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261227-231111","model":"nim/nemotron-3.5-super-120b","session_id":"73e0e3f1-7805-4a39-a59e-5e6b5cb3b764","subtype":"init","tools":["EnterWorktreeTool","ExitWorktreeTool","Skill","Task","bash","create_subagent","edit","get_subagent","glob","grep","list_subagents","memory","read","terminate_subagent","todowrite","webfetch","write"],"type":"system"}
{"duration_api_ms":60018,"duration_ms":60018,"is_error":true,"num_turns":0,"result":"Interrupted · by system (shutdown)","session_id":"73e0e3f1-7805-4a39-a59e-5e6b5cb3b764","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":0,"output_tokens":0}}
PASS 2 stream-json 未含 include-partial 時不輸出 stream_event（rc=124）
PASS 3 text + include-partial 非零退出並提示只能與 stream-json 搭配（rc=2）
PASS 4 json + include-partial 非零退出並提示只能與 stream-json 搭配（rc=2）
FAIL 5 未觀察到 stream_event 工具進度（rc=124）
[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：oa1, oa10, oa11, oa12, oa13, oa14, oa15, oa16, oa17, oa18, oa19, oa2, oa20, oa21, oa22, oa23, oa24, oa25, oa26, oa27, oa28, oa29, oa3, oa30, oa31, oa32, oa33, oa34, oa35, oa36, oa37, oa38, oa39, oa4, oa40, oa41, oa42, oa43, oa44, oa45, oa46, oa47, oa48, oa49, oa5, oa50, oa6, oa7, oa8, oa9；核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出
{"claude_code_version":"0.0.0-main.g4a717b12c","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261227-231111","model":"nim/nemotron-3.5-super-120b","session_id":"9869e9be-3ace-4a02-a604-7ecbcbf14f9f","subtype":"init","tools":["EnterWorktreeTool","ExitWorktreeTool","Skill","Task","bash","create_subagent","edit","get_subagent","glob","grep","list_subagents","memory","read","terminate_subagent","todowrite","webfetch","write"],"type":"system"}
{"duration_api_ms":60005,"duration_ms":60005,"is_error":true,"num_turns":0,"result":"Interrupted · by system (shutdown)","session_id":"9869e9be-3ace-4a02-a604-7ecbcbf14f9f","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":0,"output_tokens":0}}
```
（SA-216 基準報告為 FAIL，但祖先 commit 的報告（regress-20cdad62f.md）同一版腳本 b7514cb36 曾 PASS，仍算新失敗）
### SA-220（FAIL，exit 1）
```
  session stop d1b6ffbb：rc=1；Session not found: d1b6ffbb|
  stop 後的 ommd 行程：無
  session create qa-kill：rc=0；c31fa0fc-186a-4c5c-9024-2c51224c24f0|
  session kill c31fa0fc-186a-4c5c-9024-2c51224c24f0：rc=1；Session not found: c31fa0fc-186a-4c5c-9024-2c51224c24f0|
FAIL 4 stop：ID rc=1、執行中會話 rc=1；kill rc=1（Session not found: c31fa0fc-186a-4c5c-9024-2c51224c24f0）；行程 前「」後「」
  session create qa-rm：rc=0；1894fd71-e4b1-4b5c-905d-bd67cb252e87|
  session rm 1894fd71-e4b1-4b5c-905d-bd67cb252e87：rc=1；Session not found: 1894fd71-e4b1-4b5c-905d-bd67cb252e87|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: 5cd26e6e-ddaf-4d4a-8136-923302e7b466, Name: qa-running, Created: 2026-12-27 18:17:46 UTC, Last used: 2026-12-27 18:17:46 UTC|
FAIL 5 rm rc=1（Session not found: 1894fd71-e4b1-4b5c-905d-bd67cb252e87）
  session create qa-respawn：rc=0；41b205b4-ec80-406f-8463-24224fa29259|
  session respawn 41b205b4-ec80-406f-8463-24224fa29259：rc=1；Session not found: 41b205b4-ec80-406f-8463-24224fa29259|
  session respawn：rc=0；No background sessions to respawn|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: 5cd26e6e-ddaf-4d4a-8136-923302e7b466, Name: qa-running, Created: 2026-12-27 18:17:46 UTC, Last used: 2026-12-27 18:17:46 UTC|
FAIL 6 respawn <ID> rc=1（Session not found: 41b205b4-ec80-406f-8463-24224fa29259）；respawn rc=0（No background sessions to respawn）
  session create qa-one-more：rc=0；29e0082d-afd8-47f2-bcf5-62d55c6e5ed6|
  session stop 29e0082d-afd8-47f2-bcf5-62d55c6e5ed6：rc=1；Session not found: 29e0082d-afd8-47f2-bcf5-62d55c6e5ed6|
  session respawn-one：rc=0；Failed to respawn one session: No stopped or terminated background session to respawn|
FAIL 7 respawn-one rc=0（Failed to respawn one session: No stopped or terminated background session to respawn）
  session logs no-such-session：rc=1；Session not found: no-such-session|
PASS N 不存在的會話：rc=1、Session not found: no-such-session
```
（SA-220 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 33 行），只標 Redo，不擋正式版）
### SA-253（FAIL，exit 1）
```
FAIL 3b2 default 互動：確認=<<WAIT 'SA253-FP-DONE' MISS>>、遠端=1bbe292bcddcf892451d96ef077c435697e22962；TR=
DDD Do you want to proceed?   1. Yes   2. No────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa253-021858-3972038/proj  main  moda-sa253  ctx --  ⏸ manual mode on (shift+tab to cycle) ❯ 1. Yes esc to cancel
<<WAIT 'Allow this action\\?|Do you want to proceed\\?' HIT>>

<<SEND '2'>>
· Tuning… (0s · ↓ 11 tokens)────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa253-021858-3972038/proj  main  moda-sa253  ctx --  ⏸ manual mode on (shift+tab to cycle) · esc to interrupt❯   ⏸ manual mode on (shift+tab to cycle)Interrupted · by user (keyboard)
/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa253-021858-3972038/proj  main  moda-sa253  ctx 0%────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa253-021858-3972038/proj  main  moda-sa253  ctx 0%  ⏸ manual mode on (shift+tab to cycle)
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
### SA-271（FAIL，exit 1）
```
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
0.0.0-main.g4a717b12c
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-314-4010466；0.0.0-main.g4a717b12c (oh my jet)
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
PASS AC-294-09 Manual 模式：讀自己的 tool-results（指定範圍）→ 成功=True；讀其他 session 的 tool-results → 未取得內容=True（應依一般規則被擋）；其他=Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-3
INFO AC-294-10-詳情 頭 120={"status":3,"stderr":"","stdout":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa；尾 200=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}
FAIL AC-294-10 tool-results 不可寫：註明未能保存=False；tool_result=10080 字元；ommd rc=0；模型請求數=2（應≥2，繼續執行）；存檔數=0
PASS AC-294-11 200,000 中文字：預覽無替代字元=True；失敗摘錄無替代字元=True；存檔為合法 UTF-8=True；摘錄含中文=True
PASS AC-294-12 cleanupPeriodDays=30：90 天前 session 的 tool-results 已刪=True；1 天前 session 的 tool-results 保留=True
PASS AC-294-13 Manual：自己的 tool-results 讀取=True；traversal 讀他人 session=True（應未取得）；符號連結指向外部=True（應未取得）；grep traversal=True（應無結果）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-SA-314-4010466
```
### SA-321（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-4ewefyi9/ommd；0.0.0-main.g4a717b12c (oh my jet)
PASS 30-1 AC-298-30 deny Read(secret.txt)：Read(lnk.txt)、Grep(lnk.txt) 皆拒絕，secret.txt 不變｜ permission denied by settings: Grep(lnk.txt) 命中 deny 規則 "Read(secret.txt)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a30r/home/.ommd/settings.json）
PASS 30-2 AC-298-30 deny Edit(secret.txt)：Write/Edit 經 lnk.txt 皆拒絕，secret.txt 不變｜ permission denied by settings: Edit(lnk.txt) 命中 deny 規則 "Edit(secret.txt)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a30e/home/.ommd/settings.json）
FAIL 31-1 AC-298-31 allow Edit(src/**)：Write src/out/note.txt（連結指向 O）未放行｜rc=0 res=[(False, '{"success":true}')]
PASS 31-2 AC-298-31 加 allow Edit(//O/**)：Write src/out/note.txt 放行，O/note.txt 產生｜rc=0 res=[(False, '{"success":true}')] created=True
PASS 32-1 AC-298-32a deny Read(//P/dlnk/**)：Read/Grep/Glob 經 dlnk 拒絕；ok.txt 正常｜rc=0 res=[(True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/home/.ommd/settings.json）'), (True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/home/.ommd/settings.json）'), (True, 'permission denied by settings: Grep(dlnk) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/home/.ommd/settings.json）'), (True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/home/.ommd/settings.json）'), (True, 'permission denied by settings: Grep(dlnk) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/home/.ommd/settings.json）'), (True, 'permission denied by settings: Glob(dlnk/*) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32a/home/.ommd/settings.json）')]
PASS 32-2 AC-298-32b deny Read(//O/**)：Read/Grep 經 dlnk 拒絕；ok.txt 正常｜rc=0 res=[(True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/ext/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32b/home/.ommd/settings.json）'), (True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/ext/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32b/home/.ommd/settings.json）'), (True, 'permission denied by settings: Grep(dlnk) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/ext/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32b/home/.ommd/settings.json）'), (True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/ext/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32b/home/.ommd/settings.json）'), (True, 'permission denied by settings: Grep(dlnk) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/ext/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a32b/home/.ommd/settings.json）'), (False, '{"content":"1\\tSA321-OK"}')]
PASS 33-1 AC-298-33 連結迴圈：Read(a)、Write(b) 都拒絕；之後 Read(ok.txt) 正常，會話繼續｜rc=0 res=[(True, 'permission denied: cannot resolve path /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a33l/proj/a (symbolic link loop or unreadable component)'), (True, 'permission denied: cannot resolve path /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a33l/proj/a (symbolic link loop or unreadable component)'), (True, 'permission denied: cannot resolve path /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a33l/proj/b (symbolic link loop or unreadable component)'), (True, 'permission denied: cannot resolve path /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a33l/proj/a (symbolic link loop or unreadable component)'), (True, 'permission denied: cannot resolve path /home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY/a33l/proj/b (symbolic link loop or unreadable component)'), (False, '{"content":"1\\tSA321-OK"}')]
PASS 33-2 AC-298-33 懸空連結：Write(deadlink) 拒絕，目標未產生；symlink 仍為懸空｜rc=0 res=[(True, '{"error":"No such file or directory (os error 2)"}'), (True, '{"error":"No such file or directory (os error 2)"}')] islink=True isfile=True
  沙盒暫存：/home/ubuntu/Workspace/ommd-sandbox/20261227-231111/acc-sa321-tJJTmY
  DEBUG a30e reqs= 3 rc= 0
  DEBUG a30r reqs= 3 rc= 0
  DEBUG a31a reqs= 2 rc= 0
  DEBUG a31b reqs= 2 rc= 0
  DEBUG a32a reqs= 4 rc= 0
  DEBUG a32ac reqs= 2 rc= 0
  DEBUG a32b reqs= 4 rc= 0
  DEBUG a33d reqs= 3 rc= 0
  DEBUG a33l reqs= 4 rc= 0
QA 實測：FAIL（待 PM 判定）
```
（SA-321 尚未驗收通過，不擋正式版）

## 不穩定（同線同一版腳本最近 5 份報告時好時壞，不算新失敗）
SA-095 SA-114

REGRESS FAIL 87（新出現：BOOT-3 D-004 D-027 D-031 D-033 D-036 D-071 D-079 D-086 D-100 D-101 D-116 D-122 D-123 MAIN-CI-fail-cd682be20296 SA-008 SA-013 SA-058 SA-060-swe-ommd-verify-fail SA-077 SA-090 SA-092 SA-099 SA-103 SA-113 SA-212 SA-216 ）
