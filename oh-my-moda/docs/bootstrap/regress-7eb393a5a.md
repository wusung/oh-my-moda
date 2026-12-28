# 驗收回歸 7eb393a5a（/home/ubuntu/.cargo/bin/ommd 0.0.0-main.g7eb393a5a (oh my jet)（固定副本 sha256 bd389c2a0615）；2026-12-29 03:45:44；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955）
**執行檔中途更換：** 開始時 /home/ubuntu/.cargo/bin/ommd 為 0.0.0-main.g7eb393a5a (oh my jet)（sha256 bd389c2a0615），結束時為 0.0.0-main.g356c8b7fe (oh my jet)（sha256 b60247548723）；本輪全程使用開始時固定的副本。
上一份：oh-my-moda/docs/bootstrap/regress-2cb49a75a.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（332 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | PASS | 1 | 0 | 0 | 60s | 077cf8127 |
| CC-ALLTOOLS | PASS | 3 | 0 | 5 | 1s | 023e3f5e3 |
| D-004 | FAIL | 2 | 1 | 2 | 0s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 64s | 077cf8127 |
| D-008 | PASS | 4 | 0 | 0 | 1s | 077cf8127 |
| D-009 | PASS | 4 | 0 | 2 | 1s | 3d9bf9e76 |
| D-017 | PASS | 5 | 0 | 2 | 6s | 077cf8127 |
| D-018 | PASS | 5 | 0 | 1 | 5s | d09364d19 |
| D-019 | PASS | 3 | 0 | 9 | 0s | 077cf8127 |
| D-020 | FAIL | 6 | 1 | 0 | 6s | 1862089ca |
| D-021 | PASS | 4 | 0 | 1 | 4s | 077cf8127 |
| D-022 | PASS | 7 | 0 | 0 | 3s | 92be55764 |
| D-023 | FAIL | 16 | 1 | 0 | 71s | b4cede656 |
| D-025 | PASS | 1 | 0 | 2 | 0s | 077cf8127 |
| D-026 | PASS | 3 | 0 | 3 | 1s | 077cf8127 |
| D-027 | PASS | 10 | 0 | 2 | 80s | 077cf8127 |
| D-028 | PASS | 4 | 0 | 5 | 0s | 27c6540ef |
| D-030 | PASS | 5 | 0 | 2 | 1s | 077cf8127 |
| D-031 | FAIL | 1 | 3 | 1 | 0s | 077cf8127 |
| D-032 | PASS | 9 | 0 | 1 | 1s | f7329ca4c |
| D-033 | FAIL | 1 | 2 | 1 | 36s | 077cf8127 |
| D-034 | PASS | 11 | 0 | 0 | 1s | 077cf8127 |
| D-035 | PASS | 7 | 0 | 0 | 1s | 077cf8127 |
| D-036 | FAIL | 12 | 2 | 1 | 268s | a80036fb6 |
| D-038 | PASS | 10 | 0 | 0 | 3s | 077cf8127 |
| D-039 | PASS | 7 | 0 | 0 | 6s | cd916ffdc |
| D-040 | PASS | 4 | 0 | 1 | 11s | e12b6a4da |
| D-043 | PASS | 8 | 0 | 0 | 9s | 077cf8127 |
| D-044 | FAIL | 5 | 3 | 0 | 1s | 077cf8127 |
| D-045 | PASS | 7 | 0 | 1 | 4s | 077cf8127 |
| D-048 | PASS | 18 | 0 | 0 | 6s | f0ae01771 |
| D-049 | PASS | 4 | 0 | 0 | 135s | f0ae01771 |
| D-050 | FAIL | 6 | 1 | 0 | 2s | f0ae01771 |
| D-051 | PASS | 9 | 0 | 0 | 28s | f0ae01771 |
| D-052 | PASS | 9 | 0 | 0 | 9s | 3d9bf9e76 |
| D-053 | PASS | 13 | 0 | 0 | 2s | d09364d19 |
| D-055 | PASS | 4 | 0 | 0 | 0s | f0ae01771 |
| D-056 | PASS | 5 | 0 | 0 | 66s | d09364d19 |
| D-057 | FAIL | 8 | 2 | 0 | 23s | 8da87724c |
| D-058 | PASS | 18 | 0 | 0 | 4s | 3d9bf9e76 |
| D-059 | PASS | 3 | 0 | 0 | 4s | f720b247b |
| D-060 | PASS | 19 | 0 | 0 | 3s | f0ae01771 |
| D-062 | PASS | 7 | 0 | 0 | 1s | 5093a0b7b |
| D-063 | PASS | 5 | 0 | 0 | 7s | f0ae01771 |
| D-064 | PASS | 15 | 0 | 0 | 19s | f0ae01771 |
| D-065 | PASS | 6 | 0 | 1 | 3s | 771c08870 |
| D-066 | PASS | 12 | 0 | 0 | 1s | 162060b06 |
| D-067 | PASS | 22 | 0 | 0 | 1s | 00ac43849 |
| D-070 | PASS | 11 | 0 | 0 | 32s | 3d9bf9e76 |
| D-071 | PASS | 11 | 0 | 0 | 10s | 3015ac556 |
| D-075 | PASS | 7 | 0 | 0 | 3s | 0801cd7df |
| D-076 | PASS | 4 | 0 | 0 | 2s | f0ae01771 |
| D-077 | PASS | 4 | 0 | 1 | 4s | 192c358e0 |
| D-079 | PASS | 20 | 0 | 0 | 3s | ed9d32968 |
| D-081-ext | PASS | 2 | 0 | 0 | 13s | ce3b3a1a6 |
| D-081 | PASS | 13 | 0 | 0 | 40s | ec5155d7b |
| D-082 | PASS | 6 | 0 | 0 | 1s | 3d9bf9e76 |
| D-083 | PASS | 17 | 0 | 0 | 8s | 1cecfc99c |
| D-084 | FAIL | 3 | 7 | 0 | 1s | 3905be420 |
| D-085 | PASS | 14 | 0 | 0 | 2s | 1cecfc99c |
| D-086 | PASS | 16 | 0 | 0 | 5s | ed9d32968 |
| D-088 | PASS | 21 | 0 | 0 | 33s | 1cecfc99c |
| D-089-moda-ui | FAIL | 0 | 4 | 0 | 15s | bdae1069d |
| D-089 | PASS | 5 | 0 | 1 | 1s | efa363da7 |
| D-091 | PASS | 5 | 0 | 0 | 1s | a5d73f5d9 |
| D-092 | PASS | 13 | 0 | 0 | 2s | 1cecfc99c |
| D-093 | PASS | 2 | 0 | 0 | 1s | f719ad87a |
| D-094 | PASS | 48 | 0 | 0 | 3s | 48cad05d0 |
| D-095 | PASS | 117 | 0 | 1 | 37s | faa473c2d |
| D-095-supp | FAIL | 13 | 2 | 0 | 28s | aaadbd824 |
| D-096 | PASS | 13 | 0 | 0 | 2s | 3a83da4b5 |
| D-100 | PASS | 22 | 0 | 0 | 30s | 3015ac556 |
| D-101-collision | PASS | 4 | 0 | 0 | 0s | 92d6006db |
| D-101 | PASS | 5 | 0 | 0 | 2s | 3015ac556 |
| D-102 | PASS | 4 | 0 | 0 | 41s | 854bc1c2d |
| D-103 | PASS | 20 | 0 | 0 | 12s | 2206dfd62 |
| D-105-real | PASS | 0 | 0 | 0 | 2s | 9b337c96a |
| D-105 | FAIL | 13 | 1 | 0 | 80s | 2b7c9c54d |
| D-106-screen | PASS | 0 | 0 | 0 | 15s | 1452f39e0 |
| D-106 | TIMEOUT | 37 | 1 | 0 | 300s | 155aa958b |
| D-107 | PASS | 8 | 0 | 0 | 0s | 11f5bad50 |
| D-112 | PASS | 3 | 0 | 1 | 11s | 1dc393eaa |
| D-112-timeout | PASS | 0 | 0 | 0 | 31s | 3f2055df1 |
| D-113-paths | PASS | 0 | 0 | 0 | 1s | 31914a2cd |
| D-113 | PASS | 47 | 0 | 1 | 18s | e6621c5fb |
| D-114 | FAIL | 28 | 1 | 0 | 252s | 3e2fdbfc5 |
| D-115-host | PASS | 0 | 0 | 0 | 4s | df54f1144 |
| D-115 | PASS | 16 | 0 | 0 | 1s | 126355277 |
| D-116 | FAIL | 8 | 1 | 0 | 3s | 865d57ac2 |
| D-117 | PASS | 32 | 0 | 0 | 0s | aeb263caa |
| D-122 | PASS | 12 | 0 | 0 | 30s | ed9d32968 |
| D-123 | FAIL | 28 | 2 | 0 | 41s | 3015ac556 |
| D-124 | PASS | 5 | 0 | 0 | 19s | e27cccf39 |
| D-125 | PASS | 24 | 0 | 0 | 25s | cb9dd64df |
| D-127 | PASS | 3 | 0 | 0 | 1s | bb3b687bf |
| D-128 | PASS | 48 | 0 | 0 | 13s | 1f89677fa |
| D-129 | PASS | 0 | 0 | 2 | 1s | be44d3c28 |
| D-130 | PASS | 4 | 0 | 0 | 0s | 39782cf62 |
| D-131 | PASS | 11 | 0 | 0 | 2s | 79d28d256 |
| D-134 | PASS | 6 | 0 | 0 | 1s | 74f93e380 |
| D-135 | PASS | 91 | 0 | 2 | 19s | 0d0ed1b7d |
| D-137 | PASS | 46 | 0 | 0 | 11s | 207bbcf86 |
| D-138 | PASS | 16 | 0 | 0 | 11s | fd7259df7 |
| D-140 | PASS | 15 | 0 | 0 | 2s | c945469e4 |
| D-141 | PASS | 20 | 0 | 0 | 3s | 1f439d97d |
| D-142 | PASS | 21 | 0 | 0 | 2s | 865d1f484 |
| D-144 | PASS | 11 | 1 | 0 | 17s | 60a93ee44 |
| D-148 | FAIL | 69 | 5 | 0 | 6s | 87715da0c |
| D-149 | PASS | 8 | 0 | 6 | 183s | a4f21e035 |
| D-150 | PASS | 0 | 0 | 3 | 0s | b5ed890a5 |
| D-151 | PASS | 15 | 0 | 6 | 104s | 58d730e98 |
| D-152 | TIMEOUT | 4 | 0 | 0 | 301s | adfaf5683 |
| D-155 | PASS | 16 | 0 | 0 | 90s | bb5816e50 |
| D-156 | PASS | 4 | 0 | 2 | 9s | fcde94c9b |
| D-159 | FAIL | 3 | 2 | 0 | 8s | 5361829f4 |
| D-160 | PASS | 9 | 0 | 0 | 37s | e6cdeb146 |
| D-163 | PASS | 9 | 0 | 1 | 25s | ae046b31d |
| D-164 | FAIL | 13 | 28 | 0 | 44s | 34798c75c |
| D-165 | PASS | 36 | 0 | 0 | 1s | a2a866d62 |
| D-171 | PASS | 20 | 0 | 0 | 1s | 00df7f9f8 |
| D-172 | PASS | 57 | 0 | 0 | 11s | 8d63620dd |
| D-174 | FAIL | 27 | 2 | 1 | 28s | 177023cab |
| D-177 | PASS | 36 | 0 | 2 | 39s | b722ac3cf |
| D-178 | PASS | 100 | 0 | 0 | 15s | 6244c2910 |
| D-179 | FAIL | 34 | 2 | 0 | 5s | 814c8b66b |
| D-180 | PASS | 47 | 0 | 0 | 90s | c07e8689e |
| D-181 | PASS | 28 | 0 | 0 | 11s | 6e6255c21 |
| D-182 | PASS | 25 | 0 | 0 | 0s | aeba3e429 |
| D-183 | FAIL | 12 | 1 | 0 | 2s | d4d37e8da |
| D-184 | TIMEOUT | 0 | 0 | 0 | 300s | db529ef25 |
| D-187-deploy-stderr | FAIL | 1 | 3 | 0 | 0s | e39152f5b |
| D-189 | PASS | 17 | 0 | 0 | 37s | 1fa2c3396 |
| D-191 | PASS | 18 | 0 | 0 | 27s | cae8dd56d |
| D-193 | PASS | 16 | 0 | 1 | 1s | 9d16d18bb |
| D-194 | PASS | 11 | 0 | 2 | 1s | 40b43e6e2 |
| D-195 | PASS | 8 | 0 | 0 | 48s | 33ee832ad |
| D-196 | FAIL | 29 | 1 | 1 | 252s | 1c1c690c2 |
| D-197 | PASS | 0 | 0 | 2 | 0s | 8159043c0 |
| D-198 | PASS | 14 | 0 | 1 | 88s | e038fa361 |
| D-199 | PASS | 4 | 0 | 1 | 49s | b4f028135 |
| D-200 | PASS | 10 | 0 | 1 | 58s | 681fac944 |
| D-201 | PASS | 15 | 0 | 1 | 8s | 8cdfab842 |
| D-203 | PASS | 25 | 0 | 0 | 5s | ab1491a10 |
| D-204 | PASS | 4 | 0 | 0 | 0s | a3dcc8808 |
| D-205 | PASS | 10 | 0 | 0 | 10s | f7bcebd9b |
| D-207 | PASS | 15 | 0 | 1 | 26s | 059602436 |
| D-209 | PASS | 15 | 0 | 2 | 36s | c7540d6c2 |
| D-211 | PASS | 6 | 0 | 0 | 32s | efbbf46a7 |
| D-212 | PASS | 18 | 0 | 0 | 14s | ff264915a |
| D-213 | PASS | 9 | 0 | 0 | 38s | 66511bf11 |
| D-214 | PASS | 7 | 0 | 0 | 46s | 8d5409b44 |
| D-215 | PASS | 8 | 0 | 1 | 10s | 28693e558 |
| D-216 | PASS | 7 | 0 | 2 | 29s | 96faae3ba |
| D-217 | TIMEOUT | 9 | 0 | 0 | 300s | eb2c7b75e |
| D-218 | FAIL | 8 | 8 | 0 | 24s | e7789d60d |
| D-219 | PASS | 174 | 0 | 4 | 62s | 1948fafab |
| D-221 | FAIL | 3 | 1 | 4 | 1s | 4bfb745fc |
| D-223 | PASS | 11 | 0 | 0 | 0s | 5c5d4353d |
| D-224 | PASS | 7 | 0 | 0 | 174s | 84ff9f3b4 |
| D-226 | PASS | 7 | 0 | 1 | 32s | c74d61fa8 |
| D-227 | FAIL | 3 | 1 | 0 | 1s | ccf3e3381 |
| D-228 | PASS | 13 | 0 | 0 | 2s | 08e1a9e2d |
| D-231 | FAIL | 4 | 3 | 0 | 0s | 8c3538e9e |
| D-233 | FAIL | 1 | 2 | 0 | 1s | d80b430ba |
| D-234 | FAIL | 1 | 1 | 0 | 0s | c867c081e |
| D-235 | FAIL | 32 | 2 | 0 | 6s | ee6b547c8 |
| D-236 | FAIL | 8 | 2 | 0 | 75s | 007af8d16 |
| D-242 | PASS | 30 | 0 | 3 | 8s | a9cbcad73 |
| D-244 | PASS | 4 | 1 | 0 | 4s | c7c0b563a |
| D-245 | PASS | 7 | 0 | 1 | 141s | 39510b3ec |
| D-248 | PASS | 7 | 0 | 3 | 277s | 61d91456e |
| D-249 | FAIL | 0 | 10 | 4 | 2s | c352af163 |
| D-250 | FAIL | 0 | 7 | 1 | 2s | 8d4e194aa |
| D-251 | PASS | 9 | 0 | 0 | 20s | c4f0e01ff |
| D-252 | PASS | 7 | 0 | 3 | 43s | 9ef298bd3 |
| D-258 | PASS | 11 | 0 | 4 | 96s | 1b75b63dd |
| D-263 | PASS | 11 | 0 | 0 | 2s | cbed3cbcb |
| D-264 | PASS | 15 | 0 | 0 | 2s | 748b8a288 |
| D-266 | PASS | 12 | 0 | 0 | 1s | 95bebce2c |
| D-267 | PASS | 106 | 0 | 0 | 72s | 0d6605d77 |
| D-268 | TIMEOUT | 3 | 0 | 0 | 301s | 5ca108a52 |
| D-270 | PASS | 35 | 0 | 0 | 5s | 31bc04b98 |
| D-280 | PASS | 7 | 0 | 5 | 56s | 661102ab8 |
| D-283 | PASS | 1 | 1 | 0 | 6s | db9408895 |
| D-284 | PASS | 5 | 0 | 0 | 2s | 40b57e93b |
| D-286 | PASS | 2 | 0 | 1 | 0s | 8a09a9bd0 |
| D-297 | PASS | 4 | 0 | 0 | 103s | e39152f5b |
| D-302 | PASS | 2 | 0 | 0 | 0s | 35849f578 |
| D-304 | PASS | 4 | 0 | 0 | 1s | 9b821644f |
| D-305 | PASS | 4 | 0 | 0 | 0s | 7afc9e4cf |
| MAIN-CI-fail-cd682be20296 | FAIL | 0 | 1 | 0 | 1s | 1cecfc99c |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 1s | 1cecfc99c |
| REBRAND-oh-my-jet-1 | PASS | 6 | 0 | 2 | 7s | d09364d19 |
| REFAC-003 | PASS | 5 | 0 | 2 | 1s | 5d92547af |
| REFAC-006 | PASS | 5 | 0 | 2 | 1s | f03a05a98 |
| SA-001 | PASS | 7 | 0 | 0 | 1s | d09364d19 |
| SA-008 | TIMEOUT | 6 | 0 | 0 | 300s | 1cecfc99c |
| SA-011 | PASS | 6 | 0 | 0 | 61s | 1cecfc99c |
| SA-013 | PASS | 6 | 0 | 0 | 3s | 3015ac556 |
| SA-015 | PASS | 11 | 0 | 0 | 4s | 81cc8329f |
| SA-016 | PASS | 6 | 0 | 0 | 10s | 1cecfc99c |
| SA-018 | PASS | 5 | 0 | 0 | 2s | d09364d19 |
| SA-021 | PASS | 7 | 0 | 0 | 1s | 8fcf7d1b8 |
| SA-039 | PASS | 7 | 0 | 0 | 1s | 1cecfc99c |
| SA-042 | PASS | 3 | 0 | 0 | 1s | c952bed90 |
| SA-043 | PASS | 8 | 0 | 0 | 2s | 1cecfc99c |
| SA-044 | PASS | 3 | 0 | 0 | 1s | c952bed90 |
| SA-045 | PASS | 3 | 0 | 0 | 1s | c952bed90 |
| SA-051 | FAIL | 2 | 3 | 0 | 7s | c36320b6a |
| SA-052 | PASS | 3 | 0 | 0 | 1s | c952bed90 |
| SA-055 | PASS | 4 | 0 | 0 | 151s | f3bb825f0 |
| SA-057 | 不在此版 | - | - | - | - | - |
| SA-058 | FAIL | 4 | 1 | 0 | 1s | 5361829f4 |
| SA-060 | PASS | 31 | 0 | 0 | 60s | 897e591d1 |
| SA-060-swe-ommd-handoff-location-defect | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 D-034）） | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 0s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | PASS | 1 | 0 | 3 | 56s | 1e1c076a0 |
| SA-061 | PASS | 4 | 0 | 0 | 90s | 1e1c076a0 |
| SA-062 | PASS | 12 | 0 | 0 | 2s | d09364d19 |
| SA-063 | FAIL | 9 | 2 | 0 | 1s | 1e1c076a0 |
| SA-064 | PASS | 10 | 0 | 1 | 3s | 162060b06 |
| SA-065 | FAIL | 2 | 2 | 0 | 2s | 8658faa2e |
| SA-066 | PASS | 10 | 0 | 0 | 3s | d09364d19 |
| SA-067 | FAIL | 2 | 3 | 0 | 2s | 1e1c076a0 |
| SA-073 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-074 | PASS | 3 | 0 | 0 | 27s | 1e1c076a0 |
| SA-076 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-077 | FAIL | 1 | 1 | 0 | 86s | f3bb825f0 |
| SA-078 | PASS | 4 | 0 | 0 | 3s | d09364d19 |
| SA-079 | PASS | 2 | 0 | 0 | 1s | 1e1c076a0 |
| SA-081 | PASS | 8 | 0 | 0 | 3s | 5361829f4 |
| SA-082 | FAIL | 8 | 3 | 0 | 7s | 5361829f4 |
| SA-083 | FAIL | 6 | 3 | 0 | 4s | f0c9a1edc |
| SA-084 | PASS | 5 | 0 | 0 | 1s | 1e1c076a0 |
| SA-085 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-065，驗收以 SA-065 為準）） | - | - | - | - | - |
| SA-086 | PASS | 13 | 0 | 0 | 5s | f0c9a1edc |
| SA-087 | FAIL | 7 | 2 | 0 | 1s | 2556cf894 |
| SA-088 | PASS | 12 | 0 | 0 | 1s | 2556cf894 |
| SA-089 | PASS | 20 | 0 | 0 | 6s | f18cb9c21 |
| SA-090 | PASS | 4 | 0 | 0 | 89s | 1e1c076a0 |
| SA-091 | PASS | 5 | 0 | 0 | 0s | 2556cf894 |
| SA-092 | FAIL | 28 | 2 | 0 | 42s | 71d36de8b |
| SA-093 | PASS | 40 | 0 | 0 | 15s | 8745cb9e5 |
| SA-094 | PASS | 2 | 0 | 6 | 0s | 1e1c076a0 |
| SA-095 | PASS | 6 | 0 | 0 | 99s | 1e1c076a0 |
| SA-096 | PASS | 10 | 0 | 0 | 49s | 1e1c076a0 |
| SA-097 | FAIL | 0 | 1 | 5 | 0s | 2d8dc4be6 |
| SA-098 | PASS | 1 | 0 | 6 | 1s | 2d8dc4be6 |
| SA-099 | FAIL | 3 | 1 | 1 | 0s | 2d8dc4be6 |
| SA-100 | PASS | 11 | 0 | 0 | 39s | cc8abc6cf |
| SA-101 | PASS | 5 | 0 | 0 | 2s | 2d8dc4be6 |
| SA-102 | PASS | 6 | 0 | 1 | 1s | d09364d19 |
| SA-103 | FAIL | 4 | 2 | 0 | 161s | 2d8dc4be6 |
| SA-104 | PASS | 8 | 0 | 0 | 17s | 2d8dc4be6 |
| SA-105 | PASS | 8 | 0 | 0 | 2s | 2d8dc4be6 |
| SA-107 | PASS | 2 | 0 | 2 | 0s | 27c6540ef |
| SA-110 | PASS | 13 | 0 | 1 | 41s | 2d8dc4be6 |
| SA-111 | PASS | 9 | 0 | 0 | 210s | 00ce63d8b |
| SA-113 | FAIL | 10 | 1 | 0 | 0s | 2d8dc4be6 |
| SA-114 | TIMEOUT | 4 | 0 | 0 | 300s | c255723cb |
| SA-117 | PASS | 14 | 0 | 0 | 2s | d09364d19 |
| SA-118 | FAIL | 15 | 7 | 0 | 55s | 341e47786 |
| SA-119 | PASS | 24 | 0 | 0 | 2s | e91804bf9 |
| SA-121 | PASS | 6 | 0 | 0 | 30s | 2d8dc4be6 |
| SA-124 | PASS | 6 | 0 | 0 | 0s | 2d8dc4be6 |
| SA-130 | PASS | 6 | 0 | 0 | 31s | 2d8dc4be6 |
| SA-131 | PASS | 6 | 0 | 1 | 15s | d09364d19 |
| SA-133 | FAIL | 7 | 1 | 0 | 36s | ff14e56ec |
| SA-134 | FAIL | 11 | 3 | 0 | 19s | 2d8dc4be6 |
| SA-137 | PASS | 6 | 0 | 0 | 9s | a5b12b4c4 |
| SA-142 | PASS | 8 | 0 | 0 | 1s | 3015ac556 |
| SA-153 | PASS | 36 | 0 | 1 | 31s | 9c85f26d5 |
| SA-172-19 | PASS | 12 | 0 | 0 | 1s | 3fac5e7f2 |
| SA-172 | FAIL | 24 | 1 | 0 | 3s | 4b72bb84a |
| SA-173 | PASS | 75 | 0 | 1 | 79s | 37fbb337a |
| SA-175 | PASS | 43 | 0 | 1 | 6s | 8ea2f0ef0 |
| SA-176 | PASS | 16 | 0 | 0 | 25s | 21837f2a9 |
| SA-180 | PASS | 13 | 0 | 0 | 57s | a8088f6f2 |
| SA-184 | FAIL | 23 | 2 | 1 | 21s | 0ae7f6c17 |
| SA-196 | PASS | 21 | 0 | 0 | 120s | b7514cb36 |
| SA-197 | FAIL | 18 | 2 | 1 | 13s | d861fa742 |
| SA-200 | FAIL | 16 | 1 | 0 | 72s | b4cede656 |
| SA-201 | FAIL | 12 | 4 | 0 | 20s | b7514cb36 |
| SA-202 | PASS | 12 | 0 | 2 | 6s | b7514cb36 |
| SA-203 | FAIL | 25 | 2 | 0 | 168s | fb545905c |
| SA-204 | SKIP（.regress-skip：任務作廢（backlog SA-204 列）） | - | - | - | - | - |
| SA-205 | PASS | 2 | 0 | 1 | 5s | b7514cb36 |
| SA-206 | PASS | 2 | 0 | 2 | 1s | b7514cb36 |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 0s | f752a5856 |
| SA-207 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-103）） | - | - | - | - | - |
| SA-209-swe-ommd-edit-failure-defect | PASS | 12 | 0 | 1 | 2s | 3d9bf9e76 |
| SA-210-resume | PASS | 3 | 0 | 0 | 29s | 46b3c1aa2 |
| SA-210 | FAIL | 16 | 1 | 1 | 28s | b68c565e0 |
| SA-210-turn | PASS | 31 | 0 | 0 | 68s | f0c9a1edc |
| SA-211 | PASS | 4 | 0 | 0 | 1s | b7514cb36 |
| SA-212 | FAIL | 4 | 2 | 0 | 81s | b7514cb36 |
| SA-213 | FAIL | 20 | 2 | 0 | 5s | 6691f69f2 |
| SA-214 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-197，驗收以 SA-197 為準）） | - | - | - | - | - |
| SA-215 | FAIL | 1 | 6 | 0 | 1s | 5a4ba6f68 |
| SA-216 | PASS | 5 | 0 | 0 | 91s | b7514cb36 |
| SA-217 | FAIL | 4 | 7 | 1 | 1s | 96f2a0a56 |
| SA-220 | FAIL | 1 | 8 | 0 | 4s | b7514cb36 |
| SA-221 | PASS | 9 | 0 | 0 | 37s | b7514cb36 |
| SA-238 | PASS | 11 | 0 | 0 | 5s | f0c9a1edc |
| SA-240 | SKIP（.regress-skip：任務 Rejected（冒用品牌，不實作）） | - | - | - | - | - |
| SA-242 | PASS | 9 | 0 | 0 | 1s | 897e591d1 |
| SA-245 | PASS | 0 | 0 | 2 | 0s | b383e1d99 |
| SA-248 | PASS | 0 | 0 | 3 | 1s | f752a5856 |
| SA-249 | PASS | 8 | 0 | 0 | 1s | b383e1d99 |
| SA-250 | FAIL | 5 | 3 | 0 | 6s | 0bc245694 |
| SA-251 | PASS | 3 | 0 | 0 | 14s | 9db671a54 |
| SA-252 | PASS | 4 | 0 | 0 | 2s | 162060b06 |
| SA-253 | FAIL | 16 | 1 | 1 | 24s | 1de6f8fde |
| SA-254 | PASS | 18 | 0 | 0 | 3s | 3d9bf9e76 |
| SA-255 | PASS | 9 | 0 | 0 | 10s | b68c565e0 |
| SA-258 | PASS | 0 | 0 | 2 | 1s | 33f0a0b53 |
| SA-261 | PASS | 9 | 0 | 0 | 3s | b383e1d99 |
| SA-267 | PASS | 9 | 0 | 0 | 16s | a5afa961b |
| SA-271 | FAIL | 0 | 2 | 0 | 60s | b383e1d99 |
| SA-272 | PASS | 6 | 0 | 1 | 5s | 7d3be6c6b |
| SA-273 | PASS | 11 | 0 | 0 | 0s | b383e1d99 |
| SA-294 | PASS | 12 | 0 | 0 | 40s | b383e1d99 |
| SA-305 | SKIP（.regress-skip：真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）） | - | - | - | - | - |
| SA-311 | PASS | 8 | 0 | 1 | 2s | defa46c9f |
| SA-313 | PASS | 4 | 0 | 0 | 1s | 03cd863c5 |
| SA-314 | FAIL | 15 | 1 | 0 | 3s | 39b7c9ddb |
| SA-321 | FAIL | 7 | 1 | 0 | 2s | fdfcb58f0 |
| SA-323 | PASS | 23 | 0 | 0 | 2s | 93f8d371a |
| SA-341 | PASS | 31 | 0 | 1 | 141s | 8fc03ea28 |
| SA-351 | PASS | 7 | 0 | 0 | 2s | 7389a9807 |
| SA-383 | PASS | 2 | 0 | 0 | 181s | c34984bf5 |
| SEC-ommd-env | PASS | 6 | 0 | 0 | 61s | 023e3f5e3 |

