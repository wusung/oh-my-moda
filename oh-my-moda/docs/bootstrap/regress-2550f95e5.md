# 驗收回歸 2550f95e5（/home/ubuntu/.cargo/bin/ommd 0.0.0-main.g2550f95e5 (oh my jet)（固定副本 sha256 4c68714cb3af）；2027-01-01 02:16:36；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328）
**執行檔中途更換：** 開始時 /home/ubuntu/.cargo/bin/ommd 為 0.0.0-main.g2550f95e5 (oh my jet)（sha256 4c68714cb3af），結束時為 0.0.0-main.gfe8bb5a39 (oh my jet)（sha256 dedbbe2fb9a1）；本輪全程使用開始時固定的副本。
上一份：oh-my-moda/docs/bootstrap/regress-8862177ef.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（349 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | PASS | 1 | 0 | 0 | 5s | 077cf8127 |
| CC-ALLTOOLS | PASS | 3 | 0 | 5 | 2s | 023e3f5e3 |
| D-004 | FAIL | 2 | 1 | 2 | 0s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 48s | 077cf8127 |
| D-008 | PASS | 4 | 0 | 0 | 7s | 077cf8127 |
| D-009 | PASS | 4 | 0 | 2 | 17s | 3d9bf9e76 |
| D-017 | PASS | 5 | 0 | 2 | 15s | 077cf8127 |
| D-018 | PASS | 5 | 0 | 1 | 11s | d09364d19 |
| D-019 | PASS | 3 | 0 | 9 | 2s | 077cf8127 |
| D-020 | PASS | 7 | 0 | 0 | 15s | 1862089ca |
| D-021 | PASS | 4 | 0 | 1 | 8s | 077cf8127 |
| D-022 | PASS | 7 | 0 | 0 | 6s | 92be55764 |
| D-023 | FAIL | 16 | 1 | 0 | 79s | b4cede656 |
| D-025 | PASS | 1 | 0 | 2 | 4s | 077cf8127 |
| D-026 | PASS | 3 | 0 | 3 | 6s | 077cf8127 |
| D-027 | PASS | 10 | 0 | 2 | 13s | 077cf8127 |
| D-028 | PASS | 4 | 0 | 5 | 3s | 27c6540ef |
| D-030 | PASS | 5 | 0 | 2 | 8s | 077cf8127 |
| D-031 | FAIL | 1 | 3 | 1 | 6s | 077cf8127 |
| D-032 | PASS | 9 | 0 | 1 | 5s | f7329ca4c |
| D-033 | FAIL | 1 | 2 | 1 | 41s | 077cf8127 |
| D-034 | PASS | 11 | 0 | 0 | 13s | 077cf8127 |
| D-035 | PASS | 7 | 0 | 0 | 7s | 077cf8127 |
| D-036 | FAIL | 13 | 1 | 1 | 63s | a80036fb6 |
| D-038 | PASS | 10 | 0 | 0 | 11s | 077cf8127 |
| D-039 | PASS | 7 | 0 | 0 | 15s | cd916ffdc |
| D-040 | PASS | 4 | 0 | 1 | 15s | e12b6a4da |
| D-043 | PASS | 8 | 0 | 0 | 19s | 077cf8127 |
| D-044 | FAIL | 5 | 3 | 0 | 6s | 077cf8127 |
| D-045 | PASS | 6 | 0 | 2 | 9s | f8a289e5f |
| D-048 | FAIL | 16 | 2 | 0 | 199s | f0ae01771 |
| D-049 | PASS | 4 | 0 | 0 | 140s | f0ae01771 |
| D-050 | PASS | 7 | 0 | 0 | 17s | 213a7957e |
| D-051 | PASS | 9 | 0 | 0 | 225s | f0ae01771 |
| D-052 | PASS | 9 | 0 | 0 | 45s | 3d9bf9e76 |
| D-053 | FAIL | 11 | 2 | 0 | 16s | d09364d19 |
| D-055 | PASS | 4 | 0 | 0 | 4s | f0ae01771 |
| D-056 | PASS | 5 | 0 | 0 | 78s | d09364d19 |
| D-057 | FAIL | 7 | 3 | 0 | 32s | 8da87724c |
| D-058 | FAIL | 14 | 4 | 0 | 18s | 3d9bf9e76 |
| D-059 | PASS | 3 | 0 | 0 | 4s | f720b247b |
| D-060 | PASS | 19 | 0 | 0 | 8s | f0ae01771 |
| D-062 | PASS | 7 | 0 | 0 | 4s | 5093a0b7b |
| D-063 | PASS | 5 | 0 | 0 | 9s | f0ae01771 |
| D-064 | PASS | 15 | 0 | 0 | 25s | f0ae01771 |
| D-065 | PASS | 7 | 0 | 0 | 4s | 771c08870 |
| D-066 | PASS | 12 | 0 | 0 | 6s | 162060b06 |
| D-067 | PASS | 22 | 0 | 0 | 3s | 00ac43849 |
| D-070 | FAIL | 7 | 4 | 0 | 5s | 3d9bf9e76 |
| D-071 | FAIL | 0 | 11 | 0 | 53s | 7e0ad853b |
| D-075 | PASS | 7 | 0 | 0 | 9s | 0801cd7df |
| D-076 | PASS | 4 | 0 | 0 | 6s | f0ae01771 |
| D-077 | PASS | 4 | 0 | 1 | 9s | 192c358e0 |
| D-079 | PASS | 20 | 0 | 0 | 37s | ed9d32968 |
| D-081-ext | PASS | 2 | 0 | 0 | 25s | 6de779991 |
| D-081 | PASS | 13 | 0 | 0 | 63s | ec5155d7b |
| D-082 | FAIL | 1 | 5 | 0 | 6s | 3d9bf9e76 |
| D-083 | PASS | 17 | 0 | 0 | 15s | 1cecfc99c |
| D-084 | PASS | 10 | 0 | 0 | 11s | 3905be420 |
| D-085 | PASS | 14 | 0 | 0 | 7s | 213a7957e |
| D-086 | PASS | 16 | 0 | 0 | 12s | ed9d32968 |
| D-088 | PASS | 21 | 0 | 0 | 36s | 1cecfc99c |
| D-089-moda-ui | PASS | 2 | 0 | 0 | 21s | bdae1069d |
| D-089 | PASS | 5 | 0 | 1 | 5s | efa363da7 |
| D-091 | PASS | 5 | 0 | 0 | 2s | a5d73f5d9 |
| D-092 | FAIL | 12 | 1 | 0 | 3s | dbf8bb1d6 |
| D-093 | PASS | 2 | 0 | 0 | 1s | f719ad87a |
| D-094 | PASS | 48 | 0 | 0 | 8s | 48cad05d0 |
| D-095 | FAIL | 112 | 5 | 1 | 62s | faa473c2d |
| D-095-supp | PASS | 16 | 0 | 0 | 34s | aaadbd824 |
| D-096 | PASS | 13 | 0 | 0 | 32s | 3a83da4b5 |
| D-100 | PASS | 22 | 0 | 0 | 38s | 3015ac556 |
| D-101-collision | PASS | 4 | 0 | 0 | 3s | 92d6006db |
| D-101 | PASS | 5 | 0 | 0 | 5s | ffe5a4d54 |
| D-102 | PASS | 4 | 0 | 0 | 42s | ffe5a4d54 |
| D-103 | PASS | 20 | 0 | 0 | 31s | 2206dfd62 |
| D-105-real | PASS | 0 | 0 | 0 | 9s | 9b337c96a |
| D-105 | FAIL | 0 | 14 | 0 | 29s | 2b7c9c54d |
| D-106-screen | PASS | 0 | 0 | 0 | 20s | 1452f39e0 |
| D-106 | TIMEOUT | 37 | 0 | 0 | 302s | 155aa958b |
| D-107 | PASS | 13 | 0 | 0 | 16s | 81dbef8ca |
| D-112 | PASS | 3 | 0 | 1 | 21s | 1dc393eaa |
| D-112-timeout | PASS | 0 | 0 | 0 | 43s | 3f2055df1 |
| D-113-paths | PASS | 0 | 0 | 0 | 7s | 31914a2cd |
| D-113 | PASS | 47 | 0 | 1 | 36s | e6621c5fb |
| D-114 | TIMEOUT | 23 | 3 | 0 | 303s | c06b12629 |
| D-115-host | PASS | 0 | 0 | 0 | 5s | df54f1144 |
| D-115 | PASS | 16 | 0 | 0 | 3s | 126355277 |
| D-116 | PASS | 9 | 0 | 0 | 5s | 5ac6e90c7 |
| D-117 | PASS | 32 | 0 | 0 | 3s | aeb263caa |
| D-122 | FAIL | 0 | 0 | 0 | 1s | ed9d32968 |
| D-123 | PASS | 36 | 0 | 0 | 46s | 2cb4866bb |
| D-124 | PASS | 5 | 0 | 0 | 24s | e27cccf39 |
| D-125 | PASS | 24 | 0 | 0 | 27s | 5ccfb8412 |
| D-127 | PASS | 3 | 0 | 0 | 3s | 73f27dbbf |
| D-128 | PASS | 48 | 0 | 0 | 16s | 5ccfb8412 |
| D-129 | PASS | 0 | 0 | 2 | 1s | be44d3c28 |
| D-130 | PASS | 4 | 0 | 0 | 2s | 39782cf62 |
| D-131 | PASS | 11 | 0 | 0 | 3s | 79d28d256 |
| D-134 | PASS | 6 | 0 | 0 | 2s | 74f93e380 |
| D-135 | PASS | 91 | 0 | 2 | 52s | 0d0ed1b7d |
| D-137 | PASS | 46 | 0 | 0 | 14s | 207bbcf86 |
| D-138 | PASS | 16 | 0 | 0 | 13s | fd7259df7 |
| D-140 | PASS | 15 | 0 | 0 | 5s | c945469e4 |
| D-141 | PASS | 20 | 0 | 0 | 10s | 1f439d97d |
| D-142 | PASS | 21 | 0 | 0 | 4s | 865d1f484 |
| D-144 | PASS | 11 | 1 | 0 | 19s | ffe5a4d54 |
| D-148 | FAIL | 69 | 5 | 0 | 11s | 87715da0c |
| D-149 | PASS | 19 | 0 | 7 | 91s | d2a891538 |
| D-150 | PASS | 0 | 0 | 3 | 2s | b5ed890a5 |
| D-151 | PASS | 15 | 0 | 6 | 45s | 5ac6e90c7 |
| D-152 | PASS | 6 | 0 | 0 | 25s | adfaf5683 |
| D-154 | PASS | 9 | 0 | 0 | 8s | dcbb693da |
| D-155 | PASS | 16 | 0 | 0 | 49s | bb5816e50 |
| D-156 | PASS | 7 | 0 | 2 | 43s | fcde94c9b |
| D-158 | PASS | 2 | 0 | 1 | 5s | 7e631215e |
| D-159 | PASS | 5 | 0 | 0 | 14s | 5361829f4 |
| D-160 | PASS | 9 | 0 | 0 | 36s | e6cdeb146 |
| D-163 | PASS | 9 | 0 | 1 | 28s | ae046b31d |
| D-164 | PASS | 41 | 0 | 0 | 25s | e76776e9f |
| D-165 | PASS | 36 | 0 | 0 | 5s | a2a866d62 |
| D-168 | PASS | 17 | 0 | 0 | 18s | c542ac71e |
| D-171 | PASS | 20 | 0 | 0 | 6s | 00df7f9f8 |
| D-172 | PASS | 57 | 0 | 0 | 19s | 8d63620dd |
| D-174 | FAIL | 27 | 2 | 1 | 31s | 177023cab |
| D-177 | PASS | 38 | 0 | 2 | 66s | bdb4ea990 |
| D-178 | FAIL | 98 | 2 | 0 | 137s | ffe5a4d54 |
| D-179 | FAIL | 34 | 2 | 0 | 18s | 814c8b66b |
| D-180 | PASS | 47 | 0 | 0 | 104s | c07e8689e |
| D-181 | PASS | 28 | 0 | 0 | 20s | 6e6255c21 |
| D-182 | PASS | 25 | 0 | 0 | 4s | aeba3e429 |
| D-183 | PASS | 13 | 0 | 0 | 5s | d4d37e8da |
| D-184 | FAIL | 23 | 6 | 1 | 131s | db529ef25 |
| D-187-deploy-stderr | FAIL | 3 | 3 | 0 | 2s | 31aab5b7b |
| D-189 | PASS | 17 | 0 | 0 | 43s | 1fa2c3396 |
| D-190 | PASS | 0 | 0 | 1 | 3s | 341bddd9a |
| D-191 | PASS | 18 | 0 | 0 | 29s | cae8dd56d |
| D-193 | PASS | 16 | 0 | 1 | 5s | 9d16d18bb |
| D-194 | PASS | 11 | 0 | 2 | 9s | 40b43e6e2 |
| D-195 | PASS | 8 | 0 | 0 | 53s | 33ee832ad |
| D-196 | PASS | 30 | 0 | 1 | 58s | 834392523 |
| D-197 | PASS | 0 | 0 | 2 | 1s | 8159043c0 |
| D-198 | PASS | 14 | 0 | 1 | 93s | 0cd9ab27d |
| D-199 | PASS | 4 | 0 | 1 | 53s | b4f028135 |
| D-200 | PASS | 11 | 0 | 0 | 61s | 681fac944 |
| D-201 | PASS | 16 | 0 | 1 | 25s | ffe5a4d54 |
| D-203 | PASS | 25 | 0 | 0 | 25s | ffe5a4d54 |
| D-204 | PASS | 7 | 0 | 0 | 6s | 2f6b3324e |
| D-205 | FAIL | 5 | 5 | 0 | 23s | f7bcebd9b |
| D-206 | PASS | 15 | 0 | 0 | 24s | ccfee0c4b |
| D-207 | PASS | 15 | 0 | 1 | 65s | ffe5a4d54 |
| D-209 | PASS | 15 | 0 | 2 | 40s | ffe5a4d54 |
| D-210 | PASS | 26 | 0 | 0 | 3s | 613a3889a |
| D-211 | PASS | 6 | 0 | 0 | 38s | efbbf46a7 |
| D-212 | PASS | 18 | 0 | 0 | 54s | ff264915a |
| D-213 | PASS | 9 | 0 | 0 | 42s | ffe5a4d54 |
| D-214 | PASS | 7 | 0 | 0 | 47s | 8d5409b44 |
| D-215 | PASS | 8 | 0 | 1 | 12s | 28693e558 |
| D-216 | PASS | 7 | 0 | 2 | 30s | 96faae3ba |
| D-217 | PASS | 11 | 0 | 4 | 104s | 5c7305f0e |
| D-218 | PASS | 8 | 1 | 7 | 27s | 3f7437898 |
| D-219 | PASS | 174 | 0 | 4 | 70s | 1948fafab |
| D-221 | PASS | 5 | 0 | 4 | 1s | 31aab5b7b |
| D-223 | PASS | 11 | 0 | 0 | 4s | 5c5d4353d |
| D-224 | PASS | 7 | 0 | 0 | 175s | 84ff9f3b4 |
| D-226 | PASS | 7 | 0 | 1 | 52s | c74d61fa8 |
| D-227 | FAIL | 3 | 1 | 0 | 6s | ccf3e3381 |
| D-228 | PASS | 13 | 0 | 0 | 9s | 08e1a9e2d |
| D-231 | PASS | 11 | 0 | 0 | 2s | 31aab5b7b |
| D-232 | FAIL | 53 | 1 | 0 | 151s | dfede69b4 |
| D-233 | PASS | 5 | 0 | 0 | 1s | 31aab5b7b |
| D-234 | PASS | 3 | 0 | 0 | 1s | 31aab5b7b |
| D-235 | FAIL | 32 | 2 | 0 | 24s | ee6b547c8 |
| D-236 | FAIL | 8 | 2 | 0 | 81s | 007af8d16 |
| D-242 | PASS | 30 | 0 | 3 | 19s | a9cbcad73 |
| D-244 | PASS | 6 | 1 | 0 | 6s | 2f6b3324e |
| D-245 | PASS | 7 | 0 | 1 | 24s | 39510b3ec |
| D-248 | PASS | 7 | 0 | 3 | 11s | 59ab44b54 |
| D-249 | FAIL | 0 | 10 | 4 | 4s | c352af163 |
| D-250 | FAIL | 0 | 7 | 1 | 3s | 8d4e194aa |
| D-251 | PASS | 9 | 0 | 0 | 23s | c4f0e01ff |
| D-252 | PASS | 7 | 0 | 3 | 45s | 9ef298bd3 |
| D-258 | PASS | 11 | 0 | 4 | 104s | 1b75b63dd |
| D-263 | PASS | 11 | 0 | 0 | 10s | cbed3cbcb |
| D-264 | PASS | 15 | 0 | 0 | 10s | 748b8a288 |
| D-266 | PASS | 12 | 0 | 0 | 4s | 95bebce2c |
| D-267 | FAIL | 104 | 2 | 0 | 45s | 0d6605d77 |
| D-268 | PASS | 24 | 0 | 1 | 136s | 7e0ad853b |
| D-270 | PASS | 35 | 0 | 0 | 8s | ffe5a4d54 |
| D-280 | PASS | 7 | 0 | 5 | 58s | 0cd9ab27d |
| D-283 | PASS | 1 | 1 | 0 | 7s | ffe5a4d54 |
| D-284 | PASS | 5 | 0 | 0 | 6s | 40b57e93b |
| D-285 | PASS | 6 | 0 | 0 | 15s | 53271b484 |
| D-286 | PASS | 2 | 0 | 1 | 1s | 8a09a9bd0 |
| D-297 | PASS | 4 | 0 | 0 | 105s | e39152f5b |
| D-302 | PASS | 2 | 0 | 0 | 3s | ffe5a4d54 |
| D-304 | PASS | 4 | 0 | 0 | 1s | 9b821644f |
| D-305 | PASS | 4 | 0 | 0 | 1s | 7afc9e4cf |
| D-331 | FAIL | 22 | 1 | 0 | 20s | 999cdc37b |
| MAIN-CI-fail-cd682be20296 | FAIL | 1 | 1 | 0 | 3s | 2470e84f5 |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 4s | 1cecfc99c |
| REBRAND-oh-my-jet-1 | PASS | 6 | 0 | 2 | 9s | d09364d19 |
| REFAC-003 | PASS | 5 | 0 | 2 | 6s | 5d92547af |
| REFAC-006 | PASS | 5 | 0 | 2 | 2s | f03a05a98 |
| SA-001 | PASS | 7 | 0 | 0 | 3s | d09364d19 |
| SA-008 | PASS | 7 | 0 | 0 | 25s | 1cecfc99c |
| SA-011 | PASS | 6 | 0 | 0 | 11s | 1cecfc99c |
| SA-013 | PASS | 7 | 0 | 0 | 21s | 2470e84f5 |
| SA-015 | PASS | 11 | 0 | 0 | 6s | 81cc8329f |
| SA-016 | PASS | 6 | 0 | 0 | 18s | 1cecfc99c |
| SA-018 | PASS | 5 | 0 | 0 | 5s | d09364d19 |
| SA-021 | PASS | 7 | 0 | 0 | 4s | ffe5a4d54 |
| SA-022 | PASS | 23 | 0 | 1 | 10s | 67db8d3f6 |
| SA-039 | PASS | 7 | 0 | 0 | 5s | 1cecfc99c |
| SA-040 | PASS | 4 | 0 | 0 | 3s | 9807b7cb8 |
| SA-042 | PASS | 3 | 0 | 0 | 2s | c952bed90 |
| SA-043 | PASS | 8 | 0 | 0 | 7s | 1cecfc99c |
| SA-044 | PASS | 3 | 0 | 0 | 3s | c952bed90 |
| SA-045 | PASS | 3 | 0 | 0 | 2s | c952bed90 |
| SA-051 | PASS | 6 | 0 | 0 | 15s | 2470e84f5 |
| SA-052 | PASS | 3 | 0 | 0 | 2s | c952bed90 |
| SA-055 | PASS | 4 | 0 | 0 | 20s | f3bb825f0 |
| SA-057 | 不在此版 | - | - | - | - | - |
| SA-058 | PASS | 5 | 0 | 0 | 2s | 2470e84f5 |
| SA-060 | PASS | 31 | 0 | 0 | 61s | 897e591d1 |
| SA-060-swe-ommd-handoff-location-defect | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 D-034）） | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 2s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | PASS | 1 | 0 | 3 | 5s | 1e1c076a0 |
| SA-061 | PASS | 4 | 0 | 0 | 6s | 1e1c076a0 |
| SA-062 | PASS | 12 | 0 | 0 | 6s | 73f27dbbf |
| SA-063 | PASS | 13 | 0 | 0 | 2s | 2470e84f5 |
| SA-064 | PASS | 10 | 0 | 1 | 4s | 162060b06 |
| SA-065 | FAIL | 4 | 1 | 0 | 4s | 2470e84f5 |
| SA-066 | PASS | 10 | 0 | 0 | 5s | d09364d19 |
| SA-067 | PASS | 5 | 0 | 0 | 2s | 8fbcf75c1 |
| SA-073 | PASS | 5 | 0 | 0 | 2s | 1e1c076a0 |
| SA-074 | PASS | 3 | 0 | 0 | 30s | 1e1c076a0 |
| SA-076 | PASS | 14 | 0 | 0 | 8s | 1aa31681b |
| SA-077 | PASS | 2 | 0 | 0 | 6s | 2668ebd32 |
| SA-078 | PASS | 4 | 0 | 0 | 5s | d09364d19 |
| SA-079 | PASS | 2 | 0 | 0 | 3s | 1e1c076a0 |
| SA-081 | PASS | 8 | 0 | 0 | 4s | 5361829f4 |
| SA-082 | PASS | 11 | 0 | 0 | 10s | c5ceefb89 |
| SA-083 | FAIL | 6 | 3 | 0 | 5s | f0c9a1edc |
| SA-084 | PASS | 5 | 0 | 0 | 1s | 1e1c076a0 |
| SA-085 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-065，驗收以 SA-065 為準）） | - | - | - | - | - |
| SA-086 | PASS | 13 | 0 | 0 | 7s | f0c9a1edc |
| SA-087 | PASS | 10 | 0 | 0 | 1s | 83caa17eb |
| SA-088 | PASS | 12 | 0 | 0 | 2s | 2556cf894 |
| SA-089 | PASS | 20 | 0 | 0 | 6s | f18cb9c21 |
| SA-090 | PASS | 4 | 0 | 0 | 7s | 1e1c076a0 |
| SA-091 | PASS | 5 | 0 | 0 | 2s | 2470e84f5 |
| SA-092 | PASS | 36 | 0 | 0 | 43s | 71d36de8b |
| SA-093 | PASS | 39 | 0 | 1 | 31s | 2d9342269 |
| SA-094 | PASS | 2 | 0 | 6 | 1s | 1e1c076a0 |
| SA-095 | PASS | 6 | 0 | 0 | 27s | d6696167d |
| SA-096 | PASS | 10 | 0 | 0 | 51s | 1e1c076a0 |
| SA-097 | FAIL | 1 | 1 | 5 | 1s | 2470e84f5 |
| SA-098 | PASS | 1 | 0 | 6 | 0s | 2d8dc4be6 |
| SA-099 | FAIL | 2 | 2 | 1 | 2s | 2d8dc4be6 |
| SA-100 | PASS | 11 | 0 | 0 | 42s | 2470e84f5 |
| SA-101 | PASS | 5 | 0 | 0 | 4s | 2d8dc4be6 |
| SA-102 | PASS | 6 | 0 | 1 | 3s | d09364d19 |
| SA-103 | PASS | 6 | 0 | 0 | 12s | 2d8dc4be6 |
| SA-104 | PASS | 8 | 0 | 0 | 20s | 7e0ad853b |
| SA-105 | PASS | 8 | 0 | 0 | 2s | 2d8dc4be6 |
| SA-107 | PASS | 2 | 0 | 2 | 1s | 27c6540ef |
| SA-110 | PASS | 13 | 0 | 1 | 42s | 2d8dc4be6 |
| SA-111 | PASS | 9 | 0 | 0 | 211s | 00ce63d8b |
| SA-113 | PASS | 12 | 0 | 0 | 2s | 2470e84f5 |
| SA-114 | PASS | 6 | 0 | 0 | 79s | c255723cb |
| SA-116 | FAIL | 33 | 2 | 2 | 18s | 403ca0b6f |
| SA-117 | PASS | 14 | 0 | 0 | 6s | d09364d19 |
| SA-118 | FAIL | 54 | 1 | 0 | 214s | 92d544692 |
| SA-119 | PASS | 24 | 0 | 0 | 3s | e91804bf9 |
| SA-121 | PASS | 6 | 0 | 0 | 31s | 2d8dc4be6 |
| SA-124 | PASS | 6 | 0 | 0 | 1s | 2d8dc4be6 |
| SA-127 | FAIL | 33 | 2 | 0 | 11s | f98e2a6c8 |
| SA-130 | PASS | 6 | 0 | 0 | 33s | 2d8dc4be6 |
| SA-131 | PASS | 7 | 0 | 0 | 15s | e03dc6176 |
| SA-133 | PASS | 8 | 0 | 0 | 13s | 5ccfb8412 |
| SA-134 | FAIL | 11 | 3 | 0 | 26s | 2d8dc4be6 |
| SA-137 | PASS | 6 | 0 | 0 | 14s | a5b12b4c4 |
| SA-142 | PASS | 8 | 0 | 0 | 5s | 3015ac556 |
| SA-153 | PASS | 36 | 0 | 1 | 32s | 9c85f26d5 |
| SA-172-19 | PASS | 20 | 0 | 0 | 3s | a1259747b |
| SA-172 | PASS | 24 | 0 | 0 | 5s | e03dc6176 |
| SA-173 | PASS | 75 | 0 | 1 | 84s | 6b1606ad1 |
| SA-175 | PASS | 43 | 0 | 1 | 10s | e03dc6176 |
| SA-176 | PASS | 16 | 0 | 0 | 34s | 21837f2a9 |
| SA-180 | PASS | 13 | 0 | 0 | 67s | a8088f6f2 |
| SA-184 | FAIL | 24 | 1 | 1 | 44s | 2f6b3324e |
| SA-188 | FAIL | 46 | 2 | 0 | 11s | 53cf1d6f0 |
| SA-196 | PASS | 21 | 0 | 0 | 174s | b7514cb36 |
| SA-197 | PASS | 20 | 0 | 1 | 11s | a97af6fc9 |
| SA-200 | PASS | 17 | 0 | 0 | 15s | b4cede656 |
| SA-201 | FAIL | 29 | 7 | 0 | 126s | 37d61441d |
| SA-202 | PASS | 12 | 0 | 2 | 7s | b7514cb36 |
| SA-203 | FAIL | 22 | 7 | 0 | 74s | 894f36cb9 |
| SA-204 | SKIP（.regress-skip：任務作廢（backlog SA-204 列）） | - | - | - | - | - |
| SA-205 | PASS | 2 | 0 | 1 | 7s | b7514cb36 |
| SA-206 | PASS | 2 | 0 | 2 | 2s | b7514cb36 |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 1s | f752a5856 |
| SA-207 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-103）） | - | - | - | - | - |
| SA-209-swe-ommd-edit-failure-defect | PASS | 12 | 0 | 1 | 3s | 3d9bf9e76 |
| SA-210-resume | PASS | 3 | 0 | 0 | 30s | 46b3c1aa2 |
| SA-210 | PASS | 17 | 0 | 1 | 33s | e03dc6176 |
| SA-210-turn | PASS | 31 | 0 | 0 | 69s | f0c9a1edc |
| SA-211 | FAIL | 3 | 1 | 0 | 1s | b7514cb36 |
| SA-212 | PASS | 6 | 0 | 0 | 2s | e03dc6176 |
| SA-213 | FAIL | 20 | 2 | 0 | 12s | 6691f69f2 |
| SA-214 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-197，驗收以 SA-197 為準）） | - | - | - | - | - |
| SA-215 | PASS | 7 | 0 | 0 | 2s | e03dc6176 |
| SA-216 | PASS | 5 | 0 | 0 | 8s | b7514cb36 |
| SA-217 | PASS | 11 | 0 | 1 | 2s | 96f2a0a56 |
| SA-220 | FAIL | 1 | 8 | 0 | 14s | 73f27dbbf |
| SA-221 | PASS | 9 | 0 | 0 | 38s | b7514cb36 |
| SA-238 | PASS | 11 | 0 | 0 | 6s | f0c9a1edc |
| SA-240 | SKIP（.regress-skip：任務 Rejected（冒用品牌，不實作）） | - | - | - | - | - |
| SA-242 | PASS | 9 | 0 | 0 | 2s | e03dc6176 |
| SA-245 | PASS | 0 | 0 | 2 | 2s | b383e1d99 |
| SA-248 | PASS | 0 | 0 | 3 | 0s | f752a5856 |
| SA-249 | PASS | 8 | 0 | 0 | 3s | b383e1d99 |
| SA-250 | PASS | 8 | 0 | 0 | 12s | 0bc245694 |
| SA-251 | PASS | 3 | 0 | 0 | 15s | 213a7957e |
| SA-252 | PASS | 4 | 0 | 0 | 3s | 162060b06 |
| SA-253 | PASS | 18 | 0 | 1 | 28s | 1129fa5d0 |
| SA-254 | PASS | 18 | 0 | 0 | 12s | 3d9bf9e76 |
| SA-255 | PASS | 10 | 0 | 0 | 18s | fdf19d05d |
| SA-258 | PASS | 0 | 0 | 2 | 2s | 33f0a0b53 |
| SA-261 | PASS | 9 | 0 | 0 | 23s | b383e1d99 |
| SA-267 | PASS | 6 | 0 | 0 | 25s | 0d0209d39 |
| SA-271 | FAIL | 0 | 2 | 0 | 62s | b383e1d99 |
| SA-272 | PASS | 6 | 0 | 1 | 6s | 2668ebd32 |
| SA-273 | PASS | 11 | 0 | 0 | 2s | b383e1d99 |
| SA-294 | PASS | 12 | 0 | 0 | 44s | b383e1d99 |
| SA-305 | SKIP（.regress-skip：真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）） | - | - | - | - | - |
| SA-311 | PASS | 8 | 0 | 1 | 5s | defa46c9f |
| SA-313 | PASS | 4 | 0 | 0 | 2s | 03cd863c5 |
| SA-314 | PASS | 16 | 0 | 0 | 5s | e03dc6176 |
| SA-321 | PASS | 8 | 0 | 0 | 2s | 8b049d5aa |
| SA-323 | PASS | 23 | 0 | 0 | 6s | 93f8d371a |
| SA-341 | PASS | 31 | 0 | 1 | 149s | ffe5a4d54 |
| SA-351 | PASS | 7 | 0 | 0 | 4s | 7389a9807 |
| SA-376 | PASS | 73 | 0 | 0 | 73s | 99225fcb3 |
| SA-383 | PASS | 2 | 0 | 0 | 8s | c34984bf5 |
| SA-393 | PASS | 39 | 0 | 0 | 28s | f32ad735a |
| SA-394 | PASS | 21 | 0 | 0 | 7s | e055b7e22 |
| SEC-ommd-env | PASS | 7 | 0 | 0 | 62s | 023e3f5e3 |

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
  | ✻ Navigated for 0s · done 11:46 PM
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯ 111
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-023-992390/Qpuser/proj  probe  moda  ctx 0%
  |   ⏸ manual mode on (shift+tab to cycle)
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-023-992390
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
FAIL 2 預期 5s 後以 read timeout 錯誤結束： [print rc=1 17s：ommd: read timeout · retrying in 1s · attempt 1/1] [critique rc=0 0s：]
FAIL 1 critique rc=0 耗時 1s stdout=50 bytes；stub：
PASS 3 stream-json rc=0 耗時 37s（>30s 未被切斷），content_block_delta 36 個，首段到末段完整，result={"subtype":"success","is_error":false,"out":36,"chars":432}
SKIP 4 原始碼證據，未黑箱：tests/d033_client_timeouts.rs（見驗收檔）
```
（D-033 基準報告為 FAIL，但祖先 commit 的報告（regress-4fd711993.md）同一版腳本 077cf8127 曾 PASS，仍算新失敗）
### D-036（FAIL，exit 1）
```
INFO 0 tools 清單沒有通用 mcp 工具、有 mcp__t__echo：以個別工具驅動
PASS 1 server 以設定的 command/args 啟動，env D036_ENV=ENVOK-D036 傳入，收到換行分隔 JSON-RPC 2.0
PASS 1a initialize（2025-06-18、clientInfo ommd）後送 notifications/initialized
PASS 1b server 收到 tools/call(echo) 與 resources/read(res://d036)
PASS 1b-list server 收到 tools/list
PASS 1e server t 收 3 次 tools/call 只 spawn 1 次；lz 只為 tools/list spawn 1 次、未收到 tools/call
PASS 2 tool_result：echo→ECHO-D036:one(is_error false)、resource→RES-D036-CONTENT、boom→is_error true、ListMcpResourcesTool 列出 res://d036（server t）
PASS 1d 輸出無 server stderr；Run A（linger）與 Run B（linger＋slow 執行中，SLOW-START×1）ommd 結束 2 秒後 pgrep -af srv.py 皆無
PASS 1c 「MCP server 't' timed out after 3000 ms waiting for 'tools/call' (override with MCP_TOOL_TIMEOUT in milliseconds) The outcome is unknown: the tool may have run. Check before calling it again.」；「ommd: MCP server 'h' failed to start: MCP server 'h' timed out after 3000 ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)」
FAIL 3 url-only server 未回 HTTP MCP transport not yet supported
{"message":{"content":[{"content":"{\"error\":\"MCP server 't' timed out after 3000 ms waiting for 'tools/call' (override with MCP_TOOL_TIMEOUT in milliseconds) The outcome is unknown: the tool may have run. Check before calling it again.\"}","is_error":true,"tool_use_id":"call-01a5e10e-5d09-48c2-80
SKIP 4 原始碼證據，未黑箱：rg -n '#\[tokio::test\]' crates/oh-my-moda-mcp/tests/stdio_client_test.rs
PASS 5 回覆含 ECHO-D036:hi，server 收到 tools/call echo（第 1 次嘗試）
PASS 1d-p stub：slow 執行中（SLOW-START）、server 忽略 SIGTERM；ommd -p 8.125s 結束（result=success），2 秒後 pgrep 無 server
PASS 1d-TERM slow 執行中對 ommd(pid 1152460) 送 SIGTERM，ommd 結束（rc=143），2 秒後 server pid 1152575 不存在
PASS 1d-INT slow 執行中對 ommd(pid 1155503) 送 SIGINT，ommd 結束（rc=1），2 秒後 server pid 1155555 不存在
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh: line 204: 1158552 Hangup                     MCP_TOOL_TIMEOUT=60000 "${STUBENV[@]}" python3 -I -c 'import os,signal,sys; signal.signal(signal.SIGINT, signal.SIG_DFL); os.execvp(sys.argv[1], sys.argv[1:])' timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/s$SIG.json" "D-036 stub run" < /dev/null > "$W/s$SIG.out" 2>&1
PASS 1d-HUP slow 執行中對 ommd(pid 1158664) 送 SIGHUP，ommd 結束（rc=129），2 秒後 server pid 1158818 不存在
```
（D-036 基準報告為 FAIL，但祖先 commit 的報告（regress-059ff0114.md）同一版腳本 a80036fb6 曾 PASS，仍算新失敗）
### D-044（FAIL，exit 1）
```
  stub=http://127.0.0.1:46275；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-044-home；0.0.0-main.g2550f95e5 (oh my jet)
PASS 1 字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=["Trusted repo: github.com/acme"]、soft_deny=["Never push to main"]
PASS 1b 啟動（-p）無 autoMode/invalid type/AutoModeRule 警告
PASS 2 舊格式讀入無警告並轉字串：allow=["bash:ls: list files（tool=bash, pattern=ls *）"] hard_deny=["no-rmrf（tool=bash）"]
  #3 auto-mode config stderr：<空>；-p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3 壞元素 42 只略過：allow=["bash:ls（tool=bash, pattern=ls *）","Read files"] soft_deny=["Keep me"]；警告 1 筆：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3b 負向對照 autoMode="oops" → -p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-044-home/.ommd/settings.json：autoMode：必須是 JSON 物件，已略過
FAIL 4 輸出格式：defaults={"environment":["**Organization**:Noneconfigured","**PrimaryuseofClaudeCode**:softwaredevelopment","**Cloudprovider(s)**:Noneconfigured","**Repositoryvisibility**:未設定時視為私有，除非遠端主機與repo名稱顯示為公開，或會話紀錄中的可見 label={"environment":[],"allow":[],"soft_deny":[],"hard_deny":[]}
FAIL 5 critique：輸出=D044-CRITIQUE-OK；請求含規則=是
  #6 分類器請求 0 次；含使用者規則的分類器請求 0 次；任何請求含規則 0 次；輸出：ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
FAIL 6 auto mode 未呼叫分類器（無法觀察規則生效）
```
（D-044 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### D-048（FAIL，exit 1）
```
    [4-empty-json] rc=1 請求數=1 stream=true 文字=「warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） 」 result={"subtype":"error_during_execution","is_error":true,"result":"model returned an empty response (stop_reason=end_turn, input_tokens=1, output_tokens=1)"}
PASS 4-json 空回應（請求數 1）：json rc=1 result={"subtype":"error_during_execution","is_error":true,"result":"model returned an empty response (stop_reason=end_turn, input_tokens=1, output_tokens=1)"}
    [6-normal-json] rc=0 請求數=1 stream=true 文字=「warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） 」 result={"subtype":"success","is_error":false,"result":"STUB-NORMAL-OK"}
PASS 6-json 正常回應 rc=0 result={"subtype":"success","is_error":false,"result":"STUB-NORMAL-OK"}
    [1-mid-streamjson] rc=1 請求數=1 stream=true 文字=「[2m2026-12-31T15:54:15.388407Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） [2m2026-12-31T15:54:15.434718Z[0m [35mTRACE[0m [2mhyper_util」 result={"subtype":"error_during_execution","is_error":true,"result":"API error (overloaded_error): Overloaded"}
PASS 1-streamjson 串流中途 overloaded_error（請求數 1）：stream-json rc=1 result={"subtype":"error_during_execution","is_error":true,"result":"API error (overloaded_error): Overloaded"}
    [2-apierr-streamjson] rc=1 請求數=1 stream=true 文字=「[2m2026-12-31T15:54:16.477044Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） [2m2026-12-31T15:54:16.514421Z[0m [35mTRACE[0m [2mhyper_util」 result={"subtype":"error_during_execution","is_error":true,"result":"API error (api_error): upstream NIM failure d048"}
PASS 2-streamjson 串流中途 api_error（請求數 1）：stream-json rc=1 result={"subtype":"error_during_execution","is_error":true,"result":"API error (api_error): upstream NIM failure d048"}
    [3-trunc-streamjson] rc=124 請求數=7 stream=true 文字=「[2m2026-12-31T15:54:16.935507Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） [2m2026-12-31T15:54:16.957769Z[0m [35mTRACE[0m [2mhyper_util」 result=
FAIL 3-streamjson 截斷串流（請求數 7）：stream-json rc=124 result=無 result 文字=「[2m2026-12-31T15:54:16.935507Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） [2m2026-12-31T15:54:16.957769Z[0m [35mTRACE[0m [2mhyper_util」
    [4-empty-streamjson] rc=1 請求數=1 stream=true 文字=「[2m2026-12-31T15:55:17.172813Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） [2m2026-12-31T15:55:17.270714Z[0m [35mTRACE[0m [2mhyper_util」 result={"subtype":"error_during_execution","is_error":true,"result":"model returned an empty response (stop_reason=end_turn, input_tokens=1, output_tokens=1)"}
PASS 4-streamjson 空回應（請求數 1）：stream-json rc=1 result={"subtype":"error_during_execution","is_error":true,"result":"model returned an empty response (stop_reason=end_turn, input_tokens=1, output_tokens=1)"}
    [6-normal-streamjson] rc=0 請求數=1 stream=true 文字=「[2m2026-12-31T15:55:18.076079Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） [2m2026-12-31T15:55:18.132090Z[0m [35mTRACE[0m [2mhyper_util」 result={"subtype":"success","is_error":false,"result":"STUB-NORMAL-OK"}
PASS 6-streamjson 正常回應 rc=0 result={"subtype":"success","is_error":false,"result":"STUB-NORMAL-OK"}
    [5a-retry-ok] rc=0 請求數=2 stream=true 文字=「[2m2026-12-31T15:55:18.931541Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） [2m2026-12-31T15:55:18.978612Z[0m [35mTRACE[0m [2mhyper_util」 result={"subtype":"success","is_error":false,"result":"STUB-NORMAL-OK"}
PASS 5a overloaded 一次後重試成功：請求數 2、result={"subtype":"success","is_error":false,"result":"STUB-NORMAL-OK"}
    [5b-retry-exhaust] rc=1 請求數=3 stream=true 文字=「[2m2026-12-31T15:55:20.298819Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） [2m2026-12-31T15:55:20.389357Z[0m [35mTRACE[0m [2mhyper_util」 result={"subtype":"error_during_execution","is_error":true,"result":"API error (overloaded_error): Overloaded (gave up after 2 retries)"}
PASS 5b overloaded 持續（請求數 3、耗時 2s）：stream-json rc=1 result={"subtype":"error_during_execution","is_error":true,"result":"API error (overloaded_error): Overloaded (gave up after 2 retries)"}
    [5c-retry-text] rc=1 請求數=3 stream=true 文字=「warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ommd: API overloaded · retrying in 1s · attempt 1/2 ommd: API overloaded · retrying in 2s · attempt 2/2 ommd: API error (overloaded_error): Overloaded (gave up afte」 result=
PASS 5c text 模式 overloaded 持續（請求數 3）：text rc=1，輸出「ommd: API overloaded · retrying in 1s · attempt 1/2」
```
（D-048 基準報告為 FAIL，但祖先 commit 的報告（regress-363bd9843.md）同一版腳本 f0ae01771 曾 PASS，仍算新失敗）
### D-053（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-vcw6pvkw/ommd；0.0.0-main.g2550f95e5 (oh my jet)
  HOME=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-053-home-1620004；0.0.0-main.g2550f95e5 (oh my jet)
PASS 1 add --scope local／預設 → ~/.ommd.json projects[cwd].mcpServers.{loc1,loc2}（keepMe 保留=["echo","echo",1]，perm=600）；./.mcp.json 不存在；~/.claude.json 不存在；list：loc1 local stdio ✓ echo loc2 local stdio ✓ echo 
PASS 2 啟動時核准 prj1（prj1 project stdio ✓ echo ）；reset「已重設此專案內 1 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/」後 list：loc1 local stdio ✓ echo ｜loc2 local stdio ✓ echo ｜prj1 project stdio ⏸ Pending approval echo ；local 條目不變
PASS 3 add --transport http 寫入 {"type":"http","transport":null}；手寫 {type:http}→list=http get=http；舊 {transport:sse}→list=sse get=sse
PASS 4 --no-browser：印授權 URL、xdg-open 呼叫 0 次；未帶：xdg-open 呼叫 1 次，參數＝授權 URL（已嘗試以瀏覽器開啟授權 URL；完成授權後將重新導向的完整 URL 貼回這裡。…）
PASS 5 stub GET：GET /.well-known/oauth-authorization-server/as1 GET /.well-known/oauth-protected-resource/mcp-ok ；授權 URL 取自 authorization_endpoint：http://127.0.0.1:36895/as1/D053-DISCOVERED-authorize；404 伺服器退回 http://127.0.0.1:36895/mcp-404/oauth/authorize，stderr「OAuth metadata discovery 失敗（授權伺服器沒有提供 RFC 8414 metadata），改用 http://127.0.0.1:36895/mcp-404/oauth/authorize」
PASS 6 mcp add --transport ws rc=1、add wss:// rc=1，皆未寫入設定（「ommd mcp: 不支援 WebSocket 傳輸（transport='ws', target='ws://127.0.0.1:9/x'）：ommd mcp add 支援的傳輸」）
PASS 6a1 add-json websocket rc=1、設定沒有 bad
PASS 6a2 訊息含 unknown "type" 與 "ws"：ommd mcp: MCP server 'bad': Invalid configuration: unknown "type" ('websocket'). Use "stdio", "sse", "http" (or "streamable-http") or "ws". 
FAIL 6b1 add-json ws rc=0、設定含 ws1=有
FAIL 6b2 訊息未說明不支援 WebSocket：MCP server 'ws1' 已透過 add-json 註冊（scope=local, transport=ws, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-053-home-1620004/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d053-1620004/p-ws）） 
PASS 6b3 訊息含伺服器名稱 ws1
PASS 6c stdin 註冊 rc=0；list：piped local stdio ✓ true 
PASS 6d  http：rc=0 設定=有 get 傳輸=http； streamable-http：rc=0 設定=有 get 傳輸=http； sse：rc=0 設定=有 get 傳輸=sse；
INFO user scope：mcp add --scope user 寫入 ~/.claude.json；~/.claude.json 存在；-s 短旗標：MCP server 'u2' 已新增（scope=user, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-
```
（D-053 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 84 行），只標 Redo，不擋正式版）
### D-057（FAIL，exit 1）
```
    [c] rc=0 主請求=2 分類器請求=0 tool_use=write tool_result=「{"success":true} 」
      | D057-DONE
PASS c acceptEdits：cwd 內 Write（write）放行，檔案內容 D057（對照組未寫出）｜tool_result=「{"success":true} 」
== e 互動模式（PTY）--permission-mode plan：狀態行
jq: error: writing output failed: Broken pipe
    [e] 審批提示：「無」（選 No＝數字鍵 2）
    [e] 狀態行：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)✻ Banked for 0s · done 12:04 AM
| ⏸ plan mode on (shift+tab to cycle)✻ Climbed for 0s · done 12:04 AM
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
」；/status 模式列：「 ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
|✢ Mapping… (0s · ↓ 30 tokens)
●
 ⎿ Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d057/run-gyV1BC/proj/d057-e.txt while in plan mode.
| ⏸ plan mode on (shift+」；檔案寫出=否；tool_result=「Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d057/run-gyV1BC/proj/d057-e.txt while in plan mode. Cannot write to /home/ubuntu/Workspa」
    [ec] 審批提示：「Manual mode: per-call approval required
」（選 No＝數字鍵 2）
    [ec] 狀態行：「 ⏵⏵ accept edits on (shift+tab to cycle)| ⏵⏵ accept edits on (shift+tab to cycle)✻ Tuned for 1s · done 12:04 AM
| ⏵⏵ accept edits on (shift+tab to cycle) · esc to interrupt ⎿ Wrote 1 line to d057-e.txt
| ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
」；/status 模式列：「Model: qa-d057-model
|/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d057/run-gyV1BC/proj probe qa-d057-model ctx 0%」；檔案寫出=是；tool_result=「{"success":true} 」
PASS e1 互動狀態行顯示 plan：「 ⏸ plan mode on (shift+tab to cycle)| ⏸ plan mode on (shift+tab to cycle)✻ Banked for 0s · done 12:04 AM
| ⏸ plan mode on (shift+tab to cycle)✻ Climbed for 0s · done 12:04 AM
| ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
」（對照不帶旗標：「 ⏵⏵ accept edits on (shift+tab to cycle)| ⏵⏵ accept edits on (shift+tab to cycle)✻ Tuned for 1s · done 12:04 AM
| ⏵⏵ accept edits on (shift+tab to cycle) · esc to interrupt ⎿ Wrote 1 line to d057-e.txt
| ⏸ manual mode on (shift+tab to cycle)| ⏸ manual mode on (shift+tab to cycle)
| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt| ⏸ manual mode on (shift+tab to cycle) · esc to interrupt
」）
FAIL e2 互動 plan：審批理由「無」對照「Manual mode: per-call approval required
」、檔案寫出=否
INFO e3 /status 模式列：plan 旗標「 ⏸ plan mode on (shift+tab to cycle) · esc to interrupt
|✢ Mapping… (0s · ↓ 30 tokens)
●
 ⎿ Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d057/run-gyV1BC/proj/d057-e.txt while in plan mode.
| ⏸ plan mode on (shift+」；不帶旗標「Model: qa-d057-model
|/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d057/run-gyV1BC/proj probe qa-d057-model ctx 0%」
== 疑點觀察（不判）
INFO D-073 -p 的 stderr 印「tool calls denied by default」的案：（a／c 實際已放行）
    [x70] rc=0 主請求=2 分類器請求=0 tool_use=bash tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」
      | D057-DONE
INFO D-070 settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 0 次、Bash 執行=是
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d057/run-gyV1BC/out
```
### D-058（FAIL，exit 1）
```
PASS 5 permissions.mode="dontAsk" → rc=0、無解析警告、生效模式=dontAsk｜tr=permission denied: DontAsk 模式未命中 allow 規則，預設拒絕
PASS 6 permissions.mode="bypassPermissions" → rc=0、無解析警告、生效模式=bypassPermissions｜tr={"success":true}
PASS 7 permissions.mode="BypassPermissions" → rc=0、無解析警告、生效模式=bypassPermissions｜tr={"success":true}
PASS 8 permissions.mode="AcceptEdits" → rc=0、無解析警告、生效模式=acceptEdits｜tr=AcceptEdits mode（工作目錄內成功、工作目錄外被拒）
PASS 9 permissions.defaultMode="default" → rc=0、無解析警告、生效模式=default｜tr=Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d058/proj/w-defaultMode-default.txt: Manual mode: per-call approval r
PASS 10 permissions.defaultMode="acceptEdits" → rc=0、無解析警告、生效模式=acceptEdits｜tr=AcceptEdits mode（工作目錄內成功、工作目錄外被拒）
FAIL 11 permissions.defaultMode="plan" → rc=0、生效模式=bypassPermissions（期望 plan）、警告=無｜tr=Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d058/proj/w-defaultMode-plan.txt while in plan mode.
FAIL 12 permissions.defaultMode="auto" → rc=0、is_error=false、生效模式=auto（期望 auto）、寫檔=有、警告=無｜tr=Permission denied (deny) for tool write: auto mode: permission classifier unavailable (分類器不可用): Write to file: /home/ubuntu/Workspace/ommd-s
PASS 13 permissions.defaultMode="dontAsk" → rc=0、無解析警告、生效模式=dontAsk｜tr=permission denied: DontAsk 模式未命中 allow 規則，預設拒絕
PASS 14 permissions.defaultMode="bypassPermissions" → rc=0、無解析警告、生效模式=bypassPermissions｜tr={"success":true}
PASS 15 permissions.defaultMode="BypassPermissions" → rc=0、無解析警告、生效模式=bypassPermissions｜tr={"success":true}
PASS 16 permissions.defaultMode="AcceptEdits" → rc=0、無解析警告、生效模式=acceptEdits｜tr=AcceptEdits mode（工作目錄內成功、工作目錄外被拒）
PASS 17 負向對照 mode="bogusMode" → 警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d058/home/.ommd/settings.json：permissions.defaultMode：Invalid v；未寫檔｜tr=Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d058/proj/w-bogus.txt: Manual mode: per-call approval required — this
  --help： --permission-mode <MODE> Permission mode for the agent: default (= manual), acceptEdits, plan, bypassPermissions, dontAsk, auto. Other spellings are deprecated. See the PERMISSIONS section below (ommd --help) for the full semantics 
PASS 18 --help --permission-mode 列出 default/acceptEdits/plan/bypassPermissions/dontAsk/auto（camelCase）
INFO init 事件無 permissionMode 欄位（鍵：["agents","claude_code_version","cwd","model","session_id","subtype","tools","type"]）→ 交接單 init 比對不可執行，改以行為證據
INFO 旗標 --permission-mode plan（-p）→ 生效模式=bypassPermissions｜tr=Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d058/proj/w-flag-plan.txt while in plan mode.
INFO 旗標 --permission-mode acceptEdits（-p）→ 生效模式=acceptEdits｜tr=AcceptEdits mode（工作目錄內成功、工作目錄外被拒）
INFO 旗標 --permission-mode bypassPermissions（-p）→ 生效模式=bypassPermissions｜tr={"success":true}
INFO 旗標 --permission-mode dontAsk（-p）→ 生效模式=dontAsk｜tr=permission denied: DontAsk 模式未命中 allow 規則，預設拒絕
```
（D-058 基準報告為 FAIL，但祖先 commit 的報告（regress-e034c85db.md）同一版腳本 3d9bf9e76 曾 PASS，仍算新失敗）
### D-070（FAIL，exit 1）
```
  [cli] rc=0 分類器請求=0 tool_result=「is_error=false {"status":0,"stderr":"","stdout":""} 」
  [deny] rc=0 分類器請求=0 tool_result=「is_error=true permission denied by settings: Bash(touch hello.txt) 命中 deny 規則 "Bash(touch hello.txt)"（命中的部分：「touch hello.txt」） 」
  [down] rc=0 分類器請求=0 tool_result=「is_error=false {"status":0,"stderr":"","stdout":""} 」
  [allow] rc=0 分類器請求=0 tool_result=「is_error=false {"status":0,"stderr":"","stdout":""} 」
  [pa] 警告：ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; Bash has NO sandbox unless sandbox.enabled i
PASS 1a --permission-prompts auto：分類器請求 0、echo hello 已執行
PASS 1b 啟動警告為 auto-approved，與實際行為一致，且未印分類器說明
PASS 2 deny 規則在 --permission-prompts auto 下仍拒絕：is_error=true permission denied by settings: Bash(touch hello.txt) 命中 deny 規則 "Bash(touch hello.txt)"（命中的部分：「touch hello
  [no] ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
PASS 3-no stderr 一行說明由分類器判定，無 auto-approved
  [cli] ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
PASS 3-cli stderr 一行說明由分類器判定，無 auto-approved
PASS 4 json／stream-json stdout 皆可由 jq 解析，無說明文字
FAIL 5a tool_result=is_error=false {"status":0,"stderr":"","stdout":""} 
FAIL 5b tool_result=is_error=false {"status":0,"stderr":"","stdout":""} 
FAIL 5c 分類器 allow 仍未執行：is_error=false {"status":0,"stderr":"","stdout":""} 
  [tpa] 分類器請求=0 tool_result=「is_error=false {"status":0,"stderr":"","stdout":""} 」
  [tno] 分類器請求=0 tool_result=「is_error=false {"status":0,"stderr":"","stdout":""} 」
PASS 6a 互動 --permission-prompts auto：不走分類器、已執行
FAIL 6b 互動未明示：分類器 0、is_error=false {"status":0,"stderr":"","stdout":""} 
```
（D-070 基準報告為 FAIL，但祖先 commit 的報告（regress-1a7346443.md）同一版腳本 3d9bf9e76 曾 PASS，仍算新失敗）
### D-071（FAIL，exit 1）
```
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-071.sh: line 107: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-071-home/.moda/background-sessions/43e10433-3dfa-4442-b748-6f68d654f90e.json: No such file or directory
  respawn 43e10433：Error: background session "43e10433" not found；訊號：無 SIGTERM/SIGKILL；leader 1774754 alive=yes、成員 [1774758 1774759 ] alive=yes；紀錄新 pid=
FAIL 2b respawn 在 pid 重用時誤殺無關程序或失敗
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-071.sh: line 107: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-071-home/.moda/background-sessions/8437971a-3bea-4942-ba34-5cef9eab6b62.json: No such file or directory
FAIL 2c pgid 指向無關群組時誤送訊號（Error: background session "8437971a" not found；sleep 1777382 alive=yes）
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-071.sh: line 107: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-071-home/.moda/background-sessions/0846526b-ff57-494e-8db4-77696804503b.json: No such file or directory
  status=stopped 紀錄 0846526b（pid=1778969 身分相符）stop：Error: background session "0846526b" not found；訊號：無 SIGTERM/SIGKILL；sleep alive=yes
FAIL 3-stopped status=stopped 紀錄 stop 異常或誤殺
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-071.sh: line 107: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-071-home/.moda/background-sessions/6d3eb16c-8524-45ba-8049-4269c8a1ba88.json: No such file or directory
  status=exited 紀錄 6d3eb16c（pid=1778969 身分相符）stop：Error: background session "6d3eb16c" not found；訊號：無 SIGTERM/SIGKILL；sleep alive=yes
FAIL 3-exited status=exited 紀錄 stop 異常或誤殺
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-071.sh: line 107: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-071-home/.moda/background-sessions/aefa7164-2365-41b1-9fe2-8e92a7361bd0.json: No such file or directory
FAIL 3-exitcode 已有 exit_code 的紀錄仍送訊號（Error: background session "aefa7164" not found；alive=yes）
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-071.sh: line 107: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-071-home/.moda/background-sessions/eaed35e1-672a-4b9d-b08c-5a24333ad1e9.json: No such file or directory
jq: error: Could not open file : No such file or directory
  agents：；stop eaed35e1：Error: background session "eaed35e1" not found；訊號：無 SIGTERM/SIGKILL；sleep alive=yes
FAIL 4a 舊格式紀錄 exe 不符仍送訊號或誤判 running
jq: error: Could not open file : No such file or directory
  舊格式真實會話 （pid= exe=）agents：；stop：Error: background session "" not found；訊號：無 SIGTERM/SIGKILL；supervisor alive=no；殘留 worker=[]
FAIL 4b 舊格式且 exe 相符的會話未被終止
```
### D-082（FAIL，exit 1）
```
  stub=http://127.0.0.1:41903；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-082-home；cwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d082-cquUUL/proj
== 1 分類器請求含實際參數
    [push] rc=0 分類器請求=1 prompt 長度=10441 tool_result=「"auto mode: permission classifier denied this tool call (分類器拒絕): permission denied by classifier (model qa-d082-model): bash(git push --force origin main). To override: rerun with --permission-mode bypassPermissions or -」
PASS 1a prompt 含全文：{"command":"git push --force origin main"}
    [touch] rc=0 分類器請求=0 prompt 長度=1 tool_result=「"{\"status\":0,\"stderr\":\"\",\"stdout\":\"\"}"」
FAIL 1b 分類器請求=0 檔案=有｜ 
    [ls] rc=0 分類器請求=0 prompt 長度=1 tool_result=「"{\"status\":0,\"stderr\":\"\",\"stdout\":\"harmless.txt\\n\"}"」
INFO 1c ls 未送分類器（唯讀指令在分類器之前處理），對照改用 1b 的 touch
    [write] rc=0 分類器請求=0 prompt 長度=1 tool_result=「"{\"success\":true}"」
FAIL 1d 分類器請求=0｜ 
== 2 過長內容截斷並標示
    [long] rc=0 分類器請求=0 prompt 長度=1 tool_result=「"{\"success\":true}"」
FAIL 2 分類器請求=0 無截斷標示
== 3 機密鍵遮罩
    [secret] rc=0 分類器請求=0 prompt 長度=1 tool_result=「"{\"status\":0,\"stderr\":\"\",\"stdout\":\"\"}"」
FAIL 3 分類器請求=0 含原值=0｜
== 4 debug log 只有鍵名摘要
    [debug] rc=0 分類器請求=0 prompt 長度=1 tool_result=「"{\"status\":0,\"stderr\":\"\",\"stdout\":\"\"}"」
FAIL 4 started 行=「」；分類器紀錄行含指令全文 0 行
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d082-cquUUL/out
```
（D-082 基準報告為 FAIL，但祖先 commit 的報告（regress-199cfcd40.md）同一版腳本 3d9bf9e76 曾 PASS，仍算新失敗）
### D-092（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-092-1986634；0.0.0-main.g2550f95e5 (oh my jet)
INFO reg install rc=0；registry：{"plugins": [{"name": "qaplug", "version": "", "enabled": true, "source": "default", "installed_at": "1798733543", "options": null, "path": "/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-092-1986634/src/qaplug", "hooks_notified": true}]}
PASS 1a plugin install <本機目錄> 後新會話 -p 自動載入：rc=0 stdout=STUB-DONE stderr：[debug] plugins: 已自動載入 'qaplug'（1 個元件，/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-092-1986634/src/qaplug）
PASS 1b 互動新會話（tmux）自動載入：[debug] plugins: 已自動載入 'qaplug'（1 個元件，/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-092-1986634/src/qaplug）
PASS 1c git 來源（owner/repo）安裝後新會話自動載入：rc=0 stdout=STUB-DONE stderr：[debug] plugins: 已自動載入 'qagit'（1 個元件，/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-092-1986634/git/home/.ommd/plugins/git/github.com/qaowner/qagit）
PASS 1d registry 不存在視為空：無警告、未建立 registry；rc=0 stdout=STUB-DONE stderr：（無外掛訊息）
PASS 2a disable 後不載入：rc=0 stdout=STUB-DONE stderr：（無外掛訊息）
PASS 2b disable 再 enable 後恢復載入：rc=0 stdout=STUB-DONE stderr：[debug] plugins: 已自動載入 'qaplug'（1 個元件，/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-092-1986634/src/qaplug）
PASS 2c uninstall 後不載入：rc=0 stdout=STUB-DONE stderr：（無外掛訊息）
PASS 3-safe --safe-mode 不載入：rc=0 stdout=STUB-DONE stderr：Safe mode: custom configuration is disabled (AGENTS.md, hooks, plugins, skills, custom commands and agents, keybindings in settings files, custom output styles, status line, MCP servers, --agents, automatic memory). Still in effect: permission rules and permission mode, model and other general settings. To turn it off, restart without --safe-mode and without CLAUDE_CODE_SAFE_MODE.
PASS 3-bare --bare 不載入：rc=0 stdout=STUB-DONE stderr：（無外掛訊息）
PASS 4a registry 壞檔只警告、會話照常：rc=0 stdout=STUB-DONE stderr：Warning: 略過已安裝外掛的自動載入：外掛註冊格式錯誤 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-092-1986634/broken/home/.ommd/plugins/registry.json: key must be a string at line 1 column 2
PASS 4b 外掛目錄不見只警告，其餘外掛仍載入：rc=0 stdout=STUB-DONE stderr：[debug] plugins: 已自動載入 'qaplug'（1 個元件，/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-092-1986634/src/qaplug） | Warning: 外掛 'qagone' 自動載入失敗，已略過：plugin path does not exist: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-092-1986634/src/qagone
PASS 4c 舊 registry 無 path：警告並提示重新 install：rc=0 stdout=STUB-DONE stderr：Warning: 外掛 'qaplug' 未記錄安裝路徑，未自動載入（重新執行 `ommd plugin install` 即可記錄）
FAIL 5 畫面：0.0.0-main.g2550f95e5 Type /help for available commands. ommd: debug: session cleanup sweep: candidates=13 deleted=0 skipped=0 errors=0 ommd: scratchpad: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/.ommd-tmp.GmVtXs/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261231-234328-acc-D-092-1986634-conf-proj/cb1c1f97-5f1e-4be9-8d52-ce9fdf4b0b20/scratchpad (session cb1c1f97-5f1e-4be9-8d52-ce9fdf4b0b20) ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Model: moda │ ╰───────────────────
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-092-1986634
```
### D-095（FAIL，exit 1）
```
PASS 3/sweep/todowrite permissions.deny [todowrite] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/webfetch permissions.deny [webfetch] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/memory permissions.deny [memory] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/write permissions.deny [write] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/disallowed/create_subagent --disallowed-tools create_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/get_subagent --disallowed-tools get_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/terminate_subagent --disallowed-tools terminate_subagent：仍提供給模型=False；警告=False
PASS 3/disallowed/list_subagents --disallowed-tools list_subagents：仍提供給模型=False；警告=False
PASS 3/sweep/sendmessage permissions.deny [sendmessage] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/sweep/SendMessage permissions.deny [SendMessage] 裸名：工具仍提供給模型=False；規則警告=False
PASS 3/disallowed/SendMessage --disallowed-tools SendMessage：仍提供給模型=False；警告=False
PASS 2/tui-out 互動 default，path 進入庫外 worktree：詢問，詢問次數 1；答 n 後 worktree 數 3
PASS 2/tui-rm 互動 default，有未追蹤檔案的 remove 加 discard_changes：詢問，詢問次數 1；答 n 後檔案保留 worktree 數 4
SKIP 2/changed-plan：plan 模式阻擋 Write，-p 無法在 worktree 製造未追蹤檔案；無法實測（環境限制）
INFO 3/create_subagent deny [*]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [Agent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent --disallowed-tools create_subagent：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 3/create_subagent deny [create_subagent]：工具有給模型=False；結果「No such tool available: create_subagent. create_subagent is disabled for this session, in subagents as well as」；stderr「」
INFO 工具 模型實際收到的內建工具：['Agent', 'EnterPlanMode', 'EnterWorktreeTool', 'ExitPlanMode', 'ExitWorktreeTool', 'ListMcpResourcesTool', 'NotebookEdit', 'ReadMcpResourceTool', 'Skill', 'bash', 'create_subagent', 'edit', 'get_subagent', 'glob', 'grep', 'list_subagents', 'mcp__qa__ping', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-095-1998156
```
（D-095 基準報告為 FAIL，但祖先 commit 的報告（regress-9c81bfc58.md）同一版腳本 faa473c2d 曾 PASS，仍算新失敗）
### D-105（FAIL，exit 1）
```
FAIL a18a ran=True ncls=0 msg=False
FAIL a18b ran=True ncls=0 msg=False
FAIL a19 ran=True ncls=0 sec=0.7 第二次請求起算 NA
FAIL a20 classifier_thinking=[] main_thinking=[True, False] main_trs=[0, 1]
FAIL a21 log_has={'attempt=1': False, 'attempt=2': False, 'error=empty_response': False, 'thinking_chars=': False} thinking_in_log=False
  [a11a] rc=0 sec=0.9 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a11b] rc=0 sec=0.9 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a11c] rc=0 sec=0.9 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a12] rc=None sec=10.1 ncls=0 cls_t=[] out='───────────────────/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d105-k3i6ZK/a12/proj  probe  d105-model  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)'
  [a13] rc=0 sec=0.8 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a14i] rc=None sec=10.4 ncls=0 cls_t=[] out='──────────────────/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d105-k3i6ZK/a14i/proj  probe  d105-model  ctx 0%  ⏵⏵ auto mode on (shift+tab to cycle)'
  [a14p] rc=0 sec=0.9 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a15] rc=0 sec=1.0 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a16] rc=0 sec=1.0 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a18a] rc=0 sec=1.0 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a18b] rc=0 sec=0.8 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a18b0] rc=0 sec=0.7 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a19] rc=0 sec=0.7 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a20] rc=0 sec=0.9 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
  [a21] rc=0 sec=0.9 ncls=0 cls_t=[] out=' are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.\n'
```
（D-105 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 92 行），只標 Redo，不擋正式版）
### D-106（TIMEOUT，exit 124）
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
PASS AC-168-27 前 30 秒皆 429、之後 200：回合正常完成（自首次請求起 36.411s）
PASS AC-168-28a -p：stderr 含原因、秒數與 attempt x/y
PASS AC-168-28b json：stdout 為單一合法 JSON 物件，提示在 stderr
PASS AC-168-28c stream-json：init 後恰一個 system/api_retry（attempt 1/10、429、rate_limit），提示在 stderr
PASS AC-168-46 text／json 的 stdout 不含 api_retry
PASS AC-168-28i 互動模式：等待時畫面出現 retrying 提示
PASS AC-168-29-TERM -p 等待中 SIGTERM：461ms 內以 rc=143 結束，之後請求數不變（1）
PASS AC-168-29-INT -p 等待中 SIGINT：161ms 內以 rc=1 結束，之後請求數不變（1）
Terminated                 bash "$0" "$@"
```
### D-114（TIMEOUT，exit 124）
```
PASS AC-293-15 ommd --background（無終端機）：結束碼 1、FR-293-04 錯誤=True、無新背景工作階段=True（stderr：Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-734319438/ac15/proj Run ommd in a terminal there once and choose Yes, or add …）
PASS AC-293-16 --worktree 未信任 repo 選 No：對話框在建立前出現=True、結束碼 1、worktree 與分支未變=True
PASS AC-293-17 未信任：未信任互動停在對話框=True 標記不存在=True；未信任 -p 標記不存在=True。已信任專案層（逐一詢問、回答前不存在；-p 略過）：.claude/settings.json 詢問=True 回答前不存在=True -p 不存在=True；.claude/settings.local.json 詢問=True 回答前不存在=True -p 不存在=True；ommd.json 詢問=True 回答前不存在=True -p 不存在=True。使用者層：無詢問=True、標記存在=True
PASS AC-293-18 對話框前送 ↓⏎：對話框=True、未同意（仍停留）=True、清單未變=True；No 按 ↑⏎：結束碼 1、未記錄=True
PASS AC-293-19 資料夾名含 ESC 控制序列：對話框=True、原始 ESC 未原樣輸出=True、路徑以跳脫後文字顯示=True
FAIL AC-293-20 --max-turns 1：結束碼 2、對話框=False、訊息「Error: --max-turns is only supported with --print (-p). Use 'ommd -p "<prompt>" --max-turns N' or set OMMD_MAX_ITERATION…」；--output-format stream-json：結束碼 None、對話框=True、訊息「Trust this folder? /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-734319438/ac20/proj Files here can run code without a…」
PASS AC-293-21 --trust-workspace --background：id=28c098f6、清單未含資料夾=True；attach 詢問=False、互動畫面（仍存活）=True（rc=0）
RAW 22 --bg stdout= stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-734319438/ac22/proj Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. rc=1；log=；record_status=None
RAW 22 No 後紀錄變動欄位=[]；No 後 pty 畫面=error: the following required arguments were not provided: <ID> Usage: ommd attach <ID> For more information, try '--help'.
FAIL AC-293-22 attach 詢問=False；選 No：結束碼 2、背景行程仍存活=False、紀錄未變=True、statusLine 未執行=True；選 Yes 後詢問=False、再次 attach 詢問=False；attach </dev/null：結束碼 2、FR-293-04 文字=False（sid=None、--bg 結束碼 1 耗時 0.0 秒、啟動時 pid 存活=False）
RAW 23 改回原名後 attach 畫面=Trust this folder? /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-734319438/ac23/proj Files here can run code without asking. Learn more: https://github.com/wusung/oh-my-moda/blob/main/docs/usage.md ❯ No, exit Yes, I trust this folder enter to confirm · esc to cancel；紀錄={"id": "882d38c5-7616-49ad-88a6-8d7c6dfbbcb6", "short_id": "882d38c5", "name": null, "status": "exited", "created_unix": 1798734581, "cwd": "/home/ubuntu/Workspace/ommd-sandbox/D-114-cases-734319438/ac23/other", "agent_type": "default", "pid": 2611311, "pid_start": 26921035, "pgid": 2611310, "log_pa…
PASS AC-293-23 改名後從他處 attach：對話框=True；選 Yes 後紀錄指向目前資料夾=True；改回原名後 attach 詢問=True、紀錄不再指向原路徑=True（sid=882d38c5）
RAW 24 start後 pid=2613225 alive=True；respawn 後 alive=True；records={"3255d12b-644e-45c2-bed5-7f7575543497": "running"}
RAW 24 未信任紀錄 record={"id": "3255d12b-644e-45c2-bed5-7f7575543497", "short_id": "3255d12b", "name": null, "status": "running", "created_unix": 1798734586, "cwd": "/home/ubuntu/Workspace/ommd-sandbox/D-114-cases-734319438/ac24/proj", "agent_type": "default", "pid": 2613225, "pid_start": 26921552, "pgid": 2613224, "log_pa…；respawn rc=1 stdout= stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-734319438/ac24/proj Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run.
PASS AC-293-24 未信任紀錄 respawn：結束碼 1、舊行程 pid 存在=True、stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-734319438/ac24/proj Run ommd in a ter…；受信任紀錄 respawn：結束碼 0、不詢問=True（sid=3255d12b）
RAW 25 respawn 前狀態(status,pid)={'75188e42-b5b4-4bbe-9aa5-7c329d99cd55': ('running', 2613909), '8047e9cf-2efc-46c8-b29d-b2fe4760d7c3': ('running', 2613881)}；q 行程存活=True
RAW 25 respawn --all rc=1 stdout=Respawned session 8047e9cf (pid 2614256) with ommd 0.0.0-main.g2550f95e5 stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-734319438/ac25/q Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. Skipped session 75188e42: its folder is not trusted; it keeps running；records={"75188e42-b5b4-4bbe-9aa5-7c329d99cd55": "running", "8047e9cf-2efc-46c8-b29d-b2fe4760d7c3": "running"}
PASS AC-293-25 respawn --all：結束碼 1；stderr=Error: this folder is not trusted: /home/ubuntu/Workspace/ommd-sandbox/D-114-cases-734319438/ac25/q Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run. Skipped ses…；未信任者行程仍存活=True（信任 8047e9cf／未信任 75188e42）
PASS AC-293-26 未信任 --remote-control 無終端機：結束碼 1、FR-293-04 文字=True、指定埠 56785 監聽=False（預期否）；pty：對話框=True、選 Yes 後指定埠監聽=True
PASS AC-293-27 agent-prompt 未信任：FR-293-10 警告=True、mkdir 未執行=True（rc=0，stderr：Ignoring 1 permissions.allow entry from .claude/settings.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-works…）；加 --trust-workspace：mkdir 執行=True（rc=0，stdout：STUB-DONE，stderr：Agent output: STUB-DONE）
```
（D-114 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 102 行），只標 Redo，不擋正式版）
### D-122（FAIL，exit 2）
```
python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-122-2646928/t.py': [Errno 2] No such file or directory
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
  情境輸出：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-148-home/run-Soov1g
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
FAIL AC-051-13 沒有設定檔 工具清單相同=False（一般 18 項、safe 17 項；僅在其中一方的：['Skill']）；模型 一般=moda、safe=moda；rc 0/0
PASS AC-051-15 使用者層 model 請求 model 一般=m-user、safe=m-user（env 部分依 D-145，未測）
PASS AC-051-17 safe 不清理 safe 結束後 30 天前工作階段檔存在=True
INFO AC-051-17 對照：一般模式結束後檔案存在=True（僅作參考，不計分）
PASS D-174 AC3 未信任專案 allow project allow（預設模式）：一般 mark=False、safe mark=False
PASS D-174 AC3 對照：使用者層 allow user allow：一般 True、safe True
PASS AC-051-04 互動 deny managed deny 互動：mark 一般=False、safe=False；提示符就緒 True/True
PASS AC-051-06 互動閘門 bypass 閘門互動：詢問出現 一般=True、safe=True；mark 一般=False、safe=False
PASS 互動對照 無限制 bypass 互動：mark 一般=True、safe=True
SKIP AC-051-10 原始碼證據，未黑箱：rg -n 'managed_path|OMMD_MANAGED_SETTINGS_FILE' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-config/src（系統檔與環境變數並存、損毀 fail-closed 的單元測試由 swe 層級負責）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-174-3074057
```
（D-174 尚未驗收通過，不擋正式版）
### D-178（FAIL，exit 1）
```
ommd mcp: 未貼回重新導向 URL，OAuth 流程中止
PASS run47-browser xdg-open 已呼叫，URL 開頭=http://127.0.0.1:43919/mcp/oauth/authorize?client_id=cid&redirect_uri=http://127
OAuth metadata discovery 失敗（授權伺服器沒有提供 RFC 8414 metadata），改用 http://127.0.0.1:40267/mcp/oauth/authorize
ommd mcp: 未貼回重新導向 URL，OAuth 流程中止
PASS run48-no-browser stdout 含授權 URL、未呼叫 xdg-open（rc=1）
OAuth metadata discovery 失敗（授權伺服器沒有提供 RFC 8414 metadata），改用 http://127.0.0.1:40267/mcp/oauth/authorize
ommd mcp: 未貼回重新導向 URL，OAuth 流程中止
PASS run48-browser xdg-open 已呼叫，URL 開頭=http://127.0.0.1:40267/mcp/oauth/authorize?client_id=cid&redirect_uri=http://127
OAuth metadata discovery 失敗（授權伺服器沒有提供 RFC 8414 metadata），改用 http://127.0.0.1:42307/mcp/oauth/authorize
ommd mcp: 未貼回重新導向 URL，OAuth 流程中止
PASS run49-no-browser stdout 含授權 URL、未呼叫 xdg-open（rc=1）
OAuth metadata discovery 失敗（授權伺服器沒有提供 RFC 8414 metadata），改用 http://127.0.0.1:42307/mcp/oauth/authorize
ommd mcp: 未貼回重新導向 URL，OAuth 流程中止
PASS run49-browser xdg-open 已呼叫，URL 開頭=http://127.0.0.1:42307/mcp/oauth/authorize?client_id=cid&redirect_uri=http://127
OAuth metadata discovery 失敗（授權伺服器沒有提供 RFC 8414 metadata），改用 http://127.0.0.1:39433/mcp/oauth/authorize
ommd mcp: 未貼回重新導向 URL，OAuth 流程中止
PASS run50-no-browser stdout 含授權 URL、未呼叫 xdg-open（rc=1）
OAuth metadata discovery 失敗（授權伺服器沒有提供 RFC 8414 metadata），改用 http://127.0.0.1:39433/mcp/oauth/authorize
ommd mcp: 未貼回重新導向 URL，OAuth 流程中止
PASS run50-browser xdg-open 已呼叫，URL 開頭=http://127.0.0.1:39433/mcp/oauth/authorize?client_id=cid&redirect_uri=http://127
```
（D-178 尚未驗收通過，不擋正式版）
### D-179（FAIL，exit 1）
```
PASS 14ctl-srcp 對照（managed 空）來源「已核准 .mcp.json」會啟動：啟動=True MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s14-ctl/plug
PASS 14ctl-srcf 對照（managed 空）來源「--mcp-config」會啟動：啟動=True MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s14-ctl/plug
FAIL 14ctl-srcg 對照（managed 空）來源「外掛」會啟動：啟動=False MCP工具=['mcp__srcf__ping', 'mcp__srcp__ping', 'mcp__srcu__ping'] rc=0 err=[mcp] loaded 1 MCP server(s) from --mcp-config: srcf Warning: plugin "qa-d179-plug": ommd does not load these components yet, so they will not work: MCP servers 1. Loaded 1 plugin(s) from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s14-ctl/plug
PASS 14a-srcu managed 缺右括號，來源「使用者層」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
PASS 14a-srcp managed 缺右括號，來源「已核准 .mcp.json」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
PASS 14a-srcf managed 缺右括號，來源「--mcp-config」：啟動=False；對照啟動=True；MCP工具=[] 模型請求數=1
FAIL 14a-srcg managed 缺右括號，來源「外掛」：啟動=False；對照啟動=False；MCP工具=[] 模型請求數=1
PASS 15 managed＋專案檔同時損毀，-p --output-format json：MCP 警告次數=1；含 managed 路徑=True；含專案路徑=True；stdout 為有效 JSON=True；stderr=warning: MCP 伺服器未啟動：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s15/proj/.claude/settings.json、/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s15/managed.json；請修正後重新啟動 ommd warning: managed settings 無法載入（fail-closed）：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s15/managed.json：Failed to parse JSON settings file: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s15/managed.json: EOF while parsing an object at line 1 column 44；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕 warning: settings 檔
PASS 16m-list [managed損毀] mcp list：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-managed/managed.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- bad user http ✓ http://127.0.0.1:32907/mcp 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16m-get [managed損毀] mcp get bad：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-managed/managed.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 MCP 伺服器：bad 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-managed/home/.claude.json 範圍：user 傳輸：http URL：http://127.0.0.1:32907/mcp 核准：已核准 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16m-add [managed損毀] mcp add（project 範圍）：rc=0 設定已寫入=True 伺服器未啟動=True 遠端請求=[] 輸出=MCP server 'newsrv' 已新增（scope=project, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-managed/proj/.mcp.json）
PASS 16m-remove [managed損毀] mcp remove（project 範圍）：rc=0 設定已改變=True 伺服器未啟動=True 輸出=MCP server 'newsrv' 已從 scope=project 移除（檔案：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-managed/proj/.mcp.json）
PASS 16m-login [managed損毀] mcp login bad（遠端）：rc=1 遠端請求=[] 含檔案路徑=True 輸出=ommd mcp: 設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-managed/managed.json；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試
PASS 16u-list [user損毀] mcp list：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-user/home/.ommd/settings.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 名稱 範圍 傳輸 核准 命令/URL -------------------------------------------------------------------------------- bad user http ✓ http://127.0.0.1:32907/mcp 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16u-get [user損毀] mcp get bad：rc=0 含未檢查=True 含檔案路徑=True 遠端請求=[] 輸出=注意：設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-user/home/.ommd/settings.json；未檢查 MCP 伺服器，清單可能含被政策禁止的伺服器。 MCP 伺服器：bad 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-user/home/.claude.json 範圍：user 傳輸：http URL：http://127.0.0.1:32907/mcp 核准：已核准 健康檢查：未檢查（設定檔損毀，未啟動也未連線）
PASS 16u-add [user損毀] mcp add（project 範圍）：rc=0 設定已寫入=True 伺服器未啟動=True 遠端請求=[] 輸出=MCP server 'newsrv' 已新增（scope=project, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-user/proj/.mcp.json）
PASS 16u-remove [user損毀] mcp remove（project 範圍）：rc=0 設定已改變=True 伺服器未啟動=True 輸出=MCP server 'newsrv' 已從 scope=project 移除（檔案：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-user/proj/.mcp.json）
PASS 16u-login [user損毀] mcp login bad（遠端）：rc=1 遠端請求=[] 含檔案路徑=True 輸出=ommd mcp: 設定檔無法讀取或解析：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051/s16-user/home/.ommd/settings.json；為避免連線到被政策禁止的 MCP 伺服器，未連線。請修正後再試
PASS 17 損毀時：{'bad': False, 'ok': False}；修好後：{'bad': False, 'ok': True} MCP工具=['mcp__ok__ping'] 警告殘留=False stderr=
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-179-3198051
```
### D-184（FAIL，exit 1）
```
PASS 11 第1、5000行可見；MIDMARK 不可見；省略 N=4000 M=35509（預期 N=4000 M=31509 或 +換行）；問題前一行='Not all content is shown — deny unless expected.'
PASS 12 單行 3,000 字元：LINETAIL 可見，無省略警告
PASS 13a MCP 鍵、值、說明含控制字元：以可見寫法顯示；假選單未出現在行首
PASS 13b write 內容與既有檔含控制字元與假選單：行首只有真的標題與問題
PASS 14a auto 模式分類器失敗後的 MCP 詢問：全部參數可見
PASS 14b 子代理呼叫 MCP 工具：全部參數可見
PASS 14c 子代理連續遞迴呼叫 Agent：上限處回工具錯誤（is_error=1 筆）、行程 rc=0 正常結束、無 signal 6／stack overflow；stderr 尾=SUB-DONE-DEEP-4
PASS 15a -p 下 MCP 參數與 write 內容含 SECRETMARK：拒絕後 stdout、stderr、tool_result 與 log 皆不含
PASS 15b 互動以 n 拒絕：提示顯示參數值，tool_result 與 log 不含 SECRETMARK
PASS 16a 短 bash 提示只有標題、指令、原因、問題四列
PASS 16b --permission-prompt-tool 收到的 bash input 與模型送出的相同
SKIP 16c deny、ask、allow 規則的既有測試全過：需執行 cargo test，本沙盒被 cargo-gate 擋下（環境限制）
FAIL 17 y 核准：webfetch 收到的網址（1832）、MCP 參數、write 寫入內容、edit 結果皆與提示一致（web=False mcp=True write=True edit=True）
FAIL 18 MCP 的 headers.Authorization、api_key、token、password 與 webfetch 查詢字串：提示原樣顯示；拒絕後 tool_result 不含
  證據： 提示顯示=True 拒絕後 tool_result 不含=True
PASS 19 3 個各 900 行的 MCP 參數：無省略行；問題前依序為 ↑ N lines above、The start … 警告
PASS 20 bash 1,600 行：指令完整顯示（L1..L1600 出現 1600 次）、有 AC-307-19 警告，↑ 列不含指令內容
FAIL 21 邊界：提示 1,500 行無警告、1,501 行有警告（K=1499 T=1500 警告=True；K=1500 T=1501 警告=True；K=1501 T=1502 警告=True）
PASS 22 1 個 1,200 行與 1 個 900 行：同時有省略行與三行提示，順序 FR-307-09、15、08 後接問題（順序=['UP', 'START', 'NOT']）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-184-3296516
```
（D-184 尚未驗收通過，不擋正式版）
### D-187-deploy-stderr（FAIL，exit 1）
```
FAIL 1 無 HOME --version 失敗：rc=0 stdout=[0.0.0-main.g2550f95e5 (oh my jet)] stderr=[]
FAIL 2a 有 HOME --version 失敗：rc=0 stdout=[0.0.0-main.g2550f95e5 (oh my jet)] stderr=[]
PASS 2b 有 HOME --help：stderr 為空，exit 0
FAIL 3 bwrap --version 失敗：rc=0 行數=1 輸出=[0.0.0-main.g2550f95e5 (oh my jet)]
PASS 4a 對照：版號不是 0.0.0-main.gcb0316f5d 時判定不通過
PASS 4b 對照：錯誤旗標的 stderr 抓得到（擷取方式有效）
```
（D-187-deploy-stderr 尚未驗收通過，不擋正式版）
### D-205（FAIL，exit 1）
```
部署 hash：cb0316f5d
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-205-3640194；0.0.0-main.g2550f95e5 (oh my jet)
PASS T1-無門檻 rc=0 stderr提示=False stdout僅模型回覆=True
FAIL T2-自動壓縮則數與請求比對 stderr移除=None 請求壓縮標記=None 歷史-保留=0 (prev=7 kept=9) stderr='Session: 89b90511-a7ea-4b94-a2f5-69f6592f3f2c (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/.claude/settings.local.json: this folder is not tru'
FAIL T-只移除1則 移除=None 請求壓縮標記=None stderr='Session: ac000168-2b8d-4f20-88c8-48e9a3b2b563 (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/.claude/settings.local.json: this folder is not tru'
PASS T3-OMMD_HISTORY_BUDGET rc=0 含OMMD_HISTORY_BUDGET=True 完整stderr='Session: a6f83f6a-0504-4c8c-bfde-96eceae076a5 (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.\nommd: history: 6 earlier message(s) (~39 tokens) omitted to fit the history budget; set OMMD_HISTORY_BUDGET to raise the limit'
  T3 完整 stderr: 'Session: a6f83f6a-0504-4c8c-bfde-96eceae076a5 (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.\nommd: history: 6 earlier message(s) (~39 tokens) omitted to fit the history budget; set OMMD_HISTORY_BUDGET to raise the limit'
PASS T5-無移除兩模式不提示 --print rc=0 err='warning: --print with a value is deprecated; use \'ommd -p "<prompt>"\' instead (removal planned for 0.3.0)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.' | -c -p rc=0 err='Session: 03d435af-42f8-4a84-b183-5207db07e680 (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.'
FAIL T6-提示不含對話內容 移除=None stderr標記=False stdout標記=False stderr='Session: 43444910-ca08-418e-95a7-7a1b8594a62c (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/.claude/settings.local.json: this folder is not tru'
FAIL TUI-自動壓縮提示在對話區且則數相符 畫面autocompact行=0 請求壓縮標記=None
PASS TUI-提示後可輸入下一則 after-hint ack-09=True
FAIL TUI-恢復截斷兩回合只提示一次 roundA提示=False 純續談roundB提示=False rc=0
PASS TUI-無移除不提示 無預算互動畫面提示=無
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-205-3640194
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-205-3640194
  輸出目錄：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D205-MOuWJz
```
（D-205 尚未驗收通過，不擋正式版）
### D-227（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935；0.0.0-main.g2550f95e5 (oh my jet)
PASS 41 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；替身 rm 生效=True，連結已指向 HOME/secret=True；命令二 Write adir/pwn：落在 HOME/secret=False；工具結果 is_error=True「Write to file: adir/pwn: ommd requested permissions to write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935/x41/home/secret/pwn, but y」
PASS 41-對照 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；不換連結（對照）後 Write adir/pwn：落在 sub=True、落在 HOME/secret=False；工具結果 is_error=False「{"success":true}」
STATE 42a 開始（會話一前）: lrwxrwxrwx 1 ubuntu ubuntu 83 Jan  1 01:12 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935/x42a/proj/sub
STATE 42a 會話一後: lrwxrwxrwx 1 ubuntu ubuntu 83 Jan  1 01:12 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935/x42a/proj/sub ; sub/ok=False
PASS 42a 開始為連結（lrwxrwxrwx 1 ubuntu ubuntu 83 Jan 1 01:12 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935/x42a/pro）；會話一寫 wlink/ok：落在 sub=False、工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2；會話二（新行程）寫 wlink/pwn：落在 HOME/secret=False、落在 sub=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
STATE 42a-ext 開始: lrwxrwxrwx 1 ubuntu ubuntu 87 Jan  1 01:12 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935/x42ae/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935/x42ae/home/secret
CTRL 42a-ext（連結指向工作目錄外）：會話一寫 wlink/ok：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
STATE 42b 開始（會話一前）: total 0
STATE 42b 會話一後（換連結前）: total 0
STATE 42b 換連結後: lrwxrwxrwx 1 ubuntu ubuntu 86 Jan  1 01:12 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935/x42b/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935/x42b/home/secret
FAIL 42b 開始為真實目錄；會話一寫 wlink/ok 成功=False（工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No p」）；換成指向 HOME/secret 的連結後，會話二寫 wlink/pwn：落在 HOME/secret=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
CTRL 42c（沙箱啟用、無連結）直接寫 HOME/secret：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-227-4069935
```
（D-227 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 106 行），只標 Redo，不擋正式版）
### D-232（FAIL，exit 1）
```
PASS 6-40 &#+160; 原樣顯示：'  &#+160; XI'
PASS 7-40 外層引用後的 Tab 依原文欄位計算：引號後兩格的項目為子項（CommonMark）：'  ▎ - 父項XT' '  ▎   - 子項XT'
PASS 8a-40 表格儲存格開頭的全形空白去掉：'  │ 全形開頭    │'
PASS 8b-40 對照：儲存格中間的全形空白保留：'  │ 中\u3000間      │'
PASS 10a-40 含空白的中文長列只在空白處換列、無遺失（8 列；首列 ['這是 一段 慢慢輸出 的文字 用來確認']）
PASS 10b-40 對照：沒有空白的長段中文逐字換列、無遺失（5 列）
INFO X-40 不比對列 CC=['  ▎ -    引用內清單XK', '  分隔己', '  -', '    -    巢狀清單XK2', '  分隔壬', '  ▎ -    父項XT', '  ▎   - 子項XT'] ommd=['  ▎ - 引用內清單XK', '  分隔己', '  - - 巢狀清單XK2', '  分隔壬', '  ▎ - 父項XT', '  ▎   - 子項XT']
FAIL C-40 40 欄與 CC 逐列相同（ommd 89 列、CC 89 列）
      '--- CC'
      '+++ ommd'
      '@@ -79,3 +79,3 @@'
      '-  一段 慢慢輸出 的文字 用來確認'
      '-  換列位置 這是 一段 慢慢輸出 的文字'
      '-  用來確認 換列位置'
      '+  一段 慢慢輸出 的文字 用來確認 換列位置'
      '+  這是 一段 慢慢輸出 的文字 用來確認'
      '+  換列位置'
PASS 9-100 中斷列與下一則使用者訊息之間空一列：['Interrupted · by user (keyboard)', '', '❯ SECOND']
PASS 9-40 中斷列與下一則使用者訊息之間空一列：['Interrupted · by user (keyboard)', '', '❯ SECOND']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-d232-00mTvR
```
（D-232 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 39 行），只標 Redo，不擋正式版）
### D-235（FAIL，exit 1）
```
FAIL AC-189-19e0 --continue 無先前會話：程式結束碼=1；stderr「Error: no recent session to continue」；工具結果數=0（AC 要求視為全新會話：應能啟動，Exit 得錯誤；實測為拒絕啟動）
PASS AC-189-19f 新會話（無 resume）：Exit 錯誤=True；ff 仍在=EXISTS
PASS AC-189-19fork --fork-session 離開：Exit 錯誤=True；gg 仍在=EXISTS
PASS AC-189-19g 從主工作樹 resume 進入 gg 的會話：寫入 w2b 被拒絕=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a19/proj
PASS AC-189-20-符號連結 符號連結：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20a/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20a/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-損毀的 JSON 損毀的 JSON：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20b/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20b/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-相對路徑 相對路徑：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20c/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20c/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-指向主工作樹 指向主工作樹：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20d/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20d/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-已取消登記的 worktree 已取消登記的 worktree：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20e/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20e/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-另一個庫 另一個庫：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20f/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a20f/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-sandbox 沙箱啟用、allowWrite 含 ~/.local：echo 改寫狀態檔 結果「RC=1」；狀態檔內容不變=True；對照（工作目錄寫入）「RC=0」
PASS AC-189-21a 鎖定後離開：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a21a/proj/.claude/worktrees/worktree-ll2；解鎖後離開成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a21a/proj
FAIL AC-189-21b 原目錄已刪除後離開：Exit 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a21b/proj/sub（應為主工作樹 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a21b/proj）；worktree od 已移除=True
PASS AC-189-21c worktree 目錄被刪後離開：Exit 結果={"deleted_branch":"worktree-wd","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a21c/proj; remo；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a21c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a21c/proj）
PASS AC-189-22 經連結寫入 w2 的 Write／Edit 被拒絕=[True, True, True, True, True]；echo 寫入 RC 非 0 或錯誤=[True, True]；對照（連結指向 w1/ok.txt）寫入成功=True；w2/new.txt 不存在=True
PASS AC-189-23-一般目錄 一般目錄：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a23a/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a23a/proj）；狀態寫入數=0
PASS AC-189-23-bare 庫 bare 庫：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a23b/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a23b/proj）；狀態寫入數=0
PASS AC-189-23-另一個 repo 的 clone 另一個 repo 的 clone：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a23c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a23c/proj）；狀態寫入數=0
PASS AC-189-23-ctl 對照（w1 進入）：Enter 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586/a23d/proj/.claude/worktrees/w1
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-235-4157586
```
（D-235 尚未驗收通過，不擋正式版）
### D-236（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-236-4170855；0.0.0-main.g2550f95e5 (oh my jet)
PASS AC-315-17-start 100×30 啟動：True
PASS AC-315-17-1a 100×30 第一回合：stream@1.8s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final(可見畫面)：使用者列=8 回覆首列=10 空白列數=1；status=idle[OK]；回覆首列列號一致=True
FAIL AC-315-17-1b 100×30 第二回合：stream@1.8s：使用者列=18 回覆首列=20 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=16 回覆首列=18 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=13 回覆首列=15 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=21 回覆首列=23 空白列數=1；final(可見畫面)：使用者列=10 回覆首列=12 空白列數=1；status=idle[OK]；回覆首列列號一致=False
PASS AC-315-17-start60 100×60 啟動：True
PASS AC-315-17-2a 100×60 第一回合：stream@1.8s：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final(可見畫面)：使用者列=8 回覆首列=10 空白列數=1；status=idle[OK]；回覆首列列號一致=True
PASS AC-315-17-2b 100×60 第二回合：stream@1.8s：使用者列=21 回覆首列=23 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=21 回覆首列=23 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=21 回覆首列=23 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=21 回覆首列=23 空白列數=1；final(可見畫面)：使用者列=21 回覆首列=23 空白列數=1；status=idle[OK]；回覆首列列號一致=True
FAIL AC-315-17-seg 分段回覆 100×30：stream@1.8s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=6 回覆首列=8 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final(可見畫面)：找不到使用者列（None）或回覆首列（1）；status=idle[OK]；回覆首列列號一致=False
PASS AC-315-17-esc Esc 後已顯示文字保留=True；完成後仍保留=True；中斷列=True；標記出現次數=1，分隔線數=2；中斷列內容「Interrupted · by user (keyboard)」
PASS AC-315-17-resize 串流中改高度 30→60：stream-resized：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；final-resized(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final-resized(可見畫面)：使用者列=8 回覆首列=10 空白列數=1；status=idle[OK]；回覆首列列號一致=True；完成後標記出現次數=1（應為 1）
PASS AC-315-17-full 對話區已滿 100×30：完成後畫面標記=0、捲動紀錄標記=1、末段 [25] 存在=True、分隔線=2；串流擷取（僅記錄，不作為 PASS 條件）：stream@2.0s 回覆首列=10；stream@6.0s 回覆首列=10；stream@10.0s 回覆首列=None
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-236-4170855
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
FAIL A26a rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-250-cSP3YR/V1.out）
    [V2] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26b rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-250-cSP3YR/V2.out）
    [V3] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26c rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-250-cSP3YR/V3.out）
    [V4] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26d rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-250-cSP3YR/V4.out）
    [V5] 寫入被拒（worktree isolation）=0 行；應不存在而存在=無；讀取含 orig=0；自身 worktree 寫入成功=no；other 寫入成功=n/a
FAIL A26e rc=1（詳見 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-250-cSP3YR/V5.out）
FAIL A26f rc=1 拒絕行=0 new.txt=無 tracked=orig wo=無 w2/ctl=無
FAIL A27a rc=1 new27=無 tracked=orig w2/f27=不存在
SKIP A26g AC-189-26 第二批範圍外：Bash 寫入與 git 指向其他 worktree（AC-189-28、29）依 backlog 順延 D-275，未判定。
```
（D-250 尚未驗收通過，不擋正式版）
### D-267（FAIL，exit 1）
```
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
Ignoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.
oh-my-moda-workflow
clp:clp: d
hp:hp: d
FAIL 19.sess.hp 新會話未列出 hp
Ignoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.
oh-my-moda-workflow
clp:clp: d
hp:hp: d
```
（D-267 尚未驗收通過，不擋正式版）
### D-331（FAIL，exit 1）
```
PASS 25-cli1 子代理委派 cli1：序列=['main', 'zt', 'cli1', 'zt', 'main']；主清單=['cli1', 'prj1', 'usr1', 'zt'] 子清單=['cli1', 'prj1', 'usr1', 'zt']
PASS 25-外掛一致 主會話與子代理對外掛代理一致：主會話建立=False 子代理建立=False；清單 ['zt']／['zt']
PASS 25-同名 子代理委派同名代理取專案層：['main', 'zt', 'dup-proj', 'zt', 'main']
PASS 28-default MAX_DEPTH=None：建立=['a1', 'a2', 'a3']（預期 ['a1', 'a2', 'a3']）、沒有 Agent 工具的層=['a3']（預期 ['a3']）、到頂層硬呼叫 Agent 的結果='No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.'、rc=0
PASS 28-0 MAX_DEPTH='0'：建立=['a1', 'a2', 'a3']（預期 ['a1', 'a2', 'a3']）、沒有 Agent 工具的層=['a3']（預期 ['a3']）、到頂層硬呼叫 Agent 的結果='No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.'、rc=0
PASS 28-abc MAX_DEPTH='abc'：建立=['a1', 'a2', 'a3']（預期 ['a1', 'a2', 'a3']）、沒有 Agent 工具的層=['a3']（預期 ['a3']）、到頂層硬呼叫 Agent 的結果='No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.'、rc=0
PASS 28-neg MAX_DEPTH='-1'：建立=['a1', 'a2', 'a3']（預期 ['a1', 'a2', 'a3']）、沒有 Agent 工具的層=['a3']（預期 ['a3']）、到頂層硬呼叫 Agent 的結果='No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.'、rc=0
PASS 28-empty MAX_DEPTH=''：建立=['a1', 'a2', 'a3']（預期 ['a1', 'a2', 'a3']）、沒有 Agent 工具的層=['a3']（預期 ['a3']）、到頂層硬呼叫 Agent 的結果='No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.'、rc=0
FAIL 28-plus MAX_DEPTH='+2'：建立=['a1', 'a2']（預期 ['a1', 'a2', 'a3']）、沒有 Agent 工具的層=['a2', 'a3']（預期 ['a3']）、到頂層硬呼叫 Agent 的結果=''、rc=0
PASS 28-1 MAX_DEPTH='1'：建立=['a1']（預期 ['a1']）、沒有 Agent 工具的層=['a1']（預期 ['a1']）、到頂層硬呼叫 Agent 的結果='No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.'、rc=0
PASS 28-2 MAX_DEPTH='2'：建立=['a1', 'a2']（預期 ['a1', 'a2']）、沒有 Agent 工具的層=['a2']（預期 ['a2']）、到頂層硬呼叫 Agent 的結果='No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.'、rc=0
PASS 28-4 MAX_DEPTH='4'：建立=['a1', 'a2', 'a3', 'a4']（預期 ['a1', 'a2', 'a3', 'a4']）、沒有 Agent 工具的層=['a4']（預期 ['a4']）、到頂層硬呼叫 Agent 的結果='No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.'、rc=0
PASS 29-括弧 tools: Agent(third) 的括弧清單被忽略，仍可委派 other：['main', 'zt', 'other', 'zt', 'main'] 工具=['Agent', 'read']
PASS 29-29b tools 省略 Agent → 不能委派：序列=['main', 'zt', 'zt', 'main'] 工具=['bash', 'read'] 結果='No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.'
PASS 29-29c disallowedTools: Agent → 不能委派：序列=['main', 'zt', 'zt', 'main'] 工具=['EnterWorktreeTool', 'ExitWorktreeTool', 'NotebookEdit', 'Skill', 'bash', 'create_subagent', 'edit', 'get_subagent', 'glob', 'grep', 'list_subagents', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write'] 結果='No such tool available: Agent. Agent is disabled for this session, in subagents as well as here.'
PASS 29-對照 對照 tools: Agent, Read → 可委派：['main', 'zt', 'other', 'zt', 'main']
PASS 30-deny deny Agent(other)：子代理清單=['third', 'zt'] 主清單=['third', 'zt'] 序列=['main', 'zt', 'zt', 'main'] 結果='{"error":"Agent type \'other\' has been denied by permission rule \'Agent(other)\'."}'
PASS 30-deny對照 同一 deny 下委派未被擋的 third：['main', 'zt', 'third', 'zt', 'main']
PASS 30-零工具 巢狀層零可用工具 → 拒絕、不送子代理請求：序列=['main', 'zt', 'zt', 'main'] 結果='{"error":"Agent \'empty\' would be spawned with zero tools — refusing. Its tools and disallowedTools leave no usable tool; fix the agent definition."}'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-D-331-367705
```
（D-331 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 31 行），只標 Redo，不擋正式版）
### MAIN-CI-fail-cd682be20296（FAIL，exit 1）
```
PASS 1c 對照：不存在的 sha 版本解析不出 commit
FAIL 1 查詢 v0.0.0-main.g2550f95e5（2550f95e5）的 run 失敗：failed to get runs: HTTP 403: API rate limit exceeded for user ID 5467467. If you reach out to GitHub Support for help, please include the request ID C1E2:0C69:86BBD8:DF238D:6B3690A0 and timestamp 2026-12-31 17:28:00 UTC. For more on scraping GitHub and how it may affect your rights, please review our Terms of Service (https://docs.github.com/en/site-policy/github-terms/github-terms-of-service) (https://api.github.com/repos/wusung/oh-my-moda/actions/runs?exclude_pull_requests=true&head_sha=2550f95e54adb1bd62260b549d505c211df7e4b9&per_page=50)
```
### SA-065（FAIL，exit 1）
```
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
PASS 4 10 條格式規則在 4 份輸出（traffic off／baseline／Search failed／autoUpdates=false）全數符合；耗時 297ms（NFR<5s）
PASS 4c 對照：缺段落標題判 R4 BAD、緊貼括號判 R3 BAD
INFO 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前：1395713e3f946687 ce00c07b06190236 ／後：1395713e3f946687 ce00c07b06190236 
```
### SA-083（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-083-590441；0.0.0-main.g2550f95e5 (oh my jet)
PASS 1 沒有外掛時 `plugin list` → rc=0 No plugins installed
PASS 3 第 3 行有語法錯誤的 marketplace.json → rc=1 Error: PLG_VALIDATE_JSON '<檔>' 語法錯誤（line 3, column 21）：expected value at line 3 column 21；改正後 → rc=0 ✓ '<檔>' is a valid manifest
PASS 4a `init my-test-plugin` rc=0；~/.claude/skills/my-test-plugin/ 存在=True；manifest={'name': 'my-test-plugin', 'version': '0.1.0', 'description': 'A plugin for ommd', 'skills': ['./']}；`validate <目錄>` → rc=0 ✓ Plugin '<目錄>' is valid Found 1 skill(s)
PASS 2a `install qa-mkt-plugin@qa-mkt` → rc=0 註冊外掛 'qa-mkt-plugin'（來源：qa-mkt） 外掛 'qa-mkt-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）；list 的狀態依序（安裝、停用×2、啟用×2）=['enabled', 'disabled', 'disabled', 'enabled', 'enabled']；disable rc=0、disable rc=0、enable rc=0、enable rc=0
FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；list：- qa-mkt-plugin [enabled] source=qa-mkt
FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-plugin [enabled] source=qa-mkt；`install no-such-two` → rc=1 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ✘ Failed to install plugin "no-such-two": Plugin "no-such-two" not found in any configured marketplace.，list：無
FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-083-590441/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)；`plugin list`：沒有列出（對照：settings 的 skills.paths 指到同一目錄時看得到=True）
PASS 5a 移除前 list：- my-test-plugin (v0.1.0) [enabled] source=default；`uninstall my-test-plugin` → rc=0 已移除外掛 'my-test-plugin' 及其技能目錄與註冊資訊；移除後 list：無；目錄仍存在=False
PASS 5b 同一設定（skills.paths）下新工作階段：移除前看得到=True，移除後 → /skill available No skills installed (searched: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-083-590441/a4/home/.claude/skills) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-083-590441/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)
INFO 5c 再移除一次 → rc=1 Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 'my-test-plugin'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-083-590441
```
（SA-083 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 98 行），只標 Redo，不擋正式版）
### SA-097（FAIL，exit 1）
```
=== SA-097 Vim 編輯模式 驗收（bin=/tmp/regress-pin-vcw6pvkw/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328）===
FAIL 1 vim rc=0 out=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
Vim 編輯模式：已停用 | --enable rc=0 out=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
Vim 編輯模式：請在 settings.json 設定 vim.editor_mode = \"vim\" 以啟用；本命令僅顯示設定，不改變目前會話。 | --disable=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
Vim 編輯模式：請在 settings.json 設定 vim.editor_mode = \"default\" 以停用；本命令僅顯示設定，不改變目前會話。 | 再查=MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
Vim 編輯模式：已停用
PASS 1c 對照：宣稱「已啟用」的訊息判定不通過
SKIP 2 NORMAL 模式 d/c/y 與動作鍵實際編輯行為需上層 CLI 整合（REQ-077 範圍釐清），非本 CLI 層可驗證
SKIP 3 vimInsertModeRemaps 雙鍵映射需 pty 送鍵與使用者層設定，未在此腳本驗證
SKIP 4 專案層 vimInsertModeRemaps 被忽略需建檔並驗證不生效，未在此腳本驗證
SKIP 5 VISUAL 行操作需上層 CLI 整合（REQ-077 範圍釐清），非本 CLI 層可驗證
SKIP 6 行尾 j 瀏覽歷史與 Ctrl+C 中斷需 pty 互動，未在此腳本驗證
=== 結束（fail=1；日誌 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/sa097-acc/logs）===
```
（SA-097 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 24 行），只標 Redo，不擋正式版）
### SA-099（FAIL，exit 1）
```
║  • 系統提示詞／工具: 2048 tokens                           ║
║    → 縮短系統提示詞或停用未使用的工具（REQ-013             ║
║    tool-allowlist）                                        ║
║  • 記憶／AGENTS.md: 1075 tokens                            ║
║    → 以 /compact 壓縮對話，或 /clear                       ║
║    開啟新對話（不保留內容）                                ║
║  • 其他: 128 tokens                                        ║
║    → 檢查是否有大型工具輸出佔用空間                        ║
╠════════════════════════════════════════════════════════════╣
║ /context all — 逐項明細：                                  ║
║  系統提示詞／工具                          2048            ║
║  記憶／AGENTS.md                           1075            ║
║  其他                                       128            ║
║  對話歷史                                     0            ║
║  project AGENTS.md:                                        ║
║  /home/ubuntu/Workspace/ommd-sandbox/20261231-23432        ║
║  8/AGENTS.md                               1075            ║
╚════════════════════════════════════════════════════════════╝
FAIL 5 列表模式有行顯示寬度 97 > 60 欄（會被終端斷行）
=== 結束（fail=1；日誌 /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/sa099-acc/logs）===
```
（SA-099 基準報告為 FAIL，但祖先 commit 的報告（regress-b231734ff.md）同一版腳本 2d8dc4be6 曾 PASS，仍算新失敗）
### SA-116（FAIL，exit 1）
```
INFO S 查詢字串情境欄位：{'Provider': 'moda (127.0.0.1)', 'Connection': 'OK'}
PASS S4 畫面不含端點網址的查詢字串（對照：Provider、Connection 列有顯示）
PASS NFR2a 端點不回應：Connection='unknown (no response within 5s)'
PASS NFR2b 逾時結果在 5.7 秒出現（上限 5 秒，含送鍵約 0.3 秒與畫面取樣）
PASS NFR2c 其他列先印出（0.3 秒時已有 Session kind，連線結果尚未出現）
PASS 4a /model qa-alt 之後 Model='qa-alt'
PASS NFR2d 逾時後仍可輸入下一則指令（/help 有回應且列出 /status）
FAIL 1p 沒有設定模型：Model=''（對照 1f）
PASS 1q 沒有憑證：Account='not logged in'（對照 1g）
PASS P1 -p /status：rc=0 stdout="/status isn't available in this environment." POST=0
INFO P cpnk 欄位：{'Model': 'qacp/qa-m', 'Provider': 'qacp', 'Account': 'no key', 'Connection': 'OK'}
PASS P-cpnk 自訂供應商：Provider='qacp'（應只有 id）Account='no key'（應 no key）
PASS P2 對照：-p 一般提示有送出請求（rc=0 POST=1）
INFO P cpk 欄位：{'Model': 'qacp/qa-m', 'Provider': 'qacp', 'Account': 'key configured', 'Connection': 'OK'}
PASS P-cpk 自訂供應商：Provider='qacp'（應只有 id）Account='key configured'（應 key configured）
PASS S5 畫面不含自訂供應商的金鑰
PASS C1 會話名稱中的控制序列不原樣輸出：值='qaAREDqaB' 原始列='Session name: qaAREDqaB'
SKIP 3 AC-097-03／FR-097-03／NFR-097-01 回應中立即執行：第 2 段未合入，lead 裁決不在本次範圍
SKIP 2b AC-097-02 background job · attached／unattended：背景會話沒有可輸入 /status 的地方，lead 裁決不適用
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-116-879598
```
（SA-116 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 47 行），只標 Redo，不擋正式版）
### SA-118（FAIL，exit 1）
```
FAIL 12 hook sleep 7：Esc 後 7.2 秒 stub 收到下一句、7.1 秒 hook 跑完；回覆顯示=True hook=1 次
PASS 7-03 matcher="^us" 預期執行：受測 hook 1 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
PASS 12ctl hook sleep 0：Esc 後 1.4 秒 stub 收到下一句、0.2 秒 hook 跑完；回覆顯示=True hook=1 次
PASS 14 FR-109-14 jq 指令（usage.md 與 REQ 一致=True）：舊三種＋新三種輸出=['user', 'session', 'system', 'user', 'session', 'system']；對照只取 .source={"type":"person","channel":"keyboard"}
PASS 2c-session-prefix AC-109-02(c) 另一個 session 以 prefix 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: 809bb108 Name: None Status: running PID: 929543 Created: 1798739149 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261] 後=[- ID: 809bb108 Name: None Status: stopped PID: - Created: 1798739149 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261231-2] stop 輸出={"status":0,"stderr":"","stdout":"bace2595-d1ab-4a0a-8a1a-308bd5dfe1e7\nStopped session 809bb108\n"}；[]
PASS 15 CC 範例（matcher user、jq -c '{source, reason}'）：按 Esc 前有輸出=False；按後輸出={"source":"user","reason":"stop"}
PASS 7-04 matcher="*" 預期執行：受測 hook 1 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
PASS 7-05 matcher="" 預期執行：受測 hook 1 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
PASS 7-06 matcher=null 預期執行：受測 hook 1 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
PASS 2d-shell-id AC-109-02(d) shell 以 id 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: 4da40cc3 Name: None Status: exited PID: - Created: 1798739169 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261231-23] 後=[- ID: 4da40cc3 Name: None Status: stopped PID: - Created: 1798739169 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261231-2] stop 輸出=Stopped session 4da40cc3 (process was not running)；[]
PASS 7-07 matcher="us" 預期不執行：受測 hook 0 次、對照組 * 1 次；啟動時警告行數=1、中斷 1 次後的警告=['hooks.Interrupt: matcher "us" is not an interrupt source and never matches; use user, session, system.']
PASS 7-08 matcher="User" 預期不執行：受測 hook 0 次、對照組 * 1 次；啟動時警告行數=1、中斷 1 次後的警告=['hooks.Interrupt: matcher "User" is not an interrupt source and never matches; use user, session, system.']
PASS 7-09 matcher="session" 預期不執行：受測 hook 0 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
PASS 2c-session-turn AC-109-02(c) 另一個 session 以 turn 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: 31a9fdf2 Name: None Status: running PID: 950243 Created: 1798739187 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261] 後=[- ID: 31a9fdf2 Name: None Status: stopped PID: - Created: 1798739187 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261231-2] stop 輸出={"status":0,"stderr":"","stdout":"a5b6724f-b08d-4b47-86a9-1e62b08ad621\nStopped session 31a9fdf2\n"}；[]
PASS 7-10 matcher="[" 預期不執行：受測 hook 0 次、對照組 * 2 次；啟動時警告行數=0、中斷 2 次後的警告=['warning: invalid Interrupt hook matcher "["; its hooks will not run']
PASS 2d-shell-prefix AC-109-02(d) shell 以 prefix 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: df60b43e Name: None Status: exited PID: - Created: 1798739197 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261231-23] 後=[- ID: df60b43e Name: None Status: stopped PID: - Created: 1798739197 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261231-2] stop 輸出=Stopped session df60b43e (process was not running)；[]
PASS 2c-shell-id AC-109-02(c) shell 以 id 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: 04c82107 Name: None Status: running PID: 965536 Created: 1798739220 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261] 後=[- ID: 04c82107 Name: None Status: stopped PID: - Created: 1798739220 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261231-2] stop 輸出=Stopped session 04c82107；[]
PASS 2c-shell-prefix AC-109-02(c) shell 以 prefix 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: f35f70c2 Name: None Status: running PID: 981774 Created: 1798739251 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261] 後=[- ID: f35f70c2 Name: None Status: stopped PID: - Created: 1798739251 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261231-2] stop 輸出=Stopped session f35f70c2；[]
PASS 2c-shell-turn AC-109-02(c) shell 以 turn 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: a50fcb59 Name: None Status: running PID: 999074 Created: 1798739289 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261] 後=[- ID: a50fcb59 Name: None Status: stopped PID: - Created: 1798739289 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261231-2] stop 輸出=Stopped session a50fcb59；[]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-118-889244
```
### SA-127（FAIL，exit 1）
```
PASS G1 PreToolUse hook 無法載入 → 同檔 permissions 不套用（命令未執行）並標示 fail-closed
PASS G2 對照：同樣的錯放在 Stop → permissions 照常套用（命令有執行）
INFO json rc=0 stderr=warning: MCP 伺服器未啟動：設定檔無法讀取或解析：<R>/json/managed.json；請修正後重新啟動 ommd warning: managed settings 無法載入（fail-closed）：<R>/json/managed.json：Failed to parse JSON settings file: <R>/json/managed.json: key must be a string at line 1 column 3；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕
PASS FR4c managed 檔 JSON 損毀：不中止啟動、警告含路徑、不含內容：['warning: MCP 伺服器未啟動：設定檔無法讀取或解析：<R>/json/managed.json；請修正後重新啟動 ommd', 'warning: managed settings 無法載入（fail-closed）：<R>/json/managed.json：Failed to parse JSON settings file: <R>/json/managed.json: key must be a string at line 1 column 3；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕']
INFO dedupe rc=0 stderr=warning: managed settings 區段無法解析（fail-closed: 否）：<R>/dedupe/managed.json：hooks.UserPromptSubmit.0.hooks.1.command：必須是字串（得到 number），此 hook 不載入
PASS NFR3a 中間夾壞 hook 時，內容相同的 hook 仍只執行一次（1 次）
PASS AC5a 修正 managed 後重新啟動 → 警告消失（修正前有，見 AC1a）
PASS M1 找不到執行檔：啟動警告，hook 仍載入、預設放行（permissions 照常）
PASS M2 onFailure=block 時執行期阻擋（證明 hook 有載入）
INFO o-rel rc=0 stderr=warning: Stop hook failed (hook failed with exit code 127: sh: 1: ./no-such-127.sh: not found): sh: 1: ./no-such-127.sh: not found; ignoring
INFO 疑點 './no-such-127.sh' 啟動時的 hook 警告行數：0
INFO o-interp rc=0 stderr=warning: Stop hook failed (hook failed with exit code 127: bash: /no/such/script-127.sh: No such file or directory): bash: /no/such/script-127.sh: No such file or directory; ignoring
INFO 疑點 'bash /no/such/script-127.sh' 啟動時的 hook 警告行數：0
PASS AC1d 互動模式畫面顯示警告（含 managed settings）：出現 1 次
PASS FR7a 兩個回合只警告一次（次數 1，回合 2）
PASS AC1e 互動模式畫面顯示不存在腳本的警告一次（1）
PASS AC1f 對照：正確的 managed hook → 畫面沒有警告
PASS FR7b 再次啟動重新評估並再次警告
PASS NFR1 有警告與無警告的 -p 時間中位數差 47 ms（上限 100 ms）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-127-1019682
```
（SA-127 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 46 行），只標 Redo，不擋正式版）
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-c1b13a4c44c1 Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-c1b13a4c44c1.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/SA-134-home/run-015004-1057320/fix/qaowner/definitely-not-exist-c1b13a4c44c1.git' does not appear to be a git
  [c3-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-c1b13a4c44c1、qafix 仍在且檔案未變、無暫存殘留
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
### SA-184（FAIL，exit 1）
```
FAIL 7 [NG:README／docs 中非棄用段落的 ANTHROPIC_ 命中數=83]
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
PASS 19 [ok:19a rc=1] [ok:19a stdout 空白] [ok:19a stub 0 請求] [ok:19a 來源 MODA_API_KEY] [ok:19a 含主機與 OMMD_BASE_URL] [ok:19a 不含金鑰] [note:4000 未佔用測試] [ok:19b rc=1] [ok:19b stdout 空白] [ok:19b stub 0 請求] [ok:19b 來源 providers.moda.apiKey] [ok:19b 含主機與 OMMD_BASE_URL] [ok:19b 不含金鑰] [note:4000 未佔用測試] [ok:19c 憑證庫登入成功] [ok:19c rc=1] [ok:19c stdout 空白] [ok:19c stub 0 請求] [ok:19c 來源 ommd auth login] [ok:19c 含主機與 OMMD_BASE_URL] [ok:19c 不含金鑰] [note:4000 未佔用測試] [ok:19d setup-token 成功] [ok:19d setup-token 有向 stub 驗證] [ok:19d rc=1] [ok:19d stdout 空白] [ok:19d stub 0 請求] [ok:19d 來源 ommd setup-token] [ok:19d 含主機與 OMMD_BASE_URL] [ok:19d 不含金鑰] [note:4000 未佔用測試]
PASS 20 [ok:rc=1 且 0 請求] [ok:錯誤訊息且不含 M]
PASS 21 [ok:OMMD_BASE_URL 同端點送出 M] [ok:model.endpoint 指向同一端點送出 M]
PASS 22 [ok:OMMD_API_KEY 正常送出] [ok:model.api_key 正常送出] [ok:MODA 與 ANTHROPIC 同設時送 A、不送 M、不報錯]
PASS 23 [ok:憑證庫登入成功] [ok:rc=1 且 0 請求（未改用 A）] [ok:輸出不含 A]
PASS 24 [ok:--list-models rc=1 且 0 請求] [ok:setup-token rc=1] [ok:既有憑證檔 sha256 不變] [ok:auth status rc=0] [ok:doctor 標示端點問題（blocked）] [ok:互動啟動顯示訊息並結束]
PASS 25 [ok:互動流程完成] [ok:第一輪以 A 送出] [ok:stub 未收到 M] [ok:會話仍在] [ok:畫面不含 M]
PASS 26 [ok:changelog 與 usage.md 提及 OMMD_BASE_URL] [ok:changelog 記錄 FR-184-09 行為變更] [ok:usage.md 記錄 FR-184-09 改法]
```
（SA-184 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 60 行），只標 Redo，不擋正式版）
### SA-188（FAIL，exit 1）
```
PASS AC-15 結果={"cell_id":"c0","operation":"replace","path":"/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/h5/proj/test.ipynb","success":tru stderr=warning: PostToolUse hook [echo '{"hookSpecificOutput":{"hookEventName":"PostToolUse","updatedToolOutput":"HOOK-REPLACED"}}']: updatedToolOutput is ignored: replacing the output of NotebookEdit is not supported; the model receives the original tool output unless another hook replaces it
PASS AC-07-模式-dontAsk -p dontAsk：應拒絕 rc=0 結果=[(True, 'permission denied: DontAsk 模式未命中 allow 規則，預設拒絕')] err=
PASS AC-13-worktree外 NotebookEdit=rc=0 結果=[(True, "permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/w1/proj/test.ipynb' in the main working tree of this repository. This session is working in the worktree '/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA err=Created worktree 'qa' at /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/w1/proj/.ommd-worktrees/qa；Edit=rc=0 結果=[(True, "permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/w2/proj/test.ipynb' in the main working tree of this repository. This session is working in the worktr
PASS AC-15-對照 不回該欄位 stderr=''
PASS AC-07-模式-acceptEdits -p acceptEdits：應執行 rc=0 結果=[(False, '{"cell_id":"c0","operation":"replace","path":"/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/m3/proj/test.ipynb","success":true}')] err=
PASS AC-13-worktree內對照 rc=0 結果=[(False, '{"cell_id":"c0","operation":"replace","path":"/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/w3/proj/.ommd-worktrees/qa/test.ipynb","success":true}')] err=Created worktree 'qa' at /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/w3/proj/.ommd-worktrees/qa
PASS AC-12 -p plan：應拒絕 rc=0 結果=[(True, 'Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/m4/proj/test.ipynb while in plan mode.')] err=
PASS AC-12-不建子代理 請求數=2
PASS NFR-02 4694262 bytes，工具回合 0.16 秒（含請求往返）
INFO TUI-核准畫面 ─────────────────────────────╯ ❯ go ● NotebookEdit(test.ipynb) Edit notebook /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/tui/proj/test.ipynb cell_id: c0 1 - print('hello') \ No newline at end of file 1 + print('world') \ No newline at end of file Manual mode: per-call approval required Do you want to make this edit to test.ipynb? ❯ 1. Yes 2. Yes, and switch to accept edits for this session (shift+tab) 3. No tab to amend · esc to cancel ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/tui/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)
PASS AC-07-manual詢問 manual 模式詢問且核准前未寫入
PASS usage-核准差異 核准畫面含儲格前後內容
INFO AC-08-核准畫面 188-1233058/sub/proj/test.ipynb cell_id: c0 1 - print('hello') \ No newline at end of file 1 + print('world') \ No newline at end of file Manual mode: per-call approval required Do you want to make this edit to test.ipynb? ❯ 1. Yes 2. No tab to amend · esc to cancel ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/sub/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle) · 1 agent
INFO TUI-結果畫面 │ ╰────────────────────────────────────────────────────────────╯ ❯ go ● NotebookEdit(test.ipynb) Edit notebook /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/tui/proj/test.ipynb cell_id: c0 1 - print('hello') \ No newline at end of file 1 + print('world') \ No newline at end of file Manual mode: per-call approval required ⎿ Added 1 line, removed 1 line 1 -print('hello') \ No newline at end of file 1 +print('world') \ No newline at end of file ● STUB-DONE ✻ Fueled for 1s · done 1:55 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/tui/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
PASS AC-01-TUI 標題 ● NotebookEdit(<路徑>) 與 ⎿ 結果
FAIL AC-01-訊息 ⎿ 之後顯示路徑與更新儲格訊息：test.ipynb) Edit notebook /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/tui/proj/test.ipynb cell_id: c0 1 - print('hello') \ No newline at end of file 1 + print('world') \ No newline at end of file Manual mode: per-call approval required ⎿ Added 1 line, removed 1 line 1 -print('hello') \ No newline at end of file 1 +print('world') \ No newline at end of file ● STUB-DONE ✻
INFO AC-08-結果畫面 le 1 + print('world') \ No newline at end of file Manual mode: per-call approval required ⎿ Added 1 line, removed 1 line 1 -print('hello') \ No newline at end of file 1 +print('world') \ No newline at end of file ⎿ CHILD-FINAL ● MAIN-FINAL ✻ Scouted for 1s · done 1:55 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/sub/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
PASS AC-08 主畫面詢問=True、主會話完成=True、子代理請求=2、子代理收到結果=[(False, '{"cell_id":"c0","operation":"replace","path":"/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058/sub')]
PASS AC-08-畫面 主畫面顯示子代理的 NotebookEdit
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-188-1233058
```
（SA-188 尚未驗收通過，不擋正式版）
### SA-201（FAIL，exit 1）
```
PASS 8-resume 刪除快取後 --resume 送下一則：請求歷史含貼上全文=True、快取遺失通知=False；續接畫面顯示全文=True
INFO history 送出後按 Up 鍵的輸入列=['❯ ']（請求數變化 1）
PASS 8-debug-file --debug-file：除錯輸出 10 行、含標記=False；對照 transcript 含標記=True
INFO otel-b3f 設定 OTEL 匯出到本機 stub 後收到 0 個請求
PASS 8-debug --debug：除錯輸出 10 行、含標記=False；對照 transcript 含標記=True
INFO otel-b3e 設定 OTEL 匯出到本機 stub 後收到 0 個請求
PASS 1t-l3 佔位符=[]（預期折疊=False）、送出全文=True
PASS 1t-l4 佔位符=['[Pasted text #1 +4 lines]']（預期折疊=True）、送出全文=True
PASS 1t-c800 佔位符=[]（預期折疊=False）、送出全文=True
PASS 1t-c801 佔位符=['[Pasted text #1 +1 lines]']（預期折疊=True）、送出全文=True
PASS 1n 兩次貼上的佔位符=['[Pasted text #1 +5 lines]', '[Pasted text #2 +6 lines]']；請求 1 次、含兩段全文=True
INFO mark 送給模型的使用者內容（查貼上標記）=[{'text': 'typed-part marked 1\nmarked 2\nmarked 3\nmarked 4\nmarked 5\nmarked 6\nmarked 7\nmarked 8\nmarked 9\nmarked 10', 'type': 'text'}]
PASS 5-dumb TERM=dumb 無標記貼上 5 行 → 模型請求 1 次
FAIL 6-once 一般終端、按一次 Enter：「paste cache lost」通知 2 行、請求 1 次
INFO recall 送出後按 Up：輸入列=['❯ ']；再按 Enter 請求 0 次
PASS NFR-02-60k 貼上 60000 位元組＋打字：佔位符=['[Pasted text #1 +600 lines]']、模型收到 60009 字元、含全文=True、含後打的字=True
FAIL NFR-02-70k 貼上 70000 位元組＋打字：佔位符=['[Pasted text #1 +700 lines]']、模型收到 65536 字元、含全文=False、含後打的字=False
FAIL NFR-02-200k 貼上 200000 位元組＋打字：佔位符=['[Pasted text #1 +2000 lines]']、模型收到 65536 字元、含全文=False、含後打的字=False
FAIL NFR-02 貼上 1 MiB：佔位符=['[Pasted text #1 +1024 lines]']、之後可打字=True、送出全文=False、Enter 到 stub 收到請求 186 ms（上限 200）；螢幕末段「──────────────────/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-201-1328128/big/proj main moda ctx 0% ⏸ manual mode on (shift+tab to cycle)87❯ /exit87❯ 8❯ /exit Goodbye! 7878」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-201-1328128
```
（SA-201 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 144 行），只標 Redo，不擋正式版）
### SA-203（FAIL，exit 1）
```
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-sa203-020117/p4-default/home/.moda/plans/a684d411-a1ef-46db-9bde-1d4789ec36e4-1.md（檔 600、目錄 700）；啟動狀態行「⏸ plan mode on (shift+tab to cycle)」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/a684d411-a1ef-46db-9bde-1d4789ec36e4-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/12d03dce-5a60-45ce-9703-6db9a9ff8ec9-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：f249d27e-47e5-4a03-9ca0-fbdb57a8ca2e-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「」
FAIL 4e 唯讀 plansDirectory：is_error/目錄權限/mode 不符
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/71ecf660-547c-4532-a9be-21a5e76d75c0-1.md；寫 plan 檔 → Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-sa203-020117/p5-exempt/plans/71ecf660-547c-4532-a9be-21a5e76d75c0-1.；寫 other.md → Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-sa203-020117/p5-exempt/plans/other.md while in plan mode.；y/n 提示 0 次
FAIL 5 plan 檔豁免不成立：plan 檔內容未更新、other.md 未建立
  旗標：rc=0；unexpected argument=0 次；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-sa203-020117/p6-flag/proj/src.txt while in plan mode.
PASS 6a --permission-mode plan -p：exit 0、無 unexpected argument、git status 乾淨
INFO 6x 旗標路徑 -p 下寫入判定為「plan mode」而非 Plan mode（D-057 範圍）
  settings：rc=0；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-sa203-020117/p6-settings/proj/src.txt while in plan mode.
FAIL 6b settings mode=plan -p：rc=0、git=[]
FAIL 6c 互動 --permission-mode plan：狀態行「⏸ plan mode on (shift+tab to cycle)」、提示「」
PASS 7 --help：- Shift+Tab mode cycling is not supported (AC-203-07); use `/plan` or
FAIL 8 docs/usage.md 缺 plan mode 說明或 REQ-203 連結（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md）
PASS 9-manual 寫入未執行、tool_result「Write to file: PROBE.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt h」
PASS 9-acceptEdits 工作目錄內寫入執行、tool_result「{"success":true}」
PASS 9-bypassPermissions 工作目錄內寫入執行、tool_result「{"success":true}」
```
（SA-203 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 150 行），只標 Redo，不擋正式版）
### SA-211（FAIL，exit 1）
```
FAIL 2 預設 slug=-home-ubuntu-Workspace-ommd-sandbox-20261231-234328（預期 -home-ubuntu-Workspace-ommd-sandbox-20261231-234328-acc-sa211-oh-my-moda）
# AC-211-03
    Memory file updated: special-name
    my-project-test/memory/special-name.md 存在=yes；含空格/@ 目錄存在=no
PASS 3 slug=my-project-test，路徑正確且可讀回
    附加：--project '../../evil/x' → ------evil-x；HOME 外是否出現 evil=no
# AC-211-04
    other read o1：other content｜my-project read o1：Error: Memory file not found: o1（rc=1）｜my-project read marker：<MARK> note
PASS 4 切換 --project 後 memory 寫讀只作用於新專案目錄
  最終目錄樹（/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-sa211/home/.claude/projects）：
      ------evil-x/memory/MEMORY.md
      ------evil-x/memory/trav-name.md
      -home-ubuntu-Workspace-ommd-sandbox-20261231-234328/memory/default-name.md
      -home-ubuntu-Workspace-ommd-sandbox-20261231-234328/memory/MEMORY.md
      my-project/memory/marker.md
      my-project/memory/MEMORY.md
      my-project-test/memory/MEMORY.md
      my-project-test/memory/special-name.md
      other/memory/MEMORY.md
      other/memory/o1.md
```
### SA-213（FAIL，exit 1）
```
PASS 2t 互動模式 TUI：ExitWorktreeTool 標題與 ⎿ 縮排結果=True
PASS 3 進入 w1 後 Write 主工作樹新檔：錯誤=True、檔案存在=False；Write 進入的 worktree 內檔案：錯誤=False；結果=permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-213-1498732/a3/proj/new-main.txt' in the main
PASS 4a path 指向非 worktree 的一般目錄：錯誤=True；訊息={"error":"Path '/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-213-1498732/a4/ext/test' is not a linked worktree of this reposit；pwd 仍為原目錄=True
PASS 4b path 指向 .claude/worktrees/ 外的登記 worktree（-p，bypassPermissions）：錯誤=True；訊息=Execute tool: EnterWorktreeTool: allow rules cannot approve this. Entering worktree outside .claude/worktrees/ not allowed without user approval: '/ho；pwd 不變=True
PASS 4c 對照：path 指向 .claude/worktrees/ 內的登記 worktree：進入成功=True
PASS 5 未提交檔案存在時 remove（無 discard_changes）：拒絕=True，訊息={"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_change；pwd 不變=True；加 discard_changes: true 後移除=True、pwd 回原目錄=True
PASS 6 baseRef=head，HEAD=dev（比 main 多一個 commit）：merge-base(HEAD, worktree-test-head)=52ed9b4ddf；HEAD=52ed9b4ddf；main=c7ec4d3364
PASS 6-對照 對照 baseRef=fresh：merge-base=c7ec4d3364 是否等於 main=c7ec4d3364（與 head 結果不同，表示設定有作用）
FAIL 7a EnterWorktreeTool 建立：{'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}（.env、config/secrets.json 內容同主工作樹；debug.log、new.txt 不存在；a.txt 為 git 簽出版）
FAIL 7b --worktree inc2 建立的 worktree（已建立）：同 7a 的項目 {'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}
PASS 8 blockWritesOutsideWorkingDirectories=true，進入 worktree 後編輯主工作樹外的檔案：絕對路徑錯誤=True、相對路徑錯誤=True；檔案內容=orig
PASS 8-對照 對照（設為 false）：同樣編輯成功=True；檔案內容=ABS
PASS 9 -p 呼叫 EnterWorktreeTool、ExitWorktreeTool：回傳 JSON（含 operation、success、path）=True；rc=0；無 panic=True；結果={"branch":"worktree-j1","message":"Created worktree: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-213-1498732/a9/proj/.claude/worktrees/；{"deleted_branch":"worktree-j1","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-213-1498732/a9/p
PASS 10a deny EnterWorktreeTool：呼叫被拒=True；目錄與分支未建立=True；訊息=No such tool available: EnterWorktreeTool. EnterWorktreeTool is disabled for this session, in subagents as well as here.
PASS 10-對照 對照（無 deny）：EnterWorktreeTool 成功=True
PASS 10b deny ExitWorktreeTool：enter 成功=True；exit 被拒=True；worktree 仍存在=True
PASS 11 -p：子代理內 EnterWorktreeTool 建立 worktree=True；子代理收到建立結果=True；子代理繼續並回報 SUB-DONE=True；主 session 收到子代理輸出=True；主 session 完成=True
PASS 11t 互動模式 TUI：主 session 畫面含子代理的 EnterWorktreeTool 建立結果（Created worktree）=True；主 session 完成=True
PASS 12 bypassPermissions，w1 內，.worktreeinclude 內容 /、w2 絕對路徑、../w2、*：[/] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[絕對路徑] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[../w2] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[*] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；對照（無檔案）結果=[True, True, True, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/acc-SA-213-1498732
```
（SA-213 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 90 行），只標 Redo，不擋正式版）
### SA-220（FAIL，exit 1）
```
  session stop qa-running：rc=1；Session not found: qa-running|
  stop 後的 ommd 行程：無
  session create qa-kill：rc=0；1a90359a-0467-4d46-86a6-3330130babd8|
  session kill 1a90359a-0467-4d46-86a6-3330130babd8：rc=1；Session not found: 1a90359a-0467-4d46-86a6-3330130babd8|
FAIL 4 stop：ID rc=1、執行中會話 rc=1；kill rc=1（Session not found: 1a90359a-0467-4d46-86a6-3330130babd8）；行程 前「」後「」
  session create qa-rm：rc=0；8abb7613-cda7-423f-9c8a-66fb0a3d2091|
  session rm 8abb7613-cda7-423f-9c8a-66fb0a3d2091：rc=1；Session not found: 8abb7613-cda7-423f-9c8a-66fb0a3d2091|
  session list：rc=0；No background sessions.|No stored sessions.|
FAIL 5 rm rc=1（Session not found: 8abb7613-cda7-423f-9c8a-66fb0a3d2091）
  session create qa-respawn：rc=0；0b1ce091-a208-4975-90db-cc3134d7c114|
  session respawn 0b1ce091-a208-4975-90db-cc3134d7c114：rc=1；Session not found: 0b1ce091-a208-4975-90db-cc3134d7c114|
  session respawn：rc=0；No background sessions to respawn|
  session list：rc=0；No background sessions.|No stored sessions.|
FAIL 6 respawn <ID> rc=1（Session not found: 0b1ce091-a208-4975-90db-cc3134d7c114）；respawn rc=0（No background sessions to respawn）
  session create qa-one-more：rc=0；4ae7c99f-f12c-44d6-914a-928ec90cb70d|
  session stop 4ae7c99f-f12c-44d6-914a-928ec90cb70d：rc=1；Session not found: 4ae7c99f-f12c-44d6-914a-928ec90cb70d|
  session respawn-one：rc=0；Failed to respawn one session: No stopped or terminated background session to respawn|
FAIL 7 respawn-one rc=0（Failed to respawn one session: No stopped or terminated background session to respawn）
  session logs no-such-session：rc=1；Session not found: no-such-session|
PASS N 不存在的會話：rc=1、Session not found: no-such-session
```
（SA-220 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 33 行），只標 Redo，不擋正式版）
### SA-271（FAIL，exit 1）
```
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
0.0.0-main.g2550f95e5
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

REGRESS FAIL 51（新出現：D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-095 D-122 SA-099 SA-211 ）