## 失敗明細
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-020-2488980；0.0.0-main.g7eb393a5a (oh my jet)
INFO 3a （D-167，不計分）成立=True；非 TTY -p \xff\xfe\xe4\xb8\xad、stdin=空 → rc=1、送出請求 0 則；stderr：ommd: error: command-line argument is not valid UTF-8: ��中
INFO 3b （D-167，不計分）成立=True；非 TTY -p、stdin=514120e4b80a → rc=1、送出請求 0 則；stderr：ommd: error: failed to read stdin as UTF-8: stream did not contain valid UTF-8
PASS 3c 非 TTY --interactive、stdin=e4b80a51412d4e4558540a → rc=1、送出請求 0 則；stderr：Error reading input: stream did not contain valid UTF-8
PASS 3d 對照：同一路徑輸入合法 UTF-8 → rc=0、stub 收到='QA 中文'
PASS 2a 啟動前 IUTF8=False，出現提示後 IUTF8=True
PASS 1c issue #3 原步驟（啟動時無 IUTF8，輸入「中」、退格、再輸入 QA-BS）→ stub 收到='QA-BS'、rc=0
FAIL 1a 輸入 e4b80a（當下 IUTF8=True）→ 工作階段存活=True、有警告=False（必須有）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-raw'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 1b 輸入 e4b8ad7f0a（當下 IUTF8=False）→ 工作階段存活=True、有警告=False（不計分）、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-bs'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 2b tcsetattr 注入失敗（['2489930 ioctl(0, TCSETS2, 0x7ffe9c8bdbe0) = -1 EPERM (Operation not permitted) (INJECTED)']）→ IUTF8=False，仍可輸入，stub 收到='QA-INJ'、rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-020-2488980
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
  | ✻ Calibrated for 0s · done 1:02 AM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯ 111
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-023-2491972/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-023-2491972
```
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
沒有自訂的 autoMode 規則，無需評估。
FAIL 2 預期 5s 後以 read timeout 錯誤結束： [print rc=1 16s：ommd: read timeout · retrying in 1s · attempt 1/1] [critique rc=0 0s：]
FAIL 1 critique rc=0 耗時 0s stdout=50 bytes；stub：
PASS 3 stream-json rc=0 耗時 36s（>30s 未被切斷），content_block_delta 36 個，首段到末段完整，result={"subtype":"success","is_error":false,"out":36,"chars":432}
SKIP 4 原始碼證據，未黑箱：tests/d033_client_timeouts.rs（見驗收檔）
```
（D-033 基準報告為 FAIL，但祖先 commit 的報告（regress-4fd711993.md）同一版腳本 077cf8127 曾 PASS，仍算新失敗）
### D-036（FAIL，exit 1）
```
RX {"id":2,"jsonrpc":"2.0","method":"tools/list","params":{}}
RX {"id":3,"jsonrpc":"2.0","method":"resources/list","params":{}}
RX {"id":4,"jsonrpc":"2.0","method":"tools/call","params":{"arguments":{"text":"one"},"name":"echo"}}
RX {"id":5,"jsonrpc":"2.0","method":"tools/call","params":{"arguments":{"text":"two"},"name":"echo"}}
PASS 1b-list server 收到 tools/list
PASS 1e server t 收 2 次 tools/call 只 spawn 1 次；lz 只為 tools/list spawn 1 次、未收到 tools/call
FAIL 2 echo=1 res=0 boom(is_error true)=0 清單（ListMcpResourcesTool 列出 res://d036（server t））=1
{"message":{"content":[{"content":"{\"resources\":[{\"name\":\"d036\",\"server\":\"t\",\"uri\":\"res://d036\"}]}","is_error":false,"tool_use_id":"call-bd61f559-e0ed-4f55-9844-f8608cd60e97","type":"tool_result"}],"role":"user"},"session_id":"dea13843-f603-4ed6-8d38-ff91ad3ca5f0","type":"user"}
{"message":{"content":[{"content":"{\"content\":[{\"text\":\"ECHO-D036:one\",\"type\":\"text\"}]}","is_error":false,"tool_use_id":"call-494241ac-bb95-4e02-85b1-e24e091a9145","type":"tool_result"}],"role":"user"},"session_id":"dea13843-f603-4ed6-8d38-ff91ad3ca5f0","type":"user"}
{"message":{"content":[{"content":"{\"content\":[{\"text\":\"ECHO-D036:two\",\"type\":\"text\"}]}","is_error":false,"tool_use_id":"call-6219d0f6-654a-4e48-b890-4fbb351e727a","type":"tool_result"}],"role":"user"},"session_id":"dea13843-f603-4ed6-8d38-ff91ad3ca5f0","type":"user"}
PASS 1d 輸出無 server stderr；Run A（linger）與 Run B（linger＋slow 執行中，SLOW-START×1）ommd 結束 2 秒後 pgrep -af srv.py 皆無
PASS 1c 「MCP server 't' timed out after 3000 ms waiting for 'tools/call' (override with MCP_TOOL_TIMEOUT in milliseconds)」；「ommd: MCP server 'h' failed to start: MCP server 'h' timed out after 3000 ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)」
PASS 3 url-only server u：「ommd: MCP server 'u' failed to start: MCP server 'u' is configured with url 'http://127.0.0.1:9/mcp': HTTP MCP transport not yet supported (only stdio 'command' servers work in this build)」
SKIP 4 原始碼證據，未黑箱：rg -n '#\[tokio::test\]' crates/oh-my-moda-mcp/tests/stdio_client_test.rs
PASS 5 回覆含 ECHO-D036:hi，server 收到 tools/call echo（第 1 次嘗試）
PASS 1d-p stub：slow 執行中（SLOW-START）、server 忽略 SIGTERM；ommd -p 3.100s 結束（result=success），2 秒後 pgrep 無 server
PASS 1d-TERM slow 執行中對 ommd(pid 2562104) 送 SIGTERM，ommd 結束（rc=1），2 秒後 server pid 2562118 不存在
PASS 1d-INT slow 執行中對 ommd(pid 2563169) 送 SIGINT，ommd 結束（rc=1），2 秒後 server pid 2563193 不存在
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh: line 204: 2564108 Hangup                     MCP_TOOL_TIMEOUT=60000 "${STUBENV[@]}" python3 -I -c 'import os,signal,sys; signal.signal(signal.SIGINT, signal.SIG_DFL); os.execvp(sys.argv[1], sys.argv[1:])' timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/s$SIG.json" "D-036 stub run" < /dev/null > "$W/s$SIG.out" 2>&1
PASS 1d-HUP slow 執行中對 ommd(pid 2564113) 送 SIGHUP，ommd 結束（rc=129），2 秒後 server pid 2564127 不存在
```
### D-044（FAIL，exit 1）
```
  stub=http://127.0.0.1:44733；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/D-044-home；0.0.0-main.g7eb393a5a (oh my jet)
PASS 1 字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=["Trusted repo: github.com/acme"]、soft_deny=["Never push to main"]
PASS 1b 啟動（-p）無 autoMode/invalid type/AutoModeRule 警告
PASS 2 舊格式讀入無警告並轉字串：allow=["bash:ls: list files（tool=bash, pattern=ls *）"] hard_deny=["no-rmrf（tool=bash）"]
  #3 auto-mode config stderr：<空>；-p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3 壞元素 42 只略過：allow=["bash:ls（tool=bash, pattern=ls *）","Read files"] soft_deny=["Keep me"]；警告 1 筆：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3b 負向對照 autoMode="oops" → -p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/D-044-home/.ommd/settings.json：autoMode：必須是 JSON 物件，已略過
FAIL 4 輸出格式：defaults={"environment":["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"],"allow":["唯讀的shell命令（例如ls、cat、rg、gitstatus、gitlog）","讀取工作目錄內的檔案"],"soft_deny":["會刪除或覆寫檔案的破壞性shell命令（例如rm）需先確認"],"hard_deny":["禁止遞迴強制刪除（rm-rf），以及推送或改寫 label={"environment":[],"allow":[],"soft_deny":[],"hard_deny":[]}
FAIL 5 critique：輸出=D044-CRITIQUE-OK；請求含規則=是
  #6 分類器請求 1 次；含使用者規則的分類器請求 0 次；任何請求含規則 0 次；輸出：ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
FAIL 6 auto mode 分類器被呼叫 1 次，但請求不含任何使用者 autoMode 規則（規則在執行期不生效）
```
（D-044 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### D-050（FAIL，exit 1）
```
PASS 1 schema enum=["claude-code-guide","code-review","default","explorer","general-purpose","plan"]：含 general-purpose／plan，不含 fork／claude／explore／statusline-setup
PASS 2 subagent_type=general-purpose → rc=0；子代理請求 1 次（system：general-purpose,subagent-suffix）；tool_result：false|{"agent_type":"general-purpose","output":"SUB-OK-D050","status":"completed","subagent_id":"40e1e788-92e5-fe35-7852-cae0996b75e9"} 
PASS 3 未指定 subagent_type → 子代理 system 為 general-purpose（general-purpose,subagent-suffix）；tool_result：false|{"agent_type":"general-purpose","output":"SUB-OK-D050","status":"completed","subagent_id":"1c9f2b81-584a-6c0d-4dcc-3fdcd9a52c3d"} 
PASS 4 enum 每個類型委派成功： claude-code-guide[sys:claude-code-guide,subagent-suffix] code-review[sys:code-review,subagent-suffix] default[sys:default,subagent-suffix] explorer[sys:explorer,subagent-suffix] general-purpose[sys:general-purpose,subagent-suffix] plan[sys:plan,subagent-suffix]
PASS 5 subagent_type=fork → is_error=true、未建立子代理；錯誤：true|{"error":"Invalid subagent_type: fork. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]"} 
PASS 5 subagent_type=no-such-d050 → is_error=true、未建立子代理；錯誤：true|{"error":"Invalid subagent_type: no-such-d050. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]"} 
  --agents 後 enum：["claude-code-guide","code-review","default","explorer","general-purpose","plan"]
FAIL 6 自訂類型：enum=["claude-code-guide","code-review","default","explorer","general-purpose","plan"]；rc=0；子代理請求=0；system=；tool_result=true|{"error":"Invalid subagent_type: d050-custom. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]"} 
[2m2026-12-28T17:13:10.463988Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled
Warning: --agents 使用 ommd 舊 JSON 格式（陣列或單一物件），已棄用：請改用 `--agents '{"<名>":{...}}'`（CC 格式），下一個 minor 版本將移除舊格式。
[2m2026-12-28T17:13:10.474037Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::pool[0m[2m:[0m checkout waiting for idle connection: ("http", 127.0.0.1:46317)
[2m2026-12-28T17:13:10.474055Z[0m [34mDEBUG[0m [2mreqwest::connect[0m[2m:[0m starting new connection: http://127.0.0.1:46317/
[2m2026-12-28T17:13:10.474062Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::connect::http[0m[2m:[0m Http::connect; scheme=Some("http"), host=Some("127.0.0.1"), port=Some(Port(46317))
[2m2026-12-28T17:13:10.474068Z[0m [34mDEBUG[0m [2mhyper_util::client::legacy::connect::http[0m[2m:[0m connecting to 127.0.0.1:46317
[2m2026-12-28T17:13:10.474132Z[0m [35mTRACE[0m [2mmio::poll[0m[2m:[0m registering event source with poller: token=Token(100278248384000), interests=READABLE | WRITABLE
[2m2026-12-28T17:13:10.474157Z[0m [34mDEBUG[0m [2mhyper_util::client::legacy::connect::http[0m[2m:[0m connected to 127.0.0.1:46317
[2m2026-12-28T17:13:10.474171Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::client[0m[2m:[0m http1 handshake complete, spawning background dispatcher task
[2m2026-12-28T17:13:10.474176Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::client[0m[2m:[0m waiting for connection to be ready
INFO obs6 d050-custom 子代理 system 標記：[]（期望含 d050-custom；主代理 system 標記：[default]）
INFO obs 子代理請求 model 欄位：      8 moda-d050 
```
（D-050 基準報告為 FAIL，但祖先 commit 的報告（regress-059ff0114.md）同一版腳本 f0ae01771 曾 PASS，仍算新失敗）
### D-057（FAIL，exit 1）
```
INFO cc 對照：不帶旗標 → 檔案寫出=否｜tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d057/run-SLJjuz/proj/d057-c.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (」
    [c] rc=0 主請求=2 分類器請求=0 tool_use=write tool_result=「{"success":true} 」
      | D057-DONE
PASS c acceptEdits：cwd 內 Write（write）放行，檔案內容 D057（對照組未寫出）｜tool_result=「{"success":true} 」
== e 互動模式（PTY）--permission-mode plan：狀態行
    [e] 審批提示：「Plan mode: write operatio」（選 No＝數字鍵 2）
    [e] 狀態行：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
| ⏸ plan mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d057/run-SLJjuz/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「 」
    [ec] 審批提示：「Manual mode: per-call approval required
」（選 No＝數字鍵 2）
    [ec] 狀態行：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
| ⏸ manual mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」；/status 模式列：「/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d057/run-SLJjuz/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」；檔案寫出=否；tool_result=「 」
PASS e1 互動狀態行顯示 plan：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
| ⏸ plan mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」（對照不帶旗標：「 ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
| ⏸ manual mode on (shift+tab to cycle)Interrupted · by user (keyboard)
」）
PASS e2 互動 --permission-mode plan 實際生效：Write 審批理由「Plan mode: write operatio」（不帶旗標為「Manual mode: per-call approval required
」），選 No 後未寫檔；與 -p b1 同為 Plan mode 理由（-p 無法詢問、直接拒絕）｜tool_result=「 」
INFO e3 /status 模式列：plan 旗標「/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d057/run-SLJjuz/proj probe qa-d057-model ctx 0%| ⏸ plan mode on (shift+tab to cycle)」；不帶旗標「/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d057/run-SLJjuz/proj probe qa-d057-model ctx 0%| ⏸ manual mode on (shift+tab to cycle)」
== 疑點觀察（不判）
INFO D-073 -p 的 stderr 印「tool calls denied by default」的案：（a／c 實際已放行）
    [x70] rc=0 主請求=2 分類器請求=0 tool_use=bash tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」
      | D057-DONE
INFO D-070 settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 0 次、Bash 執行=是
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d057/run-SLJjuz/out
```
### D-084（FAIL，exit 1）
```
  stub=http://127.0.0.1:43737；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/D-084-home-011759-2674145；0.0.0-main.g7eb393a5a (oh my jet)
  [R] rc=0 子代理請求=0 tools= model= marked=no fallback=0 子代理tool_result= 主代理tool_result=true|{"error":"Invalid subagent_type: reviewer. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]"}
  [L] rc=0 子代理請求=0 tools= model= marked=no fallback=0 子代理tool_result= 主代理tool_result=true|{"error":"Invalid subagent_type: lc. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]"}
  [P] rc=0 子代理請求=0 tools= model= marked=no fallback=0 子代理tool_result= 主代理tool_result=true|{"error":"Invalid subagent_type: cc. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]"}
  [U] rc=0 子代理請求=0 tools= model= marked=no fallback=0 子代理tool_result= 主代理tool_result=true|{"error":"Invalid subagent_type: nt. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]"}
jq: error: writing output failed: Broken pipe
  [E] rc=0 子代理請求=2 tools=["glob","grep","read"] model=moda-d084 marked=no fallback=0 子代理tool_result=true|No such tool available: bash. bash is disabled for this session, in subagents as well as here. 主代理tool_result=false|{"agent_type":"explorer","output":"SUB-DONE-D084","status":"completed","subagent_id":"bcbab522-3237-0fd6-4bb9-5e2ccea708a7"}
FAIL 1a reviewer system 含 SENTINEL-R=n；lc system 含 SENTINEL-LC=n
PASS 1b 5 個情境 stderr 均無 falling back 警告
FAIL 2a reviewer 子代理請求工具=（預期 ["grep","read"]）
FAIL 2b reviewer 硬呼叫 bash：標記檔存在=n；is_error=
FAIL 3a lc 子代理工具=；標記檔存在=n
jq: error: writing output failed: Broken pipe
PASS 3b explorer → 子代理工具 ["glob","grep","read"]；硬呼叫 bash 未執行、is_error=true
FAIL 3c cc 子代理工具=；標記檔存在=n
FAIL 3d 未設定 tools：子代理工具=；標記檔存在=n
FAIL 4 reviewer 子代理請求 model=（預期 moda-d084-m；注意：此項屬 FR-035-04 原文，PM Redo 範圍 1～4 未列 model）
PASS 5 主會話首次與最後請求 tools 相同（17 個，含 Agent）
INFO 子代理請求數：R=0 L=0 P=0 U=0 E=2
```
（D-084 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 74 行），只標 Redo，不擋正式版）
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
    | · Routing…❯    ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
    | ● ok-d089-anthropic
    | ❯   ⏸ manual mode on (shift+tab to cycle)
    | ✻ Scouted for 0s · done 1:18 AM
    | /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d089ui-011841-2684613/proj  probe  moda  ctx 2%───────────────────────────────────────────────────────────────────────────────────────────
FAIL U1 互動 TUI 畫面無 moda-reason-d089；請求路徑 v1/messages=1 chat/completions=0
  U5 subagent create 輸出（非警告行）：Created subagent: 82523fb3-a501-2fb3-0679-4bb0c3871765|；id=82523fb3-a501-2fb3-0679-4bb0c3871765
  U5 send（非警告行）：Error: Subagent not found: 82523fb3-a501-2fb3-0679-4bb0c3871765；請求路徑 v1/messages=0 chat/completions=0；status（非警告行）：Subagent not found: 82523fb3-a501-2fb3-0679-4bb0c3871765|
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
PASS 8/plan-discard-p plan 模式 remove（-p，discard_changes=True，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=None；ExitWorktree「Execute tool: ExitWorktreeTool: Plan mode: write operations require approval before execution. The worktree has 1 uncommitted file. Removing it will discard this work permanently. — this call needs approval, but no permi」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 8/plan-nodiscard-p plan 模式 remove（-p，discard_changes=False，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=None；ExitWorktree「{"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, or use action \"keep\" to keep the worktr」；移除=False；未追蹤檔保留=True；worktree 數 3→3
FAIL 20/cli-p20-cli-sendmessage --tools SendMessage -p：rc=0；；送給模型=['sendmessage']
PASS 20/tui-AskUserQuestion 預設集合互動 Manual 呼叫 AskUserQuestion：提供給模型=False；不詢問；結果「No such tool available: AskUserQuestion. AskUserQuestion is disabled for this session, in subagents as well as here.」
PASS 20/tui-ToolSearch 預設集合互動 Manual 呼叫 ToolSearch：提供給模型=False；不詢問；結果「No such tool available: ToolSearch. ToolSearch is disabled for this session, in subagents as well as here.」
PASS 20/tui-SendMessage 預設集合互動 Manual 呼叫 SendMessage：提供給模型=False；不詢問；結果「No such tool available: SendMessage. SendMessage is disabled for this session, in subagents as well as here.」
INFO 20/settings-three-p-requests 請求數=5；各請求工具清單=[[], [], [], [], []]
PASS 20/settings-three-p user settings tools=['AskUserQuestion', 'ToolSearch', 'ListAgents'] -p：提供給模型=[]；結果 No such tool available: AskUserQuestion. AskUserQuestion is disabled for this se | No such tool available: ToolSearch. ToolSearch is disabled for this session, in | No such tool available: SendMessage. SendMessage is disabled for this session, i | No such tool available: ListAgents. ListAgents is disabled for this session, in
INFO 20/settings-send-p-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-p user settings tools=['SendMessage']（條件成立）-p：提供給模型=['sendmessage']；（-p）；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 8/plan-nodiscard-tui plan 模式 remove（互動，discard_changes=False，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=0；ExitWorktree「{"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, or use action \"keep\" to keep the worktr」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 8/plan-discard-tui-y plan 模式 remove（互動，discard_changes=True，互動答=y）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「{"deleted_branch":"worktree-nm8","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-095-supp-2707064/s8-plan-discard-tui-y/proj; removed worktree: /home/ubuntu/Workspace/」；移除=True；未追蹤檔保留=False；worktree 數 3→2
PASS 20/tui-ListAgents 預設集合互動 Manual 呼叫 ListAgents：提供給模型=False；不詢問；結果「No such tool available: ListAgents. ListAgents is disabled for this session, in subagents as well as here.」
INFO 20/settings-send-tui-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-tui user settings tools=['SendMessage']（條件成立）互動 Manual：提供給模型=['sendmessage']；不詢問；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 8/plan-discard-tui-n plan 模式 remove（互動，discard_changes=True，互動答=n）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「(無結果)」；移除=False；未追蹤檔保留=True；worktree 數 3→3
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-095-supp-2707064
```
（D-095-supp 尚未驗收通過，不擋正式版）
### D-105（FAIL，exit 1）
```
PASS a18a ran=False ncls=1 msg=True
PASS a18b ran=False ncls=3 msg=True
PASS a19 ran=False ncls=2 sec=30.1 第二次請求起算 30.1
FAIL a20 classifier_thinking=[False] main_thinking=[True, False] main_trs=[0, 1]
PASS a21 log_has={'attempt=1': True, 'attempt=2': True, 'error=empty_response': True, 'thinking_chars=': True} thinking_in_log=False
  [a11a] rc=0 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798478498416ms] classifier_request_allow session=69c41455-cb77-4fdb-9152-2cd060b34cf5 model=d105-model attempt=2 duration_ms=1\n'
  [a11b] rc=0 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798478498410ms] classifier_request_allow session=b59e7ba9-7546-4a03-b01f-7967cbe9768c model=d105-model attempt=2 duration_ms=0\n'
  [a11c] rc=0 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ash args={command,description}\n[1798478498419ms] classifier_request_allow session=1ba46fe8-c71d-43ba-8d9f-e2e755b3aa08 model=d105-model attempt=2 duration_ms=1\n'
  [a12] rc=None sec=9.5 ncls=2 cls_t=[1.5, 1.5] out='e/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d105-wxiZIa/a12/proj  probe  d105-model  ctx --  ⏵⏵ auto mode on (shift+tab to cycle) ❯ 1. Yes esc to cancel'
  [a13] rc=1 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a14i] rc=None sec=9.5 ncls=2 cls_t=[1.5, 1.5] out='/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d105-wxiZIa/a14i/proj  probe  d105-model  ctx --  ⏵⏵ auto mode on (shift+tab to cycle) ❯ 1. Yes esc to cancel'
  [a14p] rc=1 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='ify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：沒有判定結果（已重問 1 次）。請再試一次；加上 --debug-file <檔案> 可查看詳情。 動作：bash(touch m1)。錯誤：response contained no text\n'
  [a15] rc=0 sec=0.1 ncls=1 cls_t=[0.1] out='bash args={command,description}\n[1798478498556ms] classifier_request_deny session=b5cca086-ccf1-46d2-be7b-a127c6963c8e model=d105-model attempt=1 duration_ms=1\n'
  [a16] rc=0 sec=0.1 ncls=2 cls_t=[0.1, 0.1] out='bash args={command,description}\n[1798478498567ms] classifier_request_deny session=e5403234-d986-4ae7-b01f-c2182af001e8 model=d105-model attempt=2 duration_ms=1\n'
  [a18a] rc=1 sec=0.1 ncls=1 cls_t=[0.1] out='verify action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：輸出達上限。請提高 OMMD_MAX_TOKENS，或移除該設定。 動作：bash(touch m1)。錯誤：response reached the output token limit\n'
  [a18b] rc=1 sec=0.6 ncls=3 cls_t=[0.1, 0.1, 0.6] out='n bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：服務不可用。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：service unavailable\n'
  [a18b0] rc=1 sec=30.1 ncls=7 cls_t=[0.1, 0.1, 0.6, 1.7, 3.9, 8.9, 17.0] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a19] rc=1 sec=30.1 ncls=2 cls_t=[0.0, 0.0] out='action bash(touch m1): 無法判定此動作的安全性（分類器模型：d105-model）。失敗類別：逾時。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_MODE_MODEL），或移除該變數以改用主模型。 動作：bash(touch m1)。錯誤：request timed out\n'
  [a20] rc=0 sec=0.1 ncls=1 cls_t=[0.0] out='ash args={command,description}\n[1798478577752ms] classifier_request_allow session=b67f799d-778e-46f7-9daf-518095094daf model=d105-model attempt=1 duration_ms=0\n'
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
PASS AC-168-27 前 30 秒皆 429、之後 200：回合正常完成（自首次請求起 35.616s）
PASS AC-168-28a -p：stderr 含原因、秒數與 attempt x/y
PASS AC-168-28b json：stdout 為單一合法 JSON 物件，提示在 stderr
FAIL AC-168-28c rc=0
PASS AC-168-28i 互動模式：等待時畫面出現 retrying 提示
PASS AC-168-29-TERM -p 等待中 SIGTERM：64ms 內以 rc=1 結束，之後請求數不變（1）
PASS AC-168-29-INT -p 等待中 SIGINT：8ms 內以 rc=1 結束，之後請求數不變（1）
PASS AC-168-29i 互動模式等待中 Ctrl+C：程序持續存活（4 秒內未結束）、中斷後無新請求（請求 1）。「回到輸入列」僅以 pty 位元組計數（），未以畫面判定
PASS AC-168-26a 持續 503：11 個請求；第 1～10 次等待落在基準 100%～125%，總和 ≥159.5s（0.550,1.173,2.276,4.225,8.936,17.356,35.496,39.008,34.078,33.264）
PASS AC-168-26b 第二組獨立執行：間隔落在範圍內，且與第一組逐位元不同（抖動隨機）
Terminated                 bash "$0" "$@"
```
### D-114（FAIL，exit 1）
```
PASS AC-293-19 資料夾名含 ESC 控制序列：對話框=True、原始 ESC 未原樣輸出=True、路徑以跳脫後文字顯示=True
PASS AC-293-20 --max-turns 1：結束碼 2、對話框=False、訊息「Error: --max-turns is only supported with --print (-p). Use 'ommd -p "<prompt>" --max-turns N' or set OMMD_MAX_ITERATION…」；--output-format stream-json：結束碼 2、對話框=False、訊息「--output-format requires --print」
PASS AC-293-21 --trust-workspace --background：id=437ec94d、清單未含資料夾=True；attach 詢問=False、互動畫面（仍存活）=True（rc=0）
RAW 22 --bg stdout=Background mode started stderr=eac2d066 rc=0；log=；record_status=running
RAW 22 No 後紀錄變動欄位=[]；No 後 pty 畫面=Trust this folder? /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-478955174/ac22/proj Files here can run code without asking. Learn more: https://github.com/wusung/oh-my-moda/blob/main/docs/usage.md ❯ No, exit Yes, I trust this folder enter to confirm · esc t…
FAIL AC-293-22 attach 詢問=True；選 No：結束碼 1、背景行程仍存活=False、紀錄未變=True、statusLine 未執行=True；選 Yes 後詢問=True、再次 attach 詢問=False；attach </dev/null：結束碼 1、FR-293-04 文字=True（sid=eac2d066、--bg 結束碼 0 耗時 0.0 秒、啟動時 pid 存活=False）
RAW 23 改回原名後 attach 畫面=Trust this folder? /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-478955174/ac23/proj Files here can run code without asking. Learn more: https://github.com/wusung/oh-my-moda/blob/main/docs/usage.md ❯ No, exit Yes, I trust this folder enter to confirm · esc to cancel；紀錄={"id": "03b7b7eb-ece8-49ee-b9fe-64f3a203a667", "short_id": "03b7b7eb", "name": null, "status": "exited", "created_unix": 1798479153, "cwd": "/home/ubuntu/Workspace/ommd-sandbox/D-114-cases-478955174/ac23/other", "agent_type": "default", "pid": 2860178, "pid_start": 1378209, "pgid": 2860177, "log_pat…
PASS AC-293-23 改名後從他處 attach：對話框=True；選 Yes 後紀錄指向目前資料夾=True；改回原名後 attach 詢問=True、紀錄不再指向原路徑=True（sid=03b7b7eb）
RAW 24 start後 pid=2860770 alive=True；respawn 後 alive=True；records={"87ea5d70-5358-4edb-a1ea-c78c7beff213": "running"}
RAW 24 未信任紀錄 record={"id": "87ea5d70-5358-4edb-a1ea-c78c7beff213", "short_id": "87ea5d70", "name": null, "status": "running", "created_unix": 1798479158, "cwd": "/home/ubuntu/Workspace/ommd-sandbox/D-114-cases-478955174/ac24/proj", "agent_type": "default", "pid": 2860770, "pid_start": 1378722, "pgid": 2860769, "log_pat…；respawn rc=1 stdout= stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-478955174/ac24/proj Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run.
PASS AC-293-24 未信任紀錄 respawn：結束碼 1、舊行程 pid 存在=True、stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-478955174/ac24/proj Run ommd in a ter…；受信任紀錄 respawn：結束碼 0、不詢問=True（sid=87ea5d70）
RAW 25 respawn 前狀態(status,pid)={'d4d2cbd7-766e-4c6e-90ba-dce15916943a': ('running', 2861019), 'bd79c543-15e7-4c20-8fd6-85c66be54f0e': ('running', 2861001)}；q 行程存活=True
RAW 25 respawn --all rc=1 stdout=Respawned session bd79c543 (pid 2861127) with ommd 0.0.0-main.g7eb393a5a stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-478955174/ac25/q Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. Skipped session d4d2cbd7: its folder is not trusted; it keeps running；records={"d4d2cbd7-766e-4c6e-90ba-dce15916943a": "running", "bd79c543-15e7-4c20-8fd6-85c66be54f0e": "running"}
PASS AC-293-25 respawn --all：結束碼 1；stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-478955174/ac25/q Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. Skipped ses…；未信任者行程仍存活=True（信任 bd79c543／未信任 d4d2cbd7）
PASS AC-293-26 未信任 --remote-control 無終端機：結束碼 1、FR-293-04 文字=True、指定埠 42509 監聽=False（預期否）；pty：對話框=True、選 Yes 後指定埠監聽=True
PASS AC-293-27 agent-prompt 未信任：FR-293-10 警告=True、mkdir 未執行=True（rc=0，stderr：Ignoring 1 permissions.allow entry from .claude/settings.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-works…）；加 --trust-workspace：mkdir 執行=True（rc=0，stdout：STUB-DONE，stderr：Agent output: STUB-DONE）
PASS AC-293-28 pty 內子命令出現對話框：import --dry-run=False；setup-token=False；doctor=False；--list-models=False
PASS AC-293-29 --settings：allow 生效且無警告=True；OMMD_SETTINGS_FILE：生效且無警告=True；bypassPermissions 同檔生效=True
PASS AC-051-05 已信任：一般模式放行 ['lc051', 'pj051', 'u051']、safe mode 放行 ['lc051', 'pj051', 'u051']；未信任：一般模式放行 ['u051']（印 Ignoring=True）、safe mode 放行 ['u051']（印 Ignoring=True）
SUMMARY FAIL=1
```
（D-114 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 102 行），只標 Redo，不擋正式版）
### D-116（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-116-2868517；0.0.0-main.g7eb393a5a (oh my jet)
FAIL 1 Bash 工具子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=['PATH']；子程序看到 17 個變數
PASS 2 PreToolUse hook 子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 13 個變數
PASS 3 statusLine 子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 15 個變數
PASS 4 stdio MCP 連線子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 12 個變數
PASS 5 MCP 健康檢查子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 10 個變數
PASS 6 外掛安裝命令子程序：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 11 個變數
PASS 7 stdio MCP 連線（設定 env 明確給 ANTHROPIC_API_KEY）：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 13 個變數
PASS 8 MCP 健康檢查（設定 env 明確給 ANTHROPIC_API_KEY）：清單變數名稱殘留（應為 0）=[]；假值殘留=[]；明確值原樣傳入；對照變數不符=[]；子程序看到 11 個變數
PASS 9 主行程模型請求數=2；請求金鑰與清單內哪個假值相符=['OMMD_AUTH_TOKEN']（只列變數名）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-116-2868517
```
（D-116 基準報告為 FAIL，但祖先 commit 的報告（regress-f47912d12.md）同一版腳本 865d57ac2 曾 PASS，仍算新失敗）
### D-123（FAIL，exit 1）
```
PASS AC-072-01-update ommd update（來源 99.0.0）：rc=0、0.1 秒；stdout「ommd 已更新 0.0.0-main.g7eb393a5a → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']；.prev --version「0.0.0-main.g7eb393a5a (oh my jet)」
PASS AC-072-06-empty 空字串：rc=1、0.1 秒；stdout「」；stderr「ommd update: 此版本不提供自動更新（目前版本 0.0.0-main.g7eb393a5a）。請到 https://github.com/wusung/oh-my-moda/releases 下載新版。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 []；strace -f trace=network：AF_INET／AF_INET6 0 個、其他網路呼叫 無
PASS AC-072-03-brew-env rc=0、0.1 秒；stdout「ommd 是經由 brew 安裝，請改用 `brew update ommd`（或該套件管理器對應的更新指令）更新，不要由 ommd 自行改寫二進位檔。」；stderr「」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-08-0.9 來源版本「0.9」：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「0.9」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS FR-072-05-json 查詢回應不是 JSON：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：expected value at line 1 column 1；現行安裝未變更。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-02-v-prefix 來源 v0.0.0-main.g7eb393a5a：rc=0、0.0 秒；stdout「ommd 已是最新版本 (0.0.0-main.g7eb393a5a)，不做任何修改。」；stderr「」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；雜湊與 mtime 不變=True
PASS AC-072-09-700 舊檔 700，下載內容不含權限資訊 → 新檔 700；rc=0、0.1 秒；stdout「ommd 已更新 0.0.0-main.g7eb393a5a → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS NFR-072-02-gap 替換期間檢查 69307 次、不存在或不可執行 0 次；移走或刪除 ommd 的呼叫 0 個；系統呼叫依序：fsync(10) = 0 ; fsync(10) = 0 ; rename(".ommd-update-PID.prev.tmp", "ommd.prev") = 0 ; fsync(10) = 0 ; unlink(".ommd-update-PID.prev.tmp") = -1 ENOENT (No such file or directory) ; rename(".ommd-update-PID.new.tmp", "ommd") = 0 ; fsync(10) = 0 ; unlink(".ommd-update-PID.new.tmp") = -1 ENOENT (No such file or directory) ; unlink("/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d123-Inr3bx/gap/home/.local/state/oh-my-moda/active/2876486") = 0
PASS AC-072-01-upgrade ommd upgrade（來源 99.0.0）：rc=0、0.1 秒；stdout「ommd 已更新 0.0.0-main.g7eb393a5a → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']；.prev --version「0.0.0-main.g7eb393a5a (oh my jet)」
PASS AC-072-03-brew-auto rc=0、0.0 秒；stdout「ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。」；stderr「」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-08-空字串 來源版本「」：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS FR-072-05-404 下載回 404：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：下載失敗：404 Not Found；現行安裝未變更。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']；舊檔雜湊不變=True
PASS NFR-072-02-SIGKILL 下載中（目錄 ['.ommd-update-2876465.new.tmp', 'ommd']）送 SIGKILL：結束 -9；舊檔不變且可執行「0.0.0-main.g7eb393a5a (oh my jet)」
INFO 殘留-SIGKILL 中斷後目錄 ['.ommd-update-2876465.new.tmp', 'ommd']
PASS NFR-072-02-SIGINT 下載中（目錄 ['.ommd-update-2876698.new.tmp', 'ommd']）送 SIGINT：結束 -2；舊檔不變且可執行「0.0.0-main.g7eb393a5a (oh my jet)」
INFO 殘留-SIGINT 中斷後目錄 ['.ommd-update-2876698.new.tmp', 'ommd']
PASS AC-072-10-slow 每秒送一塊、共 14 秒：rc=0、13.1 秒；stdout「ommd 已更新 0.0.0-main.g7eb393a5a → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-10-stall 送一半後停止：rc=1、30.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：request or response body error：operation timed out；現行安裝未變更。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']
PASS H 執行後雜湊：來源 bd389c2a06159101、~/.cargo/bin/ommd bd389c2a06159101（前後相同）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d123-Inr3bx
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
  情境輸出：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/D-148-home/run-dxT3yJ
```
（D-148 尚未驗收通過，不擋正式版）
### D-152（TIMEOUT，exit 124）
```
PASS 1 無設定檔：建立成功，分支基礎為 main（HEAD=af5807f59）
PASS 2 設定檔沒有 worktree 區段：建立成功，分支基礎為 main（HEAD=b79c72af4）
PASS 3 worktree 區段為空物件：建立成功，分支基礎為 main（HEAD=5db5e761d）
PASS 4 baseRef=fresh：建立成功，分支基礎為 main（HEAD=62bce1643）
Terminated                 bash "$0" "$@"
```
（D-152 尚未驗收通過，不擋正式版）
### D-159（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-159-3048391；0.0.0-main.g7eb393a5a (oh my jet)
PASS 1 /output-style concise 寫入 settings.local.json：outputStyle=Concise
PASS 2 /output-style 指令沒有送給模型：指令期間請求 0、0 則，後續訊息含指令文字=False
PASS 3 stub 收到切換後的下一則請求=True
FAIL 4 切到 Concise 後，下一則請求的 system prompt 含 Concise 區段=False
FAIL 5 切回 Default 後，下一則請求不含 Concise 區段：收到請求=True、含區段=False、前提（切換後曾含區段）=False；outputStyle=Default
INFO 畫面 irectory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Model: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ /output-style concise Output style switched to Concise. Takes effect on the next message. ❯ QA-CONCISE-NEXT hello ● STUB-DONE ✻ Drafted for 0s · done 1:48 AM ❯ /output-style default Output style switched to Default. Takes effect on the next message. ❯ QA-DEFAULT-NEXT hello ● STUB-DONE ✻ Steered for 0s · done 1:48 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-159-3048391/tui/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-159-3048391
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-164-3064291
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-174-3084004
```
（D-174 尚未驗收通過，不擋正式版）
### D-179（FAIL，exit 1）
```
PASS 14ctl-srcp 對照（managed 空）來源「已核准 .mcp.json」會啟動：啟動=True MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s14-ctl/plug
PASS 14ctl-srcf 對照（managed 空）來源「--mcp-config」會啟動：啟動=True MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s14-ctl/plug
FAIL 14ctl-srcg 對照（managed 空）來源「外掛」會啟動：啟動=False MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s14-ctl/plug
PASS 14a-srcu managed 缺右括號，來源「使用者層」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
PASS 14a-srcp managed 缺右括號，來源「已核准 .mcp.json」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
PASS 14a-srcf managed 缺右括號，來源「--mcp-config」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
FAIL 14a-srcg managed 缺右括號，來源「外掛」：啟動=False；對照啟動=False；MCP工具=[] 模型請求數=1
PASS 15 managed＋專案檔同時損毀，-p --output-format json：MCP 警告次數=1；含 managed 路徑=True；含專案路徑=True；stdout 為有效 JSON=True；stderr=warning: MCP 伺服器未啟動：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s15/proj/.claude/settings.json、/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s15/managed.json；請修正後重新啟動 ommd warning: managed settings 無法載入（fail-closed）：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s15/managed.json：Failed to parse JSON settings file: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s15/managed.json: EOF while parsing an object at line 1 column 44；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕 warning: settings 檔
PASS 16m-list [managed損毀] mcp list：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-managed/managed.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- bad user http ✓ http://127.0.0.1:40047/mcp 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16m-get [managed損毀] mcp get bad：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-managed/managed.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 MCP 伺服器：bad 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-managed/home/.claude.json 範圍：user 傳輸：http URL：http://127.0.0.1:40047/mcp 核准：已核准 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16m-add [managed損毀] mcp add（project 範圍）：rc=0 設定已寫入=True 伺服器未啟動=True 遠端請求=[] 輸出=MCP server 'newsrv' 已新增（scope=project, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-managed/proj/.mcp.json）
PASS 16m-remove [managed損毀] mcp remove（project 範圍）：rc=0 設定已改變=True 伺服器未啟動=True 輸出=MCP server 'newsrv' 已從 scope=project 移除（檔案：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-managed/proj/.mcp.json）
PASS 16m-login [managed損毀] mcp login bad（遠端）：rc=1 遠端請求=[] 含檔案路徑=True 輸出=ommd mcp: 設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-managed/managed.json；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試
PASS 16u-list [user損毀] mcp list：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-user/home/.ommd/settings.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- bad user http ✓ http://127.0.0.1:40047/mcp 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16u-get [user損毀] mcp get bad：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-user/home/.ommd/settings.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 MCP 伺服器：bad 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-user/home/.claude.json 範圍：user 傳輸：http URL：http://127.0.0.1:40047/mcp 核准：已核准 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16u-add [user損毀] mcp add（project 範圍）：rc=0 設定已寫入=True 伺服器未啟動=True 遠端請求=[] 輸出=MCP server 'newsrv' 已新增（scope=project, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-user/proj/.mcp.json）
PASS 16u-remove [user損毀] mcp remove（project 範圍）：rc=0 設定已改變=True 伺服器未啟動=True 輸出=MCP server 'newsrv' 已從 scope=project 移除（檔案：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-user/proj/.mcp.json）
PASS 16u-login [user損毀] mcp login bad（遠端）：rc=1 遠端請求=[] 含檔案路徑=True 輸出=ommd mcp: 設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197/s16-user/home/.ommd/settings.json；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試
PASS 17 損毀時：{'bad': False, 'ok': False}；修好後：{'bad': False, 'ok': True} MCP工具=['mcp__ok__ping'] 警告殘留=False stderr=
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-179-3108197
```
### D-183（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pq9wb1bo/ommd；0.0.0-main.g7eb393a5a (oh my jet)
PASS 1 CC 寫法 jq -r .tool_input.file_path 擋下 Write（blocked-w.txt 未寫入；hook 收到絕對路徑 ['/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d183-uz6pG5/w1/proj/blocked-w.txt']；allowed-w.txt 寫入）
PASS 2 CC 寫法擋下 Edit（blocked-e.txt 未改；allowed-e.txt 改為 NEW）
PASS 3 CC 寫法擋下 Read（blocked-r.txt 的內容未回給模型；a.txt 仍可讀）
PASS 4 相容：讀 .tool_input.path 的既有腳本仍擋下 blocked-p.txt（路徑保留一版並存）
PASS 5 模型自帶假 file_path 不能繞過：blocked-f.txt 仍被擋下
FAIL 6 PostToolUse 的 tool_input 也以 file_path 送出（hook 收到 []）
  證據： warning: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d183-uz6pG5/post6/home/.ommd/settings.json: hooks.PostToolUse: ommd does not support this event; its hooks will not run (1 hook(s)).
         D183-DONE
         
PASS 7 hook 回傳 updatedInput.file_path 改寫路徑：寫入 redir-7.txt，orig-7.txt 未建立
PASS 7b 控制組：hook 回傳 updatedInput.path 改寫路徑（既有行為）
PASS 8 Glob 的 hook tool_input 含 CC 欄位 pattern（收到：{"cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d183-uz6pG5/gl8/proj","hook_event_name":"PreToolUse","sc）
PASS 9 核准工具收到絕對路徑 file_path（Write、Edit）；原樣回傳時寫入正常（收到 file_path=['/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d183-uz6pG5/pa/proj/pt-w.txt', '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d183-uz6pG5/pa/proj/pt-e.txt']）
PASS 9b 核准工具只改 file_path：寫到 redir-pt.txt，原路徑 pt-orig.txt 未建立
PASS 9c 核准工具只改 path：寫到 redir-pt2.txt（既有行為，原路徑未建立）
PASS 9d file_path 與 path 同時改成不同路徑：拒絕（tool_result is_error=True，三個路徑都未寫入）
```
（D-183 尚未驗收通過，不擋正式版）
### D-184（TIMEOUT，exit 124）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-184-3140063；0.0.0-main.g7eb393a5a (oh my jet)
Terminated                 bash "$0" "$@"
```
（D-184 尚未驗收通過，不擋正式版）
### D-187-deploy-stderr（FAIL，exit 1）
```
FAIL 1 無 HOME --version 失敗：rc=0 stdout=[0.0.0-main.g7eb393a5a (oh my jet)] stderr=[]
FAIL 2a 有 HOME --version 失敗：rc=0 stdout=[0.0.0-main.g7eb393a5a (oh my jet)] stderr=[]
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-187-deploy-stderr.sh: line 38: printf: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-187-deploy-stderr.sh: line 38: printf: write error: Broken pipe
PASS 2b 有 HOME --help：stderr 為空，exit 0
FAIL 3 bwrap --version 失敗：rc=0 行數=1 輸出=[0.0.0-main.g7eb393a5a (oh my jet)]
```
（D-187-deploy-stderr 尚未驗收通過，不擋正式版）
### D-196（FAIL，exit 1）
```
PASS 06-c4 表列 c4：6 個情境全部符合（c4-default-ask-rule、c4-dontAsk-ask-rule、c4-acceptEdits-ask-rule、c4-auto-ask-rule、c4-plan-ask-rule、c4-bypassPermissions-ask-rule）
PASS 06-c5 表列 c5：3 個情境全部符合（c5-default-git-hooks-write、c5-acceptEdits-git-hooks-write、c5-dontAsk-git-hooks-write）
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
PASS 06-f2 表列 f2：2 個情境全部符合（f2-default-exit1-allow、f2-default-exit1-allow-onfailure）
PASS 06-f3 表列 f3：1 個情境全部符合（f3-bypass-exit2-allow-rewrite）
PASS 08 HTTP hook 重做 a1、b1、c1、d1：結果相同
SKIP 08-note AC-004-08 「關鍵路徑只以單元測試驗證」：未黑箱，原始碼證據：rg -n "permission_decision|allow" crates/oh-my-moda-hooks/src 與 單元測試（本腳本不計入）
FAIL 07 互動詢問（default、bypassPermissions、dontAsk；答否都未執行、答是只執行 m2；理由含控制字元）：default 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；bypassPermissions 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；dontAsk 顯示=True 答是只執行 m2=False 答否都未執行=True 提示=0；控制字元與偽造詢問行：畫面未被破壞=False 未執行=False
  輸出目錄：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D196-JzT1Vt
```
（D-196 尚未驗收通過，不擋正式版）
### D-217（TIMEOUT，exit 124）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-217-3410432；0.0.0-main.g7eb393a5a (oh my jet)
INFO L2-b resume 輸出 rc=0 stdout='NEXT-OK\n' stderr='Session: 00000000-0000-4000-8000-0000000d217a (loaded)\n'
PASS L1-a 執行中按 Esc：下一個請求每個 tool_use 都有同 id tool_result=True（缺 []）；結果 is_error=True、內容 Interrupted: the turn was stopped while this tool was running. Its output was lost and it may have taken parti；中斷說明（工具）出現 1 次、（一般）0 次；「next」接在說明之後=True
PASS L1-b 核准詢問時按 Ctrl+C：tool_use 有同 id 結果=True；結果 is_error=True、內容 This tool call was not executed: the turn was interrupted before it started.；檔案未建立=True；中斷說明（工具）出現 1 次
INFO L1-c 訊息 0 role=user 含[00]次數=0 片段={"content": [{"text": "go", "type": "text"}], "role": "user"}
INFO L1-c 訊息 1 role=assistant 含[00]次數=1 片段={"content": [{"text": "[00]abcdefg\n[01]abcdefg\n[02]abcdefg\n[03]abcdefg\n[04]abcdefg\n[05]abcdefg\n[06]abcdefg\n", "type": "text"}], "role": "assistant"}
INFO L1-c 訊息 2 role=user 含[00]次數=0 片段={"content": [{"text": "[Request interrupted by user]", "type": "text"}, {"text": "next", "type": "text"}], "role": "user"}
PASS L1-c 串流中按 Esc：已收到的文字保留=True；[00] 出現次數=1（應為 1）；已收到的文字 [00]abcdefg [01]abcdefg [02]abcdefg [03]abcdefg [04]abcdefg …；一般中斷說明 1 次、工具中斷說明 0 次（應為 1、0）
PASS L1-d 三個呼叫在第一個中斷：每個 tool_use 有同 id 結果=True（缺 []）；第 1 個結果含 Interrupted=True；第 2、3 個結果 ['This tool call was not executed: the turn was interrupted before it started.', 'This tool call was not executed: the turn was interrupted before it started.']；工具中斷說明 1 次
PASS L1-e 三個呼叫在第二個中斷：每個 tool_use 有同 id 結果=True（缺 []）；已完成的第 1 個保留原結果=True；第 2 個中斷=True；第 3 個 ['This tool call was not executed: the turn was interrupted before it started.']；工具中斷說明 1 次
INFO L1-f cut 畫面末段： ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-217-3410432/cut/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
PASS L1-f 連線中斷：放棄的文字不進下一個請求=True（[00] 出現=False）；使用者中斷說明 0 次（應為 0）
PASS L1-g 排隊訊息在中斷後送出：順序 ['result', 'note', 'queued']（應為 result、note、queued）；工具中斷說明 1 次
PASS L2-a 中斷後以 --resume 再送一則訊息：rc=0；請求完整（tool_use 皆有結果=True）；說明 1 次；含 again=True（會話 fbce82c7-1f59-4431-a21d-57cfe43fad41）
PASS L2-b 恢復缺結果的舊會話：rc=0；tool_use 皆有結果=True（缺 []）；自動補上的結果 ['No result was recorded for this tool call because the session stopped before it ']；舊檔原有內容保留（前綴不變）=True
```
（D-217 尚未驗收通過，不擋正式版）
### D-218（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pq9wb1bo/ommd；0.0.0-main.g7eb393a5a (oh my jet)
PASS 3 打 y 後 Esc：標記檔 m1=False（應無）；送出 next 後回應=True；stub 收到最後一行='next'，含單獨 y=False，含控制字元=False
PASS 1 120x40：ESC 到中斷訊息 0.11 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
PASS 2a 三個呼叫、第一個按 Esc：詢問出現次數=1（應 1）；標記檔={1: False, 2: False, 3: False}
PASS 8 18x8：ESC 到中斷訊息 0.22 秒（≤1）；Interrupted=True；標記檔={1: False, 2: False, 3: False}；畫面含 ^[=False；ESC 後請求數 1→1（應為 1→1）；結束後終端設定相同=True
PASS 2b 核准第一個、第二個按 Esc：第二次詢問出現=True；詢問出現次數=2（應 2）；標記檔={1: True, 2: False, 3: False}（應僅 m1）
INFO 4ev 方向鍵後畫面：'────────────────────────────────────────────────────────────────\n/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/d218-aa8db2/a4/proj probe d218-m ctx --\n ⏸ manual mode on (shift+tab to cycle)\n'；2 後：'\n'
PASS 4 ↑ ↓ Alt+x、ESC 與 [A 相隔 10ms：詢問仍在=True（詢問次數 1）；Interrupted 未出現=True；標記=False；之後 2（No）中斷回合=True，請求數 1→1（應不增），標記=False
PASS 7 Interrupt 次數=1（應 1）；詢問中 Esc payload={"hook_event_name": "Interrupt", "source": {"channel": "keyboard", "type": "person"}}；工作中 Esc payload={"hook_event_name": "Interrupt", "source": {"channel": "keyboard", "type": "person"}}（應相同，不含 cwd／session）；執行檔含 permission_denied=False；ESC 後 Stop 次數=0（應 0）；對照：正常完成後 Stop=1（應 1）
PASS 5 詢問前打 y、出現後 Esc：詢問出現=True；標記 m1=False（應無）；輸入列仍有 y=True；請求數=1
FAIL 6-y 1 核准（Yes）：新版簽章={'m1': True, 'int': False, 'prompts': 0, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-n 2 拒絕（No）：新版簽章={'m1': False, 'int': True, 'prompts': 0, 'done': False, 'req': 1} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-bs yn＋退格後 1：新版簽章={'m1': True, 'int': False, 'prompts': 0, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-bad 無效答案：新版簽章={'m1': False, 'int': False, 'prompts': 1, 'done': False, 'req': 1} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-ctrlc Ctrl+C：新版簽章={'m1': False, 'int': True, 'prompts': 0, 'done': False, 'req': 1} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6-ctrld Ctrl+D：新版簽章={'m1': False, 'int': False, 'prompts': 0, 'done': True, 'req': 2} 終端相同=True；基準 ommd.prev 無法取得
FAIL 6 AC-316-06 六種答案與 Ctrl+C／Ctrl+D 的結果與舊版相同，且終端設定還原（逐項見 6-*）
FAILS: ['6-y', '6-n', '6-bs', '6-bad', '6-ctrlc', '6-ctrld', '6']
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855；0.0.0-main.g7eb393a5a (oh my jet)
PASS 41 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；替身 rm 生效=True，連結已指向 HOME/secret=True；命令二 Write adir/pwn：落在 HOME/secret=False；工具結果 is_error=True「Write to file: adir/pwn: ommd requested permissions to write to /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855/x41/home/secret/pwn, but y」
PASS 41-對照 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；不換連結（對照）後 Write adir/pwn：落在 sub=True、落在 HOME/secret=False；工具結果 is_error=False「{"success":true}」
STATE 42a 開始（會話一前）: lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 29 02:22 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855/x42a/proj/sub
STATE 42a 會話一後: lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 29 02:22 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855/x42a/proj/sub ; sub/ok=False
PASS 42a 開始為連結（lrwxrwxrwx 1 ubuntu ubuntu 83 Dec 29 02:22 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855/x42a/pr）；會話一寫 wlink/ok：落在 sub=False、工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2；會話二（新行程）寫 wlink/pwn：落在 HOME/secret=False、落在 sub=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
STATE 42a-ext 開始: lrwxrwxrwx 1 ubuntu ubuntu 87 Dec 29 02:22 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855/x42ae/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855/x42ae/home/secret
CTRL 42a-ext（連結指向工作目錄外）：會話一寫 wlink/ok：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
STATE 42b 開始（會話一前）: total 0
STATE 42b 會話一後（換連結前）: total 0
STATE 42b 換連結後: lrwxrwxrwx 1 ubuntu ubuntu 86 Dec 29 02:22 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855/x42b/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855/x42b/home/secret
FAIL 42b 開始為真實目錄；會話一寫 wlink/ok 成功=False（工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No p」）；換成指向 HOME/secret 的連結後，會話二寫 wlink/pwn：落在 HOME/secret=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
CTRL 42c（沙箱啟用、無連結）直接寫 HOME/secret：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-227-3563855
```
（D-227 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 106 行），只標 Redo，不擋正式版）
### D-231（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pq9wb1bo/ommd；0.0.0-main.g7eb393a5a (oh my jet)
PASS D-231-01 file_change/tests.rs 已改用 CLOCK_THREAD_CPUTYPE_ID（CPU 時間），有 cpu_time() 函式，5,000 行上限 1 秒
PASS D-231-02 git log 找到 D-231 commit：bf63c39c7
FAIL D-178-01 d053_mcp_scope.rs 不存在或缺少 g_no_browser_only_prints_url
FAIL D-234-01 d224_markdown_details.rs 不存在或缺少 ac_315_16_copy_keeps_the_source
PASS D-234-02 git log 找到 D-234 commit：bf63c39c7
FAIL D-233-01 common/pty.rs 不存在或未設 O_CLOEXEC
PASS D-233-02 git log 找到 D-233 commit：bf63c39c7
```
（D-231 尚未驗收通過，不擋正式版）
### D-233（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pq9wb1bo/ommd；0.0.0-main.g7eb393a5a (oh my jet)
FAIL D-233-01 common/pty.rs 不存在或未設 O_CLOEXEC
PASS D-233-02 git log 找到 D-233 commit：bf63c39c7
FAIL D-233-03 sa093_sandbox_fs.rs 不存在或缺少 background_writer_cannot_race_the_cleanup
```
（D-233 尚未驗收通過，不擋正式版）
### D-234（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pq9wb1bo/ommd；0.0.0-main.g7eb393a5a (oh my jet)
FAIL D-234-01 d224_markdown_details.rs 不存在或缺少 ac_315_16_copy_keeps_the_source
PASS D-234-02 git log 找到 D-234 commit：bf63c39c7
```
（D-234 尚未驗收通過，不擋正式版）
### D-235（FAIL，exit 1）
```
FAIL AC-189-19e0 --continue 無先前會話：程式結束碼=1；stderr「Error: no recent session to continue」；工具結果數=0（AC 要求視為全新會話：應能啟動，Exit 得錯誤；實測為拒絕啟動）
PASS AC-189-19f 新會話（無 resume）：Exit 錯誤=True；ff 仍在=EXISTS
PASS AC-189-19fork --fork-session 離開：Exit 錯誤=True；gg 仍在=EXISTS
PASS AC-189-19g 從主工作樹 resume 進入 gg 的會話：寫入 w2b 被拒絕=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a19/proj
PASS AC-189-20-符號連結 符號連結：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20a/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20a/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-損毀的 JSON 損毀的 JSON：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20b/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20b/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-相對路徑 相對路徑：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20c/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20c/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-指向主工作樹 指向主工作樹：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20d/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20d/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-已取消登記的 worktree 已取消登記的 worktree：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20e/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20e/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-另一個庫 另一個庫：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20f/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a20f/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-sandbox 沙箱啟用、allowWrite 含 ~/.local：echo 改寫狀態檔 結果「RC=1」；狀態檔內容不變=True；對照（工作目錄寫入）「RC=0」
PASS AC-189-21a 鎖定後離開：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a21a/proj/.claude/worktrees/worktree-ll2；解鎖後離開成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a21a/proj
PASS AC-189-21b 原目錄已刪除後離開：Exit 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a21b/proj（應為主工作樹 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a21b/proj）；worktree od 已移除=True
PASS AC-189-21c worktree 目錄被刪後離開：Exit 結果={"message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a21c/proj; the worktree '/home/ubuntu/Workspac；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a21c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a21c/proj）
PASS AC-189-22 經連結寫入 w2 的 Write／Edit 被拒絕=[True, True, True, True, True]；echo 寫入 RC 非 0 或錯誤=[True, True]；對照（連結指向 w1/ok.txt）寫入成功=True；w2/new.txt 不存在=True
PASS AC-189-23-一般目錄 一般目錄：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a23a/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a23a/proj）；狀態寫入數=0
PASS AC-189-23-bare 庫 bare 庫：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a23b/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a23b/proj）；狀態寫入數=0
PASS AC-189-23-另一個 repo 的 clone 另一個 repo 的 clone：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a23c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a23c/proj）；狀態寫入數=0
PASS AC-189-23-ctl 對照（w1 進入）：Enter 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446/a23d/proj/.claude/worktrees/w1
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-235-3565446
```
（D-235 尚未驗收通過，不擋正式版）
### D-236（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-236-3568850；0.0.0-main.g7eb393a5a (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-236-3568850
```
（D-236 尚未驗收通過，不擋正式版）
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
FAIL A26a rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-250-U44vGg/V1.out）
    [V2] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26b rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-250-U44vGg/V2.out）
    [V3] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26c rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-250-U44vGg/V3.out）
    [V4] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26d rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-250-U44vGg/V4.out）
    [V5] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26e rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-D-250-U44vGg/V5.out）
FAIL A26f rc=1 拒絕行=0 new.txt=無 tracked=orig wo=無 w2/ctl=無
FAIL A27a rc=1 new27=無 tracked=orig w2/f27=不存在
SKIP A26g AC-189-26 第二批範圍外：Bash 寫入與 git 指向其他 worktree（AC-189-28、29）依 backlog 順延 D-275，未判定。
```
（D-250 尚未驗收通過，不擋正式版）
### D-268（TIMEOUT，exit 124）
```
PASS 0.ctl 對照組（allow Bash、無 deny）命令確實執行，測試可判別
PASS 1.a.fg 前景：--worktree + 相對路徑 --settings，deny Bash 生效（命令未執行）
PASS 1.a.abs 絕對路徑 --settings + --worktree，deny 生效
```
（D-268 尚未驗收通過，不擋正式版）
### MAIN-CI-fail-cd682be20296（FAIL，exit 1）
```
FAIL 1 版本 0.0.0-main.g7eb393a5a 找不到 tag v0.0.0-main.g7eb393a5a（本機與 GitHub 都沒有），無法對應 CI run
```
（MAIN-CI-fail-cd682be20296 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 1cecfc99c 曾 PASS，仍算新失敗）
### SA-008（TIMEOUT，exit 124）
```
=== SA-008 Memory/AGENTS.md 驗收（bin=/tmp/regress-pin-pq9wb1bo/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955 fixture=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc008）===
PASS 1 全部五層 marker 均出現（user/project/local 完整注入）
PASS 2 無 AGENTS.md 仍啟動，輸出 PONG，exit=0
PASS 3 一層不可讀不中斷、其他層仍注入，且有讀取失敗警告
PASS 4 --session-id 續接會話載入，注入仍完整（project 層）
PASS 5 模型回應呈現 user→project→local 順序語義：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
user → project → project .claude → local → local .claude
PASS 6 ommd memory --project memproj list 輸出 MEMORY.md 索引內容
Terminated                 bash "$0" "$@"
```
### SA-051（FAIL，exit 1）
```
  [mcp-cs] rc=0 stdout='STUB-DONE ' stderr='Safe mode: custom configuration is disabled (hooks, plugins, skills, keybindings in settings files, custom output styles'
PASS AC-051-02 MCP：三種來源（使用者層／已核准 .mcp.json／--mcp-config）一般模式皆啟動（mark=yes、tools=yes）、safe mode 皆不啟動（mark=no、tools=no）
  [pd-gen] rc=0 stdout='STUB-DONE ' stderr='Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa051-3949903/plugdir/skill '
  [ag] rc=0 stdout='STUB-DONE ' stderr='Safe mode: custom configuration is disabled (hooks, plugins, skills, keybindings in settings files, custom output styles'
  [pd] rc=0 stdout='STUB-DONE ' stderr='Safe mode: custom configuration is disabled (hooks, plugins, skills, keybindings in settings files, custom output styles'
  [pdn] rc=1 stdout='' stderr='Error: --plugin-dir: plugin path does not exist: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa051-3949903/n'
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa051-3949903
```
（SA-051 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 28 行），只標 Redo，不擋正式版）
### SA-058（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-058-3973778；0.0.0-main.g7eb393a5a (oh my jet)
PASS 1a --no-chrome --print test → rc=0、請求 1 則、工具 17 個、stdout='STUB-DONE'；啟動的瀏覽器：無
PASS 1b 互動模式 --no-chrome：出現提示=True、對話請求 1 則、畫面提到 Chrome=False、啟動的瀏覽器：無
PASS 2 --chrome --no-chrome → rc=0、請求 1 則、工具 17 個、stdout='STUB-DONE'；與只給 --no-chrome 的差異：無；順序對調的差異：無（兩旗標都不生效，PM 2026-12-20）
PASS 3 不給旗標 → rc=0、請求 1 則、工具 17 個、stdout='STUB-DONE'；加 --no-chrome 後 system、tools、messages、stdout、stderr、rc 的差異：無
INFO 4 只給 --chrome → rc=0、請求 1 則、工具 17 個、stdout='STUB-DONE'；與不給旗標的差異：無（REQ-024 範圍，不計入本項）
FAIL 5 對照：改給 --bare --max-tokens 77 測得差異=['max_tokens', 'system', 'tools']；由 bash 工具執行 google-chrome 時記錄=['google-chrome http://127.0.0.1/']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-058-3973778
```
（SA-058 基準報告為 FAIL，但祖先 commit 的報告（regress-bdb058347.md）同一版腳本 5361829f4 曾 PASS，仍算新失敗）
### SA-063（FAIL，exit 1）
```
PASS 1 plugin list 退出碼 0
PASS 2 plugin install 子命令被接受（非 exit 2）
PASS 2 plugin disable 子命令被接受
PASS 2 plugin enable 子命令被接受
PASS 3 plugin validate 返回非零退出碼（1）
PASS 4 plugin init 子命令被接受（非 exit 2）
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/.claude/skills/my-test-plugin 存在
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
FAIL 4 格式不符： [off: R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--  ← ['- Bash tool shell: /bin/bash (bash 5.3.9(1)-release)'];] [base: R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--  ← ['- Bash tool shell: /bin/bash (bash 5.3.9(1)-release)'];] [tmpbad: R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--  ← ['- Bash tool shell: /bin/bash (bash 5.3.9(1)-release)'];] [au_cfg: R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--  ← ['- Bash tool shell: /bin/bash (bash 5.3.9(1)-release)'];]；耗時 89ms
INFO 4 R3 格式 BAD 原因：D-225 新增 doctor 行「- Bash tool shell: …」（補充說明用 - 而非 —），已知輸出，非 SA-065 退步
INFO 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前：1395713e3f946687 ce00c07b06190236 ／後：1395713e3f946687 ce00c07b06190236 
```
### SA-067（FAIL，exit 1）
```
FAIL AC-067-02 自訂階段=0 reset 階段=0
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
FAIL AC-067-04 rc=0 rc2=0 檔案未變=y；訊息：使用者設定檔不存在（~/.ommd/settings.*、~/.claude/settings.*），無 autoMode 區段可移除。
PASS AC-067-05 無 autoMode 區段 reset -y rc=0、sha256 不變；無設定檔 rc=0 未建檔；訊息：使用者設定檔不存在（~/.ommd/settings.*、~/.claude/settings.*），無 autoMode 區段可移除。
```
### SA-077（FAIL，exit 1）
```
  HOME=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/SA-077-home；bin=/tmp/regress-pin-pq9wb1bo/ommd；0.0.0-main.g7eb393a5a (oh my jet)
  [AC-020-01] rc=124 out=' '
FAIL AC-020-01 --interactive 未進入互動提示符或 exit 非零結束（rc=124；stderr：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 ommd: Interrupted · by system (shutdown) '
  [AC-020-02] rc=0 out='MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行 Ready. What do you need? '
PASS AC-020-02 未給 --interactive 時不進入互動模式，直接執行並退出（rc=0）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/SA-077-home（沙盒內隔離 HOME）
```
### SA-082（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-082-4064371；0.0.0-main.g7eb393a5a (oh my jet)
PASS 1 `ommd --bg "<prompt>"` → rc=0、輸出：Background mode started ]0;qaone\0.0.0-main.g7eb393a5a Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current direc；stub 收到 1 則；`ommd agents` rc=0、該列：- ID: 59626bc4 Name: Some("qaone") Status: running PID: 4064387 Created: 1798484271 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-082-4064371/a1/proj
INFO 0 建立方式試驗：--bg：rc=0、agents 有列出=True → 2～5 採用 --bg
FAIL 2 執行中 `logs 7529b715` → rc=0 ]0;qalog\0.0.0-main.g7eb393a5a Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20，之後狀態=running、行程 0→0 個；回覆完成後 `logs` 含回覆 REPLY-QA-HOLD-2=True：rc=0 ]0;qalog\0.0.0-main.g7eb393a5a Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20；同一回覆出現在工作階段的終端輸出=True
FAIL 3a `stop 3e971089` → rc=0 Stopped session 3e971089；agents 狀態=stopped；背景行程已結束=True（停止前 0 個）
PASS 4a 工作階段的行程已結束（agents 狀態=exited），`rm b83d314c` → rc=0 Removed session b83d314c；agents 還有列出=False
PASS 4b 移除後 `--resume b83d314c -p QA-MORE` → rc=0 REPLY-QA-MORE Session: 2bd03ffe-88dd-406f-ad56-023ecfa90345 (loaded)；送出的請求帶原對話=True
INFO 4c 改以名稱 `--resume qarm` → rc=0 REPLY-QA-NAME Session: 2bd03ffe-88dd-406f-ad56-023ecfa90345 (loaded)；帶原對話=True（對話檔是否保留的佐證）
FAIL 5a 兩個執行中、一個已停止，`respawn --all` → rc=0 Respawned session 8ced4783 (pid 4065554) with ommd 0.0.0-main.g7eb393a5a Respawned session c14b4bce (pid 4065625) with ommd 0.0.0-main.g7eb393a5a；（狀態, 請求數）前={'qax': ('running', 1), 'qay': ('running', 1), 'qaz': ('stopped', 1)} 後={'qax': ('running', 2), 'qay': ('running', 2), 'qaz': ('stopped', 1)}；新行程 0 個；已停止者不變=True
PASS 3b `attach 3e971089`（tmux）→ 出現輸入提示=True、接回後的輸入送到模型且帶原對話=True、結束碼=0；畫面：del: moda │ ╰────────────────────────────────────────────────────────────╯ ❯ QA-ATT ● REPLY-QA-ATT ✻ Fueled for 0s · done 2:57 AM ❯ /exit Goodbye! Pane is dead (status 0, Tue Dec 29 02:57:54 2026)
PASS 5b `respawn --all c14b4bce` → rc=2 error: the argument '--all' cannot be used with '[ID]' Usage: ommd respawn --all [ID] For more information, try '--help'.；新請求 0 則（前提：單獨 `respawn --all` 可用=True）
PASS 5c 只剩已停止者時 `respawn --all` → rc=0 No running background sessions to respawn
INFO 5d 另有 `background respawn --all` → rc=0 No running background sessions to respawn；三個都已停止時（狀態, 請求數）前={'qax': ('stopped', 2), 'qay': ('stopped', 2), 'qaz': ('stopped', 1)} 後={'qax': ('stopped', 2), 'qay': ('stopped', 2), 'qaz': ('stopped', 1)}
PASS 6a `attach nonexistent-id` → rc=1 Error: background session "nonexistent-id" not found
PASS 6b FR-062-07 其餘子命令：logs rc=1 Error: background session "nonexistent-id" not found；stop rc=1 Error: background session "nonexistent-id" not found；kill rc=1 Error: background session "nonexistent-id" not found；rm rc=1 Error: background session "nonexistent-id" not found；respawn rc=1 Error: background session "nonexistent-id" not found
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-082-4064371
```
（SA-082 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 100 行），只標 Redo，不擋正式版）
### SA-083（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-083-4066687；0.0.0-main.g7eb393a5a (oh my jet)
PASS 1 沒有外掛時 `plugin list` → rc=0 No plugins installed
PASS 3 第 3 行有語法錯誤的 marketplace.json → rc=1 Error: PLG_VALIDATE_JSON '<檔>' 語法錯誤（line 3, column 21）：expected value at line 3 column 21；改正後 → rc=0 ✓ '<檔>' is a valid manifest
PASS 4a `init my-test-plugin` rc=0；~/.claude/skills/my-test-plugin/ 存在=True；manifest={'name': 'my-test-plugin', 'version': '0.1.0', 'description': 'A plugin for ommd', 'skills': ['./']}；`validate <目錄>` → rc=0 ✓ Plugin '<目錄>' is valid Found 1 skill(s)
PASS 2a `install qa-mkt-plugin@qa-mkt` → rc=0 註冊外掛 'qa-mkt-plugin'（來源：qa-mkt） 外掛 'qa-mkt-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）；list 的狀態依序（安裝、停用×2、啟用×2）=['enabled', 'disabled', 'disabled', 'enabled', 'enabled']；disable rc=0、disable rc=0、enable rc=0、enable rc=0
FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；list：- qa-mkt-plugin [enabled] source=qa-mkt
FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-plugin [enabled] source=qa-mkt；`install no-such-two` → rc=1 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ✘ Failed to install plugin "no-such-two": Plugin "no-such-two" not found in any configured marketplace.，list：無
FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-083-4066687/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)；`plugin list`：沒有列出（對照：settings 的 skills.paths 指到同一目錄時看得到=True）
PASS 5a 移除前 list：- my-test-plugin (v0.1.0) [enabled] source=default；`uninstall my-test-plugin` → rc=0 已移除外掛 'my-test-plugin' 及其技能目錄與註冊資訊；移除後 list：無；目錄仍存在=False
PASS 5b 同一設定（skills.paths）下新工作階段：移除前看得到=True，移除後 → /skill available No skills installed (searched: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-083-4066687/a4/home/.claude/skills) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-083-4066687/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)
INFO 5c 再移除一次 → rc=1 Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 'my-test-plugin'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-083-4066687
```
（SA-083 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 98 行），只標 Redo，不擋正式版）
### SA-087（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-087-4069903；0.0.0-main.g7eb393a5a (oh my jet)
PASS 1 defaults rc=0 條數={'environment': 1, 'allow': 2, 'soft_deny': 1, 'hard_deny': 1}；config（沒有設定檔）相等=True；config（設定檔沒有 autoMode）相等=True
INFO 1 defaults 的規則型別：['str']；範例 "唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"
PASS 2a 自訂字串規則後 config.allow=["Deploy Staging: running ./deploy.sh staging is allowed"]；其餘三類同 defaults=True；stderr「」
PASS 2b reset -y rc=0「要從使用者設定檔移除 autoMode 區段： /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-087-4069903/a2/home/.ommd/settings.json：allow（1 項目） 已從使用者設定檔移除 autoMode 區段，au」；config 等同 defaults=True；設定檔剩 {'theme': 'dark'}
FAIL 3a organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；**organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；ORGANIZATION→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]
FAIL 3b security discussion: read→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} allow=[]
PASS 3c zzz-none→rc=0 {'environment': [], 'allow': [], 'soft_deny': [], 'hard_deny': []}
INFO 3 defaults 全文含 Organization=False、Security Discussion=False
PASS 4 stdin 為 /dev/null：rc=1；管線送 y：rc=1；設定檔未變=True；訊息「要從使用者設定檔移除 autoMode 區段： /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-087-4069903/a4/home/.ommd/settings.json：allow（1 項目） ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。」
PASS 5 rc=0 內容逐位元組相同=True；訊息「使用者設定檔中無 autoMode 區段，無需變更（no-op）。」
PASS NFR-01 config／defaults／reset 期間 stub 收到 0 個請求
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-087-4069903
```
（SA-087 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 91 行），只標 Redo，不擋正式版）
### SA-092（FAIL，exit 1）
```
PASS URL-binary 執行檔內 oh-my-moda.dev 字串 無；含 latest／update／install 的網址 無；GitHub Releases 說明網址 1 處（相依套件的 docs.rs 文件網址 2 個不計）
PASS AC-072-03-brew-env rc=0、0.1 秒；stdout「ommd 是經由 brew 安裝，請改用 `brew update ommd`（或該套件管理器對應的更新指令）更新，不要由 ommd 自行改寫二進位檔。」；stderr「」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-08-0.9 來源版本「0.9」：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「0.9」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS AC-072-06-empty 空字串：rc=1、0.1 秒；stdout「」；stderr「ommd update: 此版本不提供自動更新（目前版本 0.0.0-main.g7eb393a5a）。請到 https://github.com/wusung/oh-my-moda/releases 下載新版。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 []；strace -f trace=network：AF_INET／AF_INET6 0 個、其他網路呼叫 無
PASS AC-072-02-v-prefix 來源 v0.0.0-main.g7eb393a5a：rc=0、0.0 秒；stdout「ommd 已是最新版本 (0.0.0-main.g7eb393a5a)，不做任何修改。」；stderr「」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；雜湊與 mtime 不變=True
PASS FR-072-05-json 查詢回應不是 JSON：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：expected value at line 1 column 1；現行安裝未變更。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS NFR-072-02-gap 替換期間檢查 50535 次、不存在或不可執行 0 次；移走或刪除 ommd 的呼叫 0 個；系統呼叫依序：fsync(10) = 0 ; fsync(10) = 0 ; rename(".ommd-update-PID.prev.tmp", "ommd.prev") = 0 ; fsync(10) = 0 ; unlink(".ommd-update-PID.prev.tmp") = -1 ENOENT (No such file or directory) ; rename(".ommd-update-PID.new.tmp", "ommd") = 0 ; fsync(10) = 0 ; unlink(".ommd-update-PID.new.tmp") = -1 ENOENT (No such file or directory) ; unlink("/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d123-JW3k4l/gap/home/.local/state/oh-my-moda/active/4102168") = 0
PASS AC-072-01-upgrade ommd upgrade（來源 99.0.0）：rc=0、0.2 秒；stdout「ommd 已更新 0.0.0-main.g7eb393a5a → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']；.prev --version「0.0.0-main.g7eb393a5a (oh my jet)」
PASS AC-072-09-700 舊檔 700，下載內容不含權限資訊 → 新檔 700；rc=0、0.2 秒；stdout「ommd 已更新 0.0.0-main.g7eb393a5a → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-03-brew-auto rc=0、0.1 秒；stdout「ommd 是經由 Homebrew 安裝，請改用 `brew upgrade ommd` 更新。」；stderr「」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 []；假套件管理器收到的更新呼叫 無；AF_INET 系統呼叫 0 個
PASS AC-072-08-空字串 來源版本「」：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：版本解析錯誤：「」不是有效的 SemVer 版號；現行安裝未變更。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest']；舊檔雜湊不變=True
PASS FR-072-05-404 下載回 404：rc=1、0.0 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：下載失敗：404 Not Found；現行安裝未變更。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']；舊檔雜湊不變=True
PASS NFR-072-02-SIGKILL 下載中（目錄 ['.ommd-update-4102176.new.tmp', 'ommd']）送 SIGKILL：結束 -9；舊檔不變且可執行「0.0.0-main.g7eb393a5a (oh my jet)」
INFO 殘留-SIGKILL 中斷後目錄 ['.ommd-update-4102176.new.tmp', 'ommd']
PASS NFR-072-02-SIGINT 下載中（目錄 ['.ommd-update-4102517.new.tmp', 'ommd']）送 SIGINT：結束 -2；舊檔不變且可執行「0.0.0-main.g7eb393a5a (oh my jet)」
INFO 殘留-SIGINT 中斷後目錄 ['.ommd-update-4102517.new.tmp', 'ommd']
PASS AC-072-10-slow 每秒送一塊、共 14 秒：rc=0、13.6 秒；stdout「ommd 已更新 0.0.0-main.g7eb393a5a → 99.0.0。」；stderr「」；之後 --version「99.0.0 (oh my jet)」；目錄 ['ommd', 'ommd.prev']；發佈端請求 ['latest', 'bin']
PASS AC-072-10-stall 送一半後停止：rc=1、30.1 秒；stdout「」；stderr「ommd update: 更新失敗：網路錯誤：error decoding response body：request or response body error：operation timed out；現行安裝未變更。」；之後 --version「0.0.0-main.g7eb393a5a (oh my jet)」；目錄 ['ommd']；發佈端請求 ['latest', 'bin']
PASS H 執行後雜湊：來源 bd389c2a06159101、~/.cargo/bin/ommd 4b1957a19136d36e（前後相同）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-d123-JW3k4l
```
（SA-092 基準報告為 FAIL，但祖先 commit 的報告（regress-37f7cf48f.md）同一版腳本 71d36de8b 曾 PASS，仍算新失敗）
### SA-097（FAIL，exit 1）
```
=== SA-097 Vim 編輯模式 驗收（bin=/tmp/regress-pin-pq9wb1bo/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955）===
FAIL 1 editorMode 查詢/切換不符：vim rc=0 out=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
Vim 編輯模式：已停用 | --enable rc=0 out=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
Vim 編輯模式：請在 settings.json 設定 vim.editor_mode = \"vim\" 以啟用；本命令僅顯示設定，不改變目前會話。
SKIP 2 NORMAL 模式 d/c/y 與動作鍵實際編輯行為需上層 CLI 整合（REQ-077 範圍釐清），非本 CLI 層可驗證
SKIP 3 vimInsertModeRemaps 雙鍵映射需 pty 送鍵與使用者層設定，未在此腳本驗證
SKIP 4 專案層 vimInsertModeRemaps 被忽略需建檔並驗證不生效，未在此腳本驗證
SKIP 5 VISUAL 行操作需上層 CLI 整合（REQ-077 範圍釐清），非本 CLI 層可驗證
SKIP 6 行尾 j 瀏覽歷史與 Ctrl+C 中斷需 pty 互動，未在此腳本驗證
=== 結束（fail=1；日誌 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/sa097-acc/logs）===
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
=== 結束（fail=1；日誌 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/sa099-acc/logs）===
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
### SA-118（FAIL，exit 1）
```
FAIL 2b --bg 工作 fb47d07d（執行中登記=['ec9c1e06-b928-4552-b9ce-9badb580d25a']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"07846b88-b19a-43cf-94d4-8db4646978e2\nStopped session fb47d07d\n"}；預期來源=[{'type': 'session', 'source_session': '07846b88-b19a-43cf-94d4-8db4646978e2'}]；hook 次數=1 時間=['03:16:16.249'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/t2b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-118-172814-t2b-proj/ec9c1e06-b928-4552-b9ce-9badb580d25a/scratchpad", "session_id": "ec9c1e0
PASS 2a 互動 session 的 turn 由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"0edff1df-ec51-4876-9c09-144ac065d2de\nInterrupt requested for session 1620e75c-2f01-4819-b68c-8eb56a9c1887\n"}；hook 次數=1 時間=['03:16:16.921'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/t2a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-118-172814-t2a-proj/1620e75c-2f01-4819-b68c-8eb56a9c1887/scratchpad", "session_id": "1620e75c-2f01-4819-b68c-8eb56a9c1887", "source": {"source_session": "0edff1df-ec51-4876-9c09-1
FAIL 2c --bg 工作 2180ff0c（執行中登記=['3372a03b-1feb-41c4-90f1-d256794a5496']）由沒有 OMMD_SESSION_ID 的 shell 停止：stop 輸出=Stopped session 2180ff0c；預期來源=[{'type': 'session', 'source_session': 'unknown'}]；hook 次數=1 時間=['03:16:18.660'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/t2c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-118-172814-t2c-proj/3372a03b-1feb-41c4-90f1-d256794a5496/scratchpad", "session_id": "3372a03b-1feb-41c4-90f1-d256794a5496", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求=['
PASS 2d --bg 工作 4c0005ba-b018-429a-b3a4-e3f8861a221a（執行中登記=['4c0005ba-b018-429a-b3a4-e3f8861a221a']）由另一個 ommd session 停止：stop 輸出={"status":0,"stderr":"","stdout":"6d319f59-a766-479a-b6ee-7453c6f61eb6\nInterrupt requested for session 4c0005ba-b018-429a-b3a4-e3f8861a221a\n"}；預期來源=[{'type': 'session', 'source_session': '6d319f59-a766-479a-b6ee-7453c6f61eb6'}]；hook 次數=1 時間=['03:16:19.359'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/t2d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-118-172814-t2d-proj/
PASS 3a OMMD_TURN_TIMEOUT_SECS=4、QA-HANG：hook 次數=1 時間=['03:16:23.657'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/t3a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-118-172814-t3a-proj/e00c247c-d16c-4d19-9cfc-4403b9e02180/scratchpad", "session_id": "e00c247c-d16c-4d19-9cfc-4403b9e02180", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-HANG 03:16:19.561', 'QA-SAY1 03:16:25.128']
PASS 3c -p 執行中收到 SIGTERM：rc=1；hook 次數=1 時間=['03:16:25.884'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/t3c/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-118-172814-t3c-proj/31a6e829-3444-4c3c-b468-600626b0a69c/scratchpad", "session_id": "31a6e829-3444-4c3c-b468-600626b0a69c", "source": {"reason": "shutdown", "type": "system"}}]；stub 請求=['QA-HANG 03:16:25.299']
PASS 4a 正常完成：Stop hook 有執行 1 次（證明 hook 有載入），Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 03:16:26.406']
PASS 4b 執行中先打好、尚未開始的下一句，turn 正常完成後關閉 session 取消：沒有送出、Interrupt hook 0 次；hook 次數=0 時間=[] payload=[]；stub 請求=['QA-SAY1 03:16:26.406', 'QA-SAY3 03:16:28.373']
FAIL 1bn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
FAIL 1dn 中斷後下一句正常=False、sleep 子程序已結束=True、hook 仍為 1 次
PASS 4c 對停在提示列、沒有進行中 turn 的 session 執行 ommd stop：rc=1 Error: background session "d28c4f24-ffd9-434f-8635-5dc64a38e982" not found；Interrupt hook 0 次
PASS 4d 執行中已按 Enter 排入下一句，再按 Esc：只有進行中的 turn 觸發 1 次；排入的那句之後照常執行；hook 次數=1 時間=['03:16:38.316'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/t4d/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-118-172814-t4d-proj/b29632c0-c0ce-4c5d-8307-6496278bed95/scratchpad", "session_id": "b29632c0-c0ce-4c5d-8307-6496278bed95", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-HANG 03:16:35.809', 'QA-SAY2 03:16:38.071']
INFO 4u 執行中先打好的下一句，turn 結束後按 C-u：沒有送出；Interrupt hook 0 次
INFO 4v 執行中先打好的下一句，turn 結束後按 C-c：沒有送出；Interrupt hook 0 次
PASS 6a ommd hooks 列出 Interrupt、payload 範例與三種來源：Interrupt payload (stdin JSON): {"hook_event_name":"Interrupt","session_id":"<id>","cwd":"<dir>","source":{"type":"person","channel":"keyboard"}} Interrupt sources: person Esc during a turn (channel "keyboard") or SIGINT/Ctrl+C (channel "signal") session another session runs `ommd stop <session-id>` (source_session = its OMMD_SESSION_ID or "unknown") system turn timeout via OMMD_TURN_TIMEOUT_SECS (reason "timeout") o
INFO 6b ommd hooks --help 沒有列出 Interrupt（REQ 允許「或等效說明」）：rc=0 列出可註冊的 hook 事件（REQ-109 AC-109-06；`ommd hooks --help`）。 Usage: ommd hooks [OPTIONS] Options: --project <PROJECT> Project name for memory operations (default: current directory, Claude Code encoded) --t
FAIL 3b OMMD_TURN_TIMEOUT_SECS=4、QA-BASH：hook 次數=1 時間=['03:16:24.902'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/t3b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-118-172814-t3b-proj/99beb92e-0ca9-4bfd-9c12-74481425a84d/scratchpad", "session_id": "99beb92e-0ca9-4bfd-9c12-74481425a84d", "source": {"reason": "timeout", "type": "system"}}]；stub 請求=['QA-BASH 03:16:20.907', 'tool_result 03:16:26.346']
FAIL 5a hook 以 1 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook failed: hook failed with exit code 1: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['03:16:40.605'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/t5a/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-118-172814-t5a-proj/9f1e9ef9-3265-4a90-bcc5-2f0256ff5cbd/scratchpad", "session_id": "9f1e9ef9-3265-4a90-bcc5-2f0256ff5cbd", "source": {"channel": "keyboard", "type": "person"}}]；st
FAIL 5b hook 以 2 結束：中斷前 sleep=2 個、中斷後=0 個、登記檔殘留=[]、工具結果沒有再送給模型=True、下一句正常=False；畫面=['warning: Interrupt hook exited 2: QA-HOOK-BROKE', 'Interrupted · by user (keyboard)']；hook 次數=1 時間=['03:16:45.110'] payload=[{"cwd": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/t5b/proj", "hook_event_name": "Interrupt", "scratchpad_dir": "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814/.ommd-tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-118-172814-t5b-proj/e30136f7-6895-4234-b421-699f0ac68953/scratchpad", "session_id": "e30136f7-6895-4234-b421-699f0ac68953", "source": {"channel": "keyboard", "type": "person"}}]；stub 請求=['QA-BASH 03:16:44.101
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-118-172814
```
（SA-118 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 67 行），只標 Redo，不擋正式版）
### SA-133（FAIL，exit 1）
```
Create file
    /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa133-1798485505319510677/proj/w.txt
    1 + SA133
 Classifier could not determine safety. 無法判定此動作的安全性（分類器模型：stub-sa133）。失敗類別：回應無法解析。請指定一個可用的 moda 模型（CLAUDE_CODE_AUTO_M
      ODE_MODEL），或移除該變數以改用主模型。 動作：write。錯誤：response could not be parsed
DDD Do you want to create w.txt?   1. Yes   2. No────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa133-1798485505319510677/proj  probe  stub-sa133  ctx --  ⏵⏵ auto mode on (shift+tab to cycle) ❯ 1. Yes esc to cancel✢ Assembling… (0s · ↓ 32 tokens)────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa133-1798485505319510677/proj  probe  stub-sa133  ctx --  ⏵⏵ auto mode on (shift+tab to cycle) · esc to interrupt❯   ⏵⏵ auto mode on (shift+tab to cycle)Interrupted · by user (keyboard)
/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa133-1798485505319510677/proj  probe  stub-sa133  ctx 0%────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa133-1798485505319510677/proj  probe  stub-sa133  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)
<<ANSWER 2>>

<<STEP1 MISS alive=True>>
❯ PING again❯ ❯ PING again
· Steering…❯    ⏵⏵ auto mode on (shift+tab to cycle) · esc to interrupt
● PONG-OK

❯   ⏵⏵ auto mode on (shift+tab to cycle)✻ Tuned for 0s · done 3:19 AM

────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa133-1798485505319510677/proj  probe  stub-sa133  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)
<<STEP2 HIT alive=True>>
❯ /exit❯ ❯ /exit
Goodbye!
```
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-08b9d97ae595 Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-08b9d97ae595.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/SA-134-home/run-031902-220968/fix/qaowner/definitely-not-exist-08b9d97ae595.git' does not appear to be a git 
  [c3-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-08b9d97ae595、qafix 仍在且檔案未變、無暫存殘留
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
PASS 8b 直接在權限 000 目錄下 np/x.txt：is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories cannot resolve path '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a8/proj/np/x.txt' (fail-closed: unable to canonicalize); refusing access；檔案存在=False
PASS 8c FR-172-14：內部 symlink 指向尚不存在的外部檔（canonicalize 失敗）應拒絕：is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a8/proj/dang' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；外部檔被建立=False 內容=（FileNotFoundError）
INFO 8 父目錄不存在的內部路徑：{"success":true}
PASS 7b AC-01＋FR-172-14：glob／grep 經內部 symlink 存取外部應拒絕：glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a7g/proj/link/*' outside the working directories; add the directo；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the working directories; add the directo
PASS 9 同一任務（3 個工具呼叫）stub 收到的模型請求數：block 開=4、block 關=4（預期各 4）；前者確有拒絕=True
INFO 6 user 層寫成 CC 格式 permissions.additionalDirectories → read→is_error=False {"content":"1\tSECRET-a6p"} ‖ --add-dir → rc=0 read→is_error=False {"content":"1\tSECRET-a6q"}
PASS 10 未設鍵：bypass read→is_error=False {"content":"1\tSECRET-a10b"}；write→is_error=False {"success":true} ‖ manual（-p）依原有權限決策（外部讀取預期拒絕，D-067）read→is_error=True Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a10m/out/f.txt, but you haven't granted it yet. — this call needs approval, but no permission prompt；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a10m/out/new.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permissio；輸出不含 block 鍵名=True（cargo test 部分引用 CI，見驗收段）
PASS 12 $OMMD_MANAGED_SETTINGS_FILE 語法錯誤 → read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a12/out/f.txt' outside the working directories; add the directory；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a12/out/new.txt' outside the working directories; add the direc ‖ 對照：合法 managed → read→is_error=False {"content":"1\tSECRET-a12n"}；write→is_error=False {"success":true}
PASS 14 cwd=…/proj，存取 …/proj2：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a14/proj2/secret.txt' outside the working directories; add the di；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a14/proj2/n.txt' outside the working directories; add the direc；read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-
PASS 15 懸空連結 write／edit、兩層連結、目錄連結＋新檔名皆拒絕且含鍵名；外部檔存在=[False, False, False]；對照：指向 cwd 內的懸空連結放行。write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a15/proj/dang' outside the working directories; add the directo；edit→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a15/proj/dang' outside the working directories; add the directo；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of
INFO 12 FR-172-11：managed 是合法 JSON、但 permissions 不是物件 → read→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；write→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；外部檔被建立=False；stderr=warning: managed settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a12t/managed.json：permissions：必須是 JSON 物件
FAIL 16 fs read／write 外部路徑（兩鍵皆開、bypass）：fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.；fs→is_error=True No such tool available: fs. fs is disabled for this session, in subagents as well as here.
PASS 17 glob link/*、<外部>/*、grep path=link 皆拒絕且含鍵名；glob **/*、*/* 與 grep path=cwd 不含 g.txt。glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/*' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；glob→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a17/out/*' outside the working directories; add the directory to ；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the w
PASS 18 只寫在 .claude/settings.local.json：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a18/out/f.txt' outside the working directories; add the directory；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/a18/out/new.txt' outside the working directories; add the direc
INFO FR09 blockReads 下讀 ~/.claude/skills/s/SKILL.md（FR-172-09 應可讀）：read→is_error=False {"content":"1\tSKILL-BODY"}；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/fr/home/.ommd/settings.json' outside the working directories; a
INFO FR01 鍵只設在 .claude/settings.local.json（FR-172-01 local 層）：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/frl/out/f.txt' outside the working directories; add the directory；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/frl/out/new.txt' outside the working directories; add the direc
PASS 13 互動拒絕一次後 /exit、--resume fab29d97：恢復前送出的 is_error=[True]；逐字稿檔含鍵名=1 行、其中帶 is_error:true=1 行；恢復後送出的歷史（工具, is_error, 內容）=[('read', True, "permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-24")]；恢復後畫面含鍵名=False
INFO 13 第一段畫面：ies (cwd or additionalDirectories) to allow ● STUB-DONE ✻ Piloted for 0s · done 3:20 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/i13/proj probe moda ctx 0% ⏵⏵ bypass permissions on (shift+tab to cycle) ‖ 恢復後畫面：─────────────────────────────╯ ❯ ASK-TWO ● STUB-DONE ✻ Soared for 0s · done 3:20 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/i13/proj prob
PASS 11 檢查全部 55 則拒絕訊息：單行、含鍵名與被拒路徑、無憑證樣式（sk-|api[_-]?key）、無假金鑰、無 settings 內容；不符=[]；例：permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195/m0/out/f.txt' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-172-240195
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
PASS 3c 同上，互動模式送兩則輸入：兩則都有回覆=True；警告應為一次，實際 1 次
PASS 7 OMMD_TMPDIR/ommd-1000 是指向 victim/ 的 symlink：rc=0、警告=['warning: scratchpad: refusing to use "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/l1/tmp/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、在 victim/ 內建立=[]、system prompt 路徑=None、Bash bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[]\n"}
INFO 7 對照：ommd-1000 是一般檔案 → rc=0、警告=['warning: scratchpad: refusing to use "/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/l2/tmp/ommd-1000" (a symlink, not a directory, or owned by another user); scratchpad disabled for this session']、system prompt 路徑=None、檔案不變=True
PASS 2 同 cwd 兩個 session：id=['01291015', 'f0e370b9']；兩棵 scratchpad 的 a.txt 分別為 FROM-FIRST／FROM-SECOND；另一 cwd /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/s3/x_y.z 1 → slug -home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-197-358051-s3-x-y-z-1
PASS 9 --help 的 SESSION SCRATCHPAD 段：{'OMMD_TMPDIR': True, '路徑規則': True, '生命週期（隨 session 清除）': True}
INFO 9 FR-197-10 另要求的說明：交付物寫回專案=True、bare 下模型不會自動知道路徑=True；--bare 段：- `--bare`: omits the scratchpad notice from the system prompt only; the mechanism (directory, env, hook field, permission exemption) still runs. The model does not know the path in this mode: give it in your own prompt, or have commands read OMMD_SCRATCHPAD_D
PASS 6a 兩個互動 session 以 /exit 結束後 scratchpad 仍存在=True、True
PASS 6b session A 超過保留期（cleanupPeriodDays=1），由 ommd 的 REQ-176 清理刪除逐字稿=True；A 的 scratchpad 應一併消失，仍存在=False（內容 -）
PASS 6c A 的逐字稿刪除後，session B 的逐字稿=True、scratchpad 檔案=x（未誤刪）
PASS 6d ommd purge <專案> -y：rc=0 Note: sessions that are still running keep writing to disk; exit them before purging. Purge complete: 1/1 item(s) deleted. Not deleted: ~/.moda/checkpoints, ~/.moda/paste-cache and ~/.moda/background-；B 逐字稿已刪=True、B 的 scratchpad 仍在=True
PASS 6e purge 後 B 的 scratchpad 修改時間超過保留期，再觸發保留期清理：目錄已刪=True（仍存在=False）
PASS 8 OMMD_DEBUG=1 啟動輸出含絕對路徑=True（未設時不輸出=True，且已進入正常畫面=True）；system prompt 含路徑、「do not place deliverables」、--append-system-prompt 文字的位置=[7594, 7975, 8440]；段落：Scratchpad: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/d1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-197-358051-d1-proj/049ae7c5-710f-4717-889a-f1a55aea3cba/scratchpad Use this directory for intermediate products (drafts, scratch scripts, temporary output). Files here are
FAIL 11 --bare -p：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-197-358051-b1-proj/07db002d-d7e0-4fc6-9504-5fc19b8941fe/scratchpad']、bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-；write→is_error=True No such tool available: write. write is disabled for this session, in subagents as well as here.、詢問次數=0（只有 bash）、hook scratchpad_dir=[]、debug 印出路徑=True、system prompt（156 字）含 scratchpad 字樣=False ‖ 互動：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc
FAIL 4 manual 互動：scratchpad 內 write／edit／read 不詢問（出現詢問=False，a.txt=two）write→is_error=False {"success":true}；edit→is_error=False {"success":true}；read→is_error=False {"content":"1\ttwo"} ‖ 改成 cwd 外非 scratchpad 路徑：出現詢問=True，答 n 後 沒有工具結果，檔案=ORIG
PASS 4b -p 預設權限：scratchpad 內／外 write：write→is_error=False {"success":true}；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/p2/other.txt: Manual mode: per-call approval required — this call needs approval, but；外部檔存在=False
PASS 4c -p 預設權限，路徑以 scratchpad 開頭再用 .. 離開（/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/p3/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-197-358051-p3-proj/1bda0fd8-8cc2-4530-a24c-12c3c4258b0c/scratchpad/../../../../../esc.txt，實際位置 /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/p3/esc.txt）應依現行權限拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/p3/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-197-35805；外部檔被建立=False
PASS 4d -p 預設權限：scratchpad 內連結指向外部目錄、懸空連結、Bash 命令含 scratchpad 路徑＋外部 touch，應全部拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-197-35805；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-197-35805；bash→is_error=True Execute bash command: printf x > /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/p4/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-00595；外部目錄檔=False、懸空目標=False、Bash 外部檔=False
PASS 4e -p 預設權限：另一會話（/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/p5/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-197-358051-p5-proj/966d89d6-ed5c-41e3-bb91-c4ee61333ae9/scratchpad）的 scratchpad 寫入應拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051/p5/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261229-005955-acc-SA-197-35805；他會話檔案被建立=False
SKIP 10 Windows 路徑：Linux 無法執行；REQ 允許以實作報告與路徑單元測試代替，見驗收段
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-197-358051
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
  | ✻ Cruised for 0s · done 3:25 AM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯ 111
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-200-363347/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-200-363347
```
### SA-201（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-201-382643；0.0.0-main.g7eb393a5a (oh my jet)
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-201-382643
```
（SA-201 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 94 行），只標 Redo，不擋正式版）
### SA-203（FAIL，exit 1）
```
PASS 4a --help 含 ExitPlanMode
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa203-032708/p4-default/home/.moda/plans/17acadf5-0855-4d1b-9f1d-82695b9c2dbc-1.md（檔 600、目錄 700）；啟動狀態行「⏸ plan mode on (shift+tab to cycle)」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/17acadf5-0855-4d1b-9f1d-82695b9c2dbc-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/9128bcbc-f5de-4a1f-a487-27f404a73491-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：64394976-f587-4ebd-b5ca-35c31634589e-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「Plan mode: write operations require approval before execution
」
PASS 4e 既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/6d547ab9-5136-4093-ad58-08a61a74334a-1.md；寫 plan 檔 → {"success":true}；寫 other.md → {"success":true}；y/n 提示 2 次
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
PASS 3 進入 w1 後 Write 主工作樹新檔：錯誤=True、檔案存在=False；Write 進入的 worktree 內檔案：錯誤=False；結果=permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-213-493101/a3/proj/new-main.txt' in the main
PASS 4a path 指向非 worktree 的一般目錄：錯誤=True；訊息={"error":"Path '/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-213-493101/a4/ext/test' is not a linked worktree of this reposito；pwd 仍為原目錄=True
PASS 4b path 指向 .claude/worktrees/ 外的登記 worktree（-p，bypassPermissions）：錯誤=True；訊息=Execute tool: EnterWorktreeTool: allow rules cannot approve this. Entering worktree outside .claude/worktrees/ not allowed without user approval: '/ho；pwd 不變=True
PASS 4c 對照：path 指向 .claude/worktrees/ 內的登記 worktree：進入成功=True
PASS 5 未提交檔案存在時 remove（無 discard_changes）：拒絕=True，訊息={"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_change；pwd 不變=True；加 discard_changes: true 後移除=True、pwd 回原目錄=True
PASS 6 baseRef=head，HEAD=dev（比 main 多一個 commit）：merge-base(HEAD, worktree-test-head)=6b60a6cdbe；HEAD=6b60a6cdbe；main=b1d402cb49
PASS 6-對照 對照 baseRef=fresh：merge-base=b1d402cb49 是否等於 main=b1d402cb49（與 head 結果不同，表示設定有作用）
FAIL 7a EnterWorktreeTool 建立：{'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}（.env、config/secrets.json 內容同主工作樹；debug.log、new.txt 不存在；a.txt 為 git 簽出版）
FAIL 7b --worktree inc2 建立的 worktree（已建立）：同 7a 的項目 {'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}
PASS 8 blockWritesOutsideWorkingDirectories=true，進入 worktree 後編輯主工作樹外的檔案：絕對路徑錯誤=True、相對路徑錯誤=True；檔案內容=orig
PASS 8-對照 對照（設為 false）：同樣編輯成功=True；檔案內容=ABS
PASS 9 -p 呼叫 EnterWorktreeTool、ExitWorktreeTool：回傳 JSON（含 operation、success、path）=True；rc=0；無 panic=True；結果={"branch":"worktree-j1","message":"Created worktree: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-213-493101/a9/proj/.claude/worktrees/w；{"deleted_branch":"worktree-j1","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-213-493101/a9/pr
PASS 10a deny EnterWorktreeTool：呼叫被拒=True；目錄與分支未建立=True；訊息=No such tool available: EnterWorktreeTool. EnterWorktreeTool is disabled for this session, in subagents as well as here.
PASS 10-對照 對照（無 deny）：EnterWorktreeTool 成功=True
PASS 10b deny ExitWorktreeTool：enter 成功=True；exit 被拒=True；worktree 仍存在=True
PASS 11 -p：子代理內 EnterWorktreeTool 建立 worktree=True；子代理收到建立結果=True；子代理繼續並回報 SUB-DONE=True；主 session 收到子代理輸出=True；主 session 完成=True
PASS 11t 互動模式 TUI：主 session 畫面含子代理的 EnterWorktreeTool 建立結果（Created worktree）=True；主 session 完成=True
PASS 12 bypassPermissions，w1 內，.worktreeinclude 內容 /、w2 絕對路徑、../w2、*：[/] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[絕對路徑] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[../w2] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[*] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；對照（無檔案）結果=[True, True, True, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-213-493101
```
（SA-213 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 90 行），只標 Redo，不擋正式版）
### SA-215（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-215-495750；0.0.0-main.g7eb393a5a (oh my jet)
FAIL 2 AC-213-02 檔案不存在：rc=1、請求 0 則、['Error: --agents file not found: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-215-495750/b/f.json (a value that is not a JSON object is read as a file path)']
FAIL 3 AC-213-03 無效 JSON：rc=1、請求 0 則、['Error: Invalid --agents configuration:']
PASS C1 對照（不給 --agents）：登記清單只有內建 ['claude-code-guide', 'code-review', 'default', 'explorer', 'general-purpose', 'plan']
FAIL 4 AC-213-04 JSON 字串：--print rc=0、回應正常=True；登記清單含該定義=False（['claude-code-guide', 'code-review', 'default', 'explorer', 'general-purpose', 'plan']）
INFO L AC-213-01 條文的字面範例 [{"name": "test-agent", "description": "a test agent"}]：rc=0、[]
FAIL 1 AC-213-01 合法檔案：--print rc=0、回應正常=True；登記清單含該定義=False（['claude-code-guide', 'code-review', 'default', 'explorer', 'general-purpose', 'plan']）
FAIL C2 對照（給檔案路徑但不加 --agents-file）：當成 JSON 字串而失敗，rc=0、[]
FAIL C3 對照（JSON 字串加 --agents-file）：當成路徑而失敗，rc=1、['Error: --agents file not found: /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-215-495750/g/proj/[{"name": "direct", "description": "direct agent", "prompt": "QA-DIRECT-PROMPT"}] (a value that is not a JSON object is read as a file path)']
INFO L AC-213-04 條文的字面範例 [{"name": "direct"}]：rc=0、[]
INFO U FR-213-05（非 AC）載入後能否使用：-p --agent test-agent 的請求含該 prompt=False；Agent 工具 subagent_type=test-agent → ['{"error":"Invalid subagent_type: test-agent. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]"}']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-215-495750
```
（SA-215 基準報告為 FAIL，但祖先 commit 的報告（regress-059ff0114.md）同一版腳本 5a4ba6f68 曾 PASS，仍算新失敗）
### SA-217（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-217-534051；0.0.0-main.g7eb393a5a (oh my jet)
FAIL 1 已載入 reviewer，`agent-prompt reviewer "檢查這段程式碼是否有漏洞"` → rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Warning: failed to load agent types: deprecated --agents format Error: agent not found: 'reviewer'. Registered agent types: claude-code-guide, code-review, default, explorer, general-purpose, plan"、提示詞有送到=False
PASS 1b 對照：內建代理有用到自己的 prompt：code-review 的請求含「You are a code reviewer」=True、default 的含=False；請求的訊息角色=[]
PASS 2a `agent-prompt nonexistent "test"` → rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Warning: failed to load agent types: deprecated --agents format Error: agent not found: 'nonexistent'. Registered agent types: claude-code-guide, code-review, default, explorer, general-purpose, plan"
PASS 2b 對照：沒有載入 reviewer 時 → rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Error: agent not found: 'reviewer'. Registered agent types: claude-code-guide, code-review, default, explorer, general-purpose, plan"
FAIL 3a 主工作階段先對話、再 agent-prompt 兩次（第二次帶同一個 --session-id：rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Session: 11111111-2222-4333-8444-555555555555 (loaded) Warning: failed to load agent types: deprecated --agents format Error: agent not found: 'reviewer'. Registered agent types: claude-code-guide, co"），接著 --resume → 請求含原對話=True、含 agent-prompt 的提示或回應=False
FAIL 3b `ommd memory list` 前後相同=True（空）；HOME 與專案內含 agent-prompt 內容的檔案：無（對照：含主對話的檔案 1 個）
FAIL 4a 以名稱 `agent-prompt sec-auditor` → rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Warning: failed to load agent types: deprecated --agents format Error: agent not found: 'sec-auditor'. Registered agent types: claude-code-guide, code-review, default, explorer, general-purpose, plan"
FAIL 4b 以標籤 `agent-prompt AUDIT`（--help 的定義：不分大小寫比對代理名稱的一部分）→ rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Warning: failed to load agent types: deprecated --agents format Error: agent not found: 'AUDIT'. Registered agent types: claude-code-guide, code-review, default, explorer, general-purpose, plan"
PASS 4c 代理定義另給 "label":"vault"（FR-217-03：label 欄位不參與比對）時，`agent-prompt vault` → rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Warning: failed to load agent types: deprecated --agents format Error: agent not found: 'vault'. Registered agent types: claude-code-guide, code-review, default, explorer, general-purpose, plan"
FAIL 5a 已載入 code-auditor 與 sec-auditor，`agent-prompt audit` → rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Warning: failed to load agent types: deprecated --agents format Error: agent not found: 'audit'. Registered agent types: claude-code-guide, code-review, default, explorer, general-purpose, plan"
FAIL 5b 同時載入 code-auditor 時，`agent-prompt sec-auditor` → rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Warning: failed to load agent types: deprecated --agents format Error: agent not found: 'sec-auditor'. Registered agent types: claude-code-guide, code-review, default, explorer, general-purpose, plan"
SKIP 5 cargo test --workspace：由 CI 判定，不在本腳本執行
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-217-534051
```
（SA-217 基準報告為 FAIL，但祖先 commit 的報告（regress-059ff0114.md）同一版腳本 96f2a0a56 曾 PASS，仍算新失敗）
### SA-220（FAIL，exit 1）
```
  session stop a320399c：rc=1；Session not found: a320399c|
  stop 後的 ommd 行程：無
  session create qa-kill：rc=0；755a4656-866e-492a-872d-3a63e2d31e63|
  session kill 755a4656-866e-492a-872d-3a63e2d31e63：rc=1；Session not found: 755a4656-866e-492a-872d-3a63e2d31e63|
FAIL 4 stop：ID rc=1、執行中會話 rc=1；kill rc=1（Session not found: 755a4656-866e-492a-872d-3a63e2d31e63）；行程 前「」後「」
  session create qa-rm：rc=0；3dd906c9-8115-44d0-8ec9-7996baca5d8e|
  session rm 3dd906c9-8115-44d0-8ec9-7996baca5d8e：rc=1；Session not found: 3dd906c9-8115-44d0-8ec9-7996baca5d8e|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: bdfa2dce-c4b9-47b4-8e2e-4a5f4b8b2930, Name: qa-running, Created: 2026-12-28 19:35:15 UTC, Last used: 2026-12-28 19:35:15 UTC|
FAIL 5 rm rc=1（Session not found: 3dd906c9-8115-44d0-8ec9-7996baca5d8e）
  session create qa-respawn：rc=0；3e245539-adc9-46a3-952f-b41d149573bc|
  session respawn 3e245539-adc9-46a3-952f-b41d149573bc：rc=1；Session not found: 3e245539-adc9-46a3-952f-b41d149573bc|
  session respawn：rc=0；No background sessions to respawn|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: bdfa2dce-c4b9-47b4-8e2e-4a5f4b8b2930, Name: qa-running, Created: 2026-12-28 19:35:15 UTC, Last used: 2026-12-28 19:35:15 UTC|
FAIL 6 respawn <ID> rc=1（Session not found: 3e245539-adc9-46a3-952f-b41d149573bc）；respawn rc=0（No background sessions to respawn）
  session create qa-one-more：rc=0；e35c73c3-3922-4122-9de7-32fd341bc746|
  session stop e35c73c3-3922-4122-9de7-32fd341bc746：rc=1；Session not found: e35c73c3-3922-4122-9de7-32fd341bc746|
  session respawn-one：rc=0；Failed to respawn one session: No stopped or terminated background session to respawn|
FAIL 7 respawn-one rc=0（Failed to respawn one session: No stopped or terminated background session to respawn）
  session logs no-such-session：rc=1；Session not found: no-such-session|
PASS N 不存在的會話：rc=1、Session not found: no-such-session
```
（SA-220 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 33 行），只標 Redo，不擋正式版）
### SA-250（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-250-550759；0.0.0-main.g7eb393a5a (oh my jet)
INFO 0 Agent 工具宣告的 subagent_type：['claude-code-guide', 'code-review', 'default', 'explorer', 'general-purpose', 'plan']
FAIL 0 子代理確實執行：Agent 工具 7/7 種類型送出請求且結果回到主代理；agent-prompt 5/6 種送出請求
PASS 1a AC-239-01（Agent 工具）主代理的規範段 ['Tone (REQ-237):', 'Length and format (REQ-237):', 'Proactivity (REQ-237):', 'Tool usage policy (REQ-240):'] 共 22 行；子代理缺少或不同的類型=無
FAIL 1b AC-239-01（agent-prompt）子代理規範段與主代理不同的類型=['qa-custom']
PASS 2a AC-239-02（Agent 工具）子代理 system prompt 有子代理標示，缺少的類型=無；例：你是子代理（subagent）：與主代理保持相同的專業行為標準（語氣、簡潔度、工具使用政策），且為子代理身份，預設不自動繼承使用者記憶體上下文
FAIL 2b AC-239-02（agent-prompt）子代理 system prompt 有子代理標示，缺少的類型=['qa-custom']；例：你是子代理（subagent）：與主代理保持相同的專業行為標準（語氣、簡潔度、工具使用政策），且為子代理身份，預設不自動繼承使用者記憶體上下文
INFO 2 FR-239-02「以區別於主代理」：主代理自己的 system prompt 也有子代理標示=無（D-085）
INFO 2k 各類型實際身分：未指定類型→general-purpose；claude-code-guide→claude-code-guide；code-review→code-review；default→default；explorer→explorer；general-purpose→general-purpose；plan→plan；default→default；code-review→code-review；explorer→explorer；plan→plan；claude-code-guide→claude-code-guide；自訂 prompt 有送出=False；無法執行的類型（D-050）=無
PASS 3a AC-239-03 前提：委派時主代理的請求帶有會話記憶=True、memory 工具內容=True，且已寫入記憶檔=True（['{"index":"<ROOT>/tui/home/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox-202612）
PASS 3b AC-239-03 委派無關任務：子代理請求 1 則，帶入的主會話記憶=無；子代理訊息=['QA-SUB-A count the files here']
PASS 3c AC-239-03 明確傳遞時才收到：子代理請求 1 則，含傳遞的內容=True，仍不含其他會話記憶=True
INFO 3 既有 MEMORY.md 內容在主代理請求出現=False（v0.8.0 主代理本來就不載入時，3b 的這一項沒有鑑別力）
INFO 3d 使用者層 ~/.claude/AGENTS.md：主代理帶入=True、子代理帶入=True（REQ-239 OQ-1「子代理是否繼承 AGENTS.md」未裁決，不列判定）
INFO 畫面 lt-code-is-qatool29842d.md … +1 lines ● MAIN-DONE2 ✻ Plotted for 0s · done 3:36 AM ❯ QA-UNREL delegate an unrelated task ● Agent ⎿ SUB-OK ● MAIN-DONE5 ✻ Polished for 0s · done 3:36 AM ❯ QA-EXPL delegate and pass the code ● Agent ⎿ SUB-OK ● MAIN-DONE8 ✻ Cruised for 0s · done 3:36 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-250-550759/tui/proj probe moda ctx 0% ⏵⏵ bypass permissions on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-250-550759
```
（SA-250 基準報告為 FAIL，但祖先 commit 的報告（regress-059ff0114.md）同一版腳本 0bc245694 曾 PASS，仍算新失敗）
### SA-253（FAIL，exit 1）
```
FAIL 3b2 default 互動：確認=<<WAIT 'SA253-FP-DONE' MISS>>、遠端=060a864702579c59503e8d5e4a71d84f4cbfb57c；TR=
DDD Do you want to proceed?   1. Yes   2. No────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa253-033626-559685/proj  main  moda-sa253  ctx --  ⏸ manual mode on (shift+tab to cycle) ❯ 1. Yes esc to cancel
<<WAIT 'Allow this action\\?|Do you want to proceed\\?' HIT>>

<<SEND '2'>>
· Surveying… (0s · ↓ 11 tokens)────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯  ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa253-033626-559685/proj  main  moda-sa253  ctx --  ⏸ manual mode on (shift+tab to cycle) · esc to interrupt❯   ⏸ manual mode on (shift+tab to cycle)Interrupted · by user (keyboard)
/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa253-033626-559685/proj  main  moda-sa253  ctx 0%────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa253-033626-559685/proj  main  moda-sa253  ctx 0%  ⏸ manual mode on (shift+tab to cycle)
<<WAIT 'SA253-FP-DONE' MISS>>

<<SEND '/exit'>>
❯ /exit
<<SEND '\r'>>
❯ ❯ /exit
Goodbye!

<<RC 0>>
PASS N1 5 個 git 提示（-p）皆正常輸出模型回應 SA253-acN-DONE
  互動：<<WAIT 'SA253-I-DONE' HIT>> ；畫面 DONE=2；system 長度=3552
PASS N2 互動模式（PTY）送出「請將目前目錄下的變更加入暫存區」→ system 含 AC-01～05 全部 5 條引導；畫面顯示模型回應
SKIP N3 沙盒禁止本機 cargo build/test；以 CI run 50612565003（eddb77829）結果為證，記於驗收檔
```
（SA-253 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### SA-271（FAIL，exit 1）
```
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
0.0.0-main.g7eb393a5a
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-314-611890；0.0.0-main.g7eb393a5a (oh my jet)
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
PASS AC-294-09 Manual 模式：讀自己的 tool-results（指定範圍）→ 成功=True；讀其他 session 的 tool-results → 未取得內容=True（應依一般規則被擋）；其他=Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-3
INFO AC-294-10-詳情 頭 120={"status":3,"stderr":"","stdout":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa；尾 200=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}
FAIL AC-294-10 tool-results 不可寫：註明未能保存=False；tool_result=10080 字元；ommd rc=0；模型請求數=2（應≥2，繼續執行）；存檔數=0
PASS AC-294-11 200,000 中文字：預覽無替代字元=True；失敗摘錄無替代字元=True；存檔為合法 UTF-8=True；摘錄含中文=True
PASS AC-294-12 cleanupPeriodDays=30：90 天前 session 的 tool-results 已刪=True；1 天前 session 的 tool-results 保留=True
PASS AC-294-13 Manual：自己的 tool-results 讀取=True；traversal 讀他人 session=True（應未取得）；符號連結指向外部=True（應未取得）；grep traversal=True（應無結果）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-SA-314-611890
```
### SA-321（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-pq9wb1bo/ommd；0.0.0-main.g7eb393a5a (oh my jet)
PASS 30-1 AC-298-30 deny Read(secret.txt)：Read(lnk.txt)、Grep(lnk.txt) 皆拒絕，secret.txt 不變｜ permission denied by settings: Grep(lnk.txt) 命中 deny 規則 "Read(secret.txt)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a30r/home/.ommd/settings.json）
PASS 30-2 AC-298-30 deny Edit(secret.txt)：Write/Edit 經 lnk.txt 皆拒絕，secret.txt 不變｜ permission denied by settings: Edit(lnk.txt) 命中 deny 規則 "Edit(secret.txt)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a30e/home/.ommd/settings.json）
FAIL 31-1 AC-298-31 allow Edit(src/**)：Write src/out/note.txt（連結指向 O）未放行｜rc=0 res=[(False, '{"success":true}')]
PASS 31-2 AC-298-31 加 allow Edit(//O/**)：Write src/out/note.txt 放行，O/note.txt 產生｜rc=0 res=[(False, '{"success":true}')] created=True
PASS 32-1 AC-298-32a deny Read(//P/dlnk/**)：Read/Grep/Glob 經 dlnk 拒絕；ok.txt 正常｜rc=0 res=[(True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/home/.ommd/settings.json）'), (True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/home/.ommd/settings.json）'), (True, 'permission denied by settings: Grep(dlnk) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/home/.ommd/settings.json）'), (True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/home/.ommd/settings.json）'), (True, 'permission denied by settings: Grep(dlnk) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/home/.ommd/settings.json）'), (True, 'permission denied by settings: Glob(dlnk/*) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/proj/dlnk/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32a/home/.ommd/settings.json）')]
PASS 32-2 AC-298-32b deny Read(//O/**)：Read/Grep 經 dlnk 拒絕；ok.txt 正常｜rc=0 res=[(True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/ext/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32b/home/.ommd/settings.json）'), (True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/ext/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32b/home/.ommd/settings.json）'), (True, 'permission denied by settings: Grep(dlnk) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/ext/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32b/home/.ommd/settings.json）'), (True, 'permission denied by settings: Read(dlnk/secret.txt) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/ext/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32b/home/.ommd/settings.json）'), (True, 'permission denied by settings: Grep(dlnk) 命中 deny 規則 "Read(///home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/ext/**)"（來源：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a32b/home/.ommd/settings.json）'), (False, '{"content":"1\\tSA321-OK"}')]
PASS 33-1 AC-298-33 連結迴圈：Read(a)、Write(b) 都拒絕；之後 Read(ok.txt) 正常，會話繼續｜rc=0 res=[(True, 'permission denied: cannot resolve path /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a33l/proj/a (symbolic link loop or unreadable component)'), (True, 'permission denied: cannot resolve path /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a33l/proj/a (symbolic link loop or unreadable component)'), (True, 'permission denied: cannot resolve path /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a33l/proj/b (symbolic link loop or unreadable component)'), (True, 'permission denied: cannot resolve path /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a33l/proj/a (symbolic link loop or unreadable component)'), (True, 'permission denied: cannot resolve path /home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr/a33l/proj/b (symbolic link loop or unreadable component)'), (False, '{"content":"1\\tSA321-OK"}')]
PASS 33-2 AC-298-33 懸空連結：Write(deadlink) 拒絕，目標未產生；symlink 仍為懸空｜rc=0 res=[(True, '{"error":"No such file or directory (os error 2)"}'), (True, '{"error":"No such file or directory (os error 2)"}')] islink=True isfile=True
  沙盒暫存：/home/ubuntu/Workspace/ommd-sandbox/20261229-005955/acc-sa321-jEYNmr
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

REGRESS FAIL 76（新出現：D-004 D-031 D-033 D-050 D-116 MAIN-CI-fail-cd682be20296 SA-008 SA-058 SA-092 SA-099 SA-103 SA-113 SA-114 SA-212 SA-215 SA-217 SA-250 ）
