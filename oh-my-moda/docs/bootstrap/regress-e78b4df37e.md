# 驗收回歸 e78b4df37e（/home/ubuntu/.cargo/bin/ommd 0.0.0-main.ge78b4df37 (oh my jet)（固定副本 sha256 f8fd1a37dfba）；2027-01-02 19:37:33；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503）
**執行檔中途更換：** 開始時 /home/ubuntu/.cargo/bin/ommd 為 0.0.0-main.ge78b4df37 (oh my jet)（sha256 f8fd1a37dfba），結束時為 0.0.0-main.g3ee1cec08 (oh my jet)（sha256 c41dc719f464）；本輪全程使用開始時固定的副本。
上一份：oh-my-moda/docs/bootstrap/regress-6055e621df.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（371 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | PASS | 1 | 0 | 0 | 3s | 077cf8127d |
| CC-ALLTOOLS | FAIL | 25 | 12 | 2 | 32s | a4319623c8 |
| D-004 | FAIL | 0 | 0 | 0 | 1s | 2f823697cc |
| D-005 | PASS | 8 | 0 | 1 | 41s | 077cf8127d |
| D-008 | PASS | 4 | 0 | 0 | 1s | 077cf8127d |
| D-009 | PASS | 4 | 0 | 2 | 2s | 3d9bf9e768 |
| D-010 | PASS | 8 | 0 | 2 | 2s | f32c1464ed |
| D-017 | PASS | 5 | 0 | 2 | 6s | 077cf8127d |
| D-018 | PASS | 5 | 0 | 1 | 5s | d09364d199 |
| D-019 | PASS | 3 | 0 | 9 | 0s | 077cf8127d |
| D-020 | PASS | 7 | 0 | 0 | 6s | 1862089ca0 |
| D-021 | PASS | 4 | 0 | 1 | 3s | 077cf8127d |
| D-022 | PASS | 7 | 0 | 0 | 4s | 92be557643 |
| D-023 | PASS | 17 | 0 | 0 | 12s | b4cede656a |
| D-025 | PASS | 1 | 0 | 2 | 1s | 077cf8127d |
| D-026 | PASS | 3 | 0 | 3 | 1s | 077cf8127d |
| D-027 | PASS | 10 | 0 | 2 | 4s | 077cf8127d |
| D-028 | PASS | 4 | 0 | 5 | 0s | 27c6540ef5 |
| D-030 | PASS | 5 | 0 | 2 | 2s | 077cf8127d |
| D-031 | PASS | 4 | 0 | 1 | 1s | 31aab5b7b6 |
| D-032 | PASS | 9 | 0 | 1 | 0s | f7329ca4c5 |
| D-033 | PASS | 3 | 0 | 1 | 37s | 8fbcf75c10 |
| D-034 | PASS | 11 | 0 | 0 | 2s | 077cf8127d |
| D-035 | PASS | 7 | 0 | 0 | 2s | 077cf8127d |
| D-036 | FAIL | 10 | 4 | 1 | 91s | cd0c3f4ff1 |
| D-038 | PASS | 10 | 0 | 0 | 3s | 077cf8127d |
| D-039 | PASS | 7 | 0 | 0 | 6s | cd916ffdcf |
| D-040 | PASS | 4 | 0 | 1 | 10s | e12b6a4da0 |
| D-043 | PASS | 8 | 0 | 0 | 11s | 077cf8127d |
| D-044 | PASS | 8 | 0 | 0 | 2s | 8fbcf75c10 |
| D-045 | PASS | 6 | 0 | 2 | 4s | f8a289e5fa |
| D-048 | PASS | 19 | 0 | 0 | 14s | 28c45f4042 |
| D-049 | PASS | 4 | 0 | 0 | 136s | f0ae017714 |
| D-050 | PASS | 7 | 0 | 0 | 4s | 213a7957ef |
| D-051 | PASS | 9 | 0 | 0 | 203s | f0ae017714 |
| D-052 | PASS | 9 | 0 | 0 | 10s | 3d9bf9e768 |
| D-053 | PASS | 12 | 0 | 0 | 6s | 31aab5b7b6 |
| D-055 | PASS | 4 | 0 | 0 | 1s | f0ae017714 |
| D-056 | PASS | 5 | 0 | 0 | 66s | d09364d199 |
| D-057 | PASS | 10 | 0 | 0 | 24s | 21ba4dbc3a |
| D-058 | PASS | 18 | 0 | 0 | 8s | 8fbcf75c10 |
| D-059 | PASS | 3 | 0 | 0 | 4s | f720b247b2 |
| D-060 | PASS | 19 | 0 | 0 | 4s | f0ae017714 |
| D-062 | PASS | 7 | 0 | 0 | 2s | 5093a0b7bb |
| D-063 | PASS | 5 | 0 | 0 | 8s | f0ae017714 |
| D-064 | PASS | 15 | 0 | 0 | 20s | f0ae017714 |
| D-065 | PASS | 7 | 0 | 0 | 3s | 771c088707 |
| D-066 | PASS | 12 | 0 | 0 | 2s | 162060b06a |
| D-067 | PASS | 22 | 0 | 0 | 2s | 00ac438492 |
| D-070 | PASS | 11 | 0 | 0 | 33s | 5ccfb84125 |
| D-071 | PASS | 11 | 0 | 0 | 11s | 59ab44b546 |
| D-075 | PASS | 7 | 0 | 0 | 3s | 0801cd7dfd |
| D-076 | PASS | 4 | 0 | 0 | 3s | f0ae017714 |
| D-077 | PASS | 4 | 0 | 1 | 4s | 192c358e04 |
| D-079 | PASS | 20 | 0 | 0 | 4s | ed9d329686 |
| D-081-ext | PASS | 2 | 0 | 0 | 13s | 6de7799914 |
| D-081 | PASS | 13 | 0 | 0 | 42s | ec5155d7bf |
| D-082 | PASS | 6 | 0 | 0 | 2s | 5ccfb84125 |
| D-083 | PASS | 17 | 0 | 0 | 8s | ffe5a4d542 |
| D-084 | PASS | 10 | 0 | 0 | 2s | 3905be4202 |
| D-085 | PASS | 14 | 0 | 0 | 2s | ffe5a4d542 |
| D-086 | PASS | 16 | 0 | 0 | 6s | ffe5a4d542 |
| D-088 | PASS | 21 | 0 | 0 | 33s | ffe5a4d542 |
| D-089-moda-ui | PASS | 2 | 0 | 0 | 15s | 0cd9ab27de |
| D-089 | PASS | 5 | 0 | 1 | 2s | efa363da79 |
| D-091 | PASS | 5 | 0 | 0 | 1s | a5d73f5d96 |
| D-092 | PASS | 14 | 0 | 0 | 3s | 2f6b3324e4 |
| D-093 | PASS | 2 | 0 | 0 | 2s | f719ad87a7 |
| D-094 | PASS | 48 | 0 | 0 | 7s | 48cad05d09 |
| D-095 | PASS | 117 | 0 | 1 | 40s | 3b8530520a |
| D-095-supp | FAIL | 15 | 1 | 0 | 28s | 0cd9ab27de |
| D-096 | PASS | 13 | 0 | 0 | 27s | 3a83da4b59 |
| D-100 | PASS | 22 | 0 | 0 | 32s | 3015ac556c |
| D-101-collision | PASS | 4 | 0 | 0 | 1s | 0cd9ab27de |
| D-101 | PASS | 5 | 0 | 0 | 2s | ffe5a4d542 |
| D-102 | PASS | 4 | 0 | 0 | 41s | ffe5a4d542 |
| D-103 | PASS | 20 | 0 | 0 | 13s | 2206dfd627 |
| D-105-real | PASS | 0 | 0 | 0 | 3s | 9b337c96ab |
| D-105 | PASS | 14 | 0 | 0 | 81s | 5ccfb84125 |
| D-106-screen | PASS | 0 | 0 | 0 | 15s | 1452f39e04 |
| D-106 | PASS | 54 | 0 | 0 | 412s | 0cd9ab27de |
| D-107 | PASS | 13 | 0 | 0 | 13s | 28c45f4042 |
| D-112 | PASS | 3 | 0 | 1 | 13s | 1dc393eaa5 |
| D-112-timeout | PASS | 0 | 0 | 0 | 32s | 3f2055df1d |
| D-113-paths | PASS | 0 | 0 | 0 | 2s | 31914a2cd4 |
| D-113 | PASS | 47 | 0 | 1 | 20s | e6621c5fb3 |
| D-114 | PASS | 29 | 0 | 0 | 280s | 202ae74bde |
| D-115-host | PASS | 0 | 0 | 0 | 4s | df54f1144f |
| D-115 | PASS | 16 | 0 | 0 | 2s | 1263552772 |
| D-116 | PASS | 9 | 0 | 0 | 4s | 5ac6e90c79 |
| D-117 | PASS | 32 | 0 | 0 | 2s | aeb263caac |
| D-122 | PASS | 12 | 0 | 0 | 30s | ed9d329686 |
| D-123 | PASS | 36 | 0 | 0 | 45s | 2cb4866bbb |
| D-124 | PASS | 5 | 0 | 0 | 21s | e27cccf390 |
| D-125 | PASS | 24 | 0 | 0 | 25s | 5ccfb84125 |
| D-127 | PASS | 3 | 0 | 0 | 2s | 73f27dbbf7 |
| D-128 | PASS | 48 | 0 | 0 | 16s | 5ccfb84125 |
| D-129 | PASS | 0 | 0 | 2 | 1s | be44d3c287 |
| D-130 | PASS | 4 | 0 | 0 | 1s | 39782cf622 |
| D-131 | PASS | 11 | 0 | 0 | 3s | 79d28d256b |
| D-134 | PASS | 6 | 0 | 0 | 2s | 74f93e3800 |
| D-135 | PASS | 91 | 0 | 2 | 35s | 0d0ed1b7df |
| D-137 | PASS | 46 | 0 | 0 | 13s | 207bbcf86a |
| D-138 | PASS | 16 | 0 | 0 | 11s | fd7259df75 |
| D-140 | PASS | 15 | 0 | 0 | 4s | c945469e4a |
| D-141 | PASS | 20 | 0 | 0 | 8s | 1f439d97df |
| D-142 | PASS | 21 | 0 | 0 | 2s | 865d1f4848 |
| D-144 | PASS | 11 | 1 | 0 | 17s | ffe5a4d542 |
| D-148 | FAIL | 69 | 5 | 0 | 11s | 87715da0cc |
| D-149 | PASS | 21 | 0 | 5 | 97s | d2a891538e |
| D-150 | PASS | 0 | 0 | 3 | 1s | b5ed890a56 |
| D-151 | PASS | 35 | 0 | 2 | 66s | f34b2b5e9b |
| D-152 | FAIL | 0 | 0 | 0 | 1s | a6599042dd |
| D-154 | PASS | 9 | 0 | 0 | 7s | dcbb693da0 |
| D-155 | PASS | 7 | 0 | 9 | 30s | 7d4e4a9999 |
| D-156 | PASS | 7 | 0 | 2 | 29s | 0cd9ab27de |
| D-158 | PASS | 11 | 0 | 1 | 1s | fd358f011e |
| D-159 | PASS | 5 | 0 | 0 | 9s | 5361829f4c |
| D-160 | PASS | 9 | 0 | 0 | 37s | e6cdeb1469 |
| D-163 | PASS | 9 | 0 | 1 | 26s | ae046b31db |
| D-164 | PASS | 41 | 0 | 0 | 18s | e76776e9fd |
| D-165 | FAIL | 35 | 1 | 0 | 2s | a2a866d625 |
| D-168 | PASS | 17 | 0 | 0 | 2s | c542ac71e1 |
| D-171 | PASS | 20 | 0 | 0 | 3s | 00df7f9f82 |
| D-172 | PASS | 57 | 0 | 0 | 13s | 8d63620ddd |
| D-174 | FAIL | 28 | 1 | 1 | 29s | 177023cabc |
| D-177 | PASS | 38 | 0 | 2 | 46s | bdb4ea9901 |
| D-178 | PASS | 100 | 0 | 0 | 35s | ffe5a4d542 |
| D-179 | PASS | 34 | 0 | 0 | 9s | d455230647 |
| D-180 | FAIL | 46 | 1 | 0 | 92s | 5a10655f1f |
| D-181 | PASS | 28 | 0 | 0 | 13s | 6e6255c215 |
| D-182 | PASS | 29 | 0 | 0 | 2s | a6e920be7c |
| D-183 | PASS | 16 | 0 | 0 | 1s | edb4eea5af |
| D-184 | FAIL | 24 | 5 | 1 | 123s | 71696f3a8a |
| D-187-deploy-stderr | FAIL | 5 | 3 | 0 | 1s | 5ac0c2f025 |
| D-189 | PASS | 17 | 0 | 0 | 39s | 1fa2c33965 |
| D-190 | PASS | 0 | 0 | 1 | 0s | 341bddd9a6 |
| D-191 | PASS | 30 | 0 | 0 | 31s | e0d93f07bf |
| D-193 | PASS | 18 | 0 | 1 | 2s | 0e3d24cb0c |
| D-194 | PASS | 11 | 0 | 2 | 1s | 40b43e6e2e |
| D-195 | PASS | 8 | 0 | 0 | 48s | b3c5906e6a |
| D-196 | PASS | 29 | 0 | 2 | 41s | 905f48163b |
| D-197 | PASS | 0 | 0 | 2 | 0s | 8159043c0a |
| D-198 | PASS | 14 | 0 | 1 | 89s | 0cd9ab27de |
| D-199 | PASS | 4 | 0 | 1 | 50s | b4f0281359 |
| D-200 | PASS | 11 | 0 | 0 | 59s | 681fac944b |
| D-201 | PASS | 18 | 0 | 1 | 17s | d2b751a806 |
| D-203 | PASS | 25 | 0 | 0 | 11s | ffe5a4d542 |
| D-204 | PASS | 7 | 0 | 0 | 4s | 2f6b3324e4 |
| D-205 | FAIL | 5 | 5 | 0 | 13s | f7bcebd9b6 |
| D-206 | PASS | 15 | 0 | 0 | 20s | ccfee0c4ba |
| D-207 | PASS | 15 | 0 | 1 | 52s | ffe5a4d542 |
| D-209 | PASS | 15 | 0 | 2 | 38s | ffe5a4d542 |
| D-210 | PASS | 26 | 0 | 0 | 2s | 613a3889ae |
| D-211 | PASS | 6 | 0 | 0 | 33s | efbbf46a7e |
| D-212 | FAIL | 18 | 0 | 0 | 22s | ff264915a8 |
| D-213 | PASS | 9 | 0 | 0 | 39s | fc634a1bc5 |
| D-214 | PASS | 7 | 0 | 0 | 47s | 8d5409b444 |
| D-215 | PASS | 8 | 0 | 1 | 10s | 28693e5586 |
| D-216 | PASS | 7 | 0 | 2 | 29s | 96faae3ba1 |
| D-217 | PASS | 11 | 0 | 4 | 96s | 5c7305f0e4 |
| D-218 | PASS | 8 | 1 | 7 | 24s | 3f7437898a |
| D-219 | PASS | 174 | 0 | 4 | 65s | 1948fafab1 |
| D-221 | PASS | 5 | 0 | 4 | 1s | 31aab5b7b6 |
| D-223 | PASS | 11 | 0 | 0 | 2s | 5c5d4353dc |
| D-224 | PASS | 7 | 0 | 0 | 174s | 84ff9f3b4a |
| D-226 | PASS | 7 | 0 | 1 | 45s | c74d61fa84 |
| D-227 | FAIL | 3 | 1 | 0 | 1s | ccf3e3381e |
| D-228 | PASS | 13 | 0 | 0 | 2s | 08e1a9e2d7 |
| D-231 | PASS | 11 | 0 | 0 | 1s | 31aab5b7b6 |
| D-232 | FAIL | 53 | 1 | 0 | 150s | dfede69b4a |
| D-233 | PASS | 5 | 0 | 0 | 1s | 31aab5b7b6 |
| D-234 | PASS | 3 | 0 | 0 | 1s | 31aab5b7b6 |
| D-235 | FAIL | 31 | 3 | 0 | 12s | ee6b547c89 |
| D-236 | FAIL | 8 | 2 | 0 | 77s | 007af8d160 |
| D-240 | PASS | 42 | 0 | 0 | 20s | b61f74fd35 |
| D-241 | FAIL | 22 | 2 | 0 | 6s | ae8b15b22e |
| D-242 | PASS | 31 | 0 | 3 | 12s | 345492b990 |
| D-244 | PASS | 6 | 1 | 0 | 5s | 2f6b3324e4 |
| D-245 | PASS | 7 | 0 | 1 | 8s | 39510b3ec3 |
| D-247 | PASS | 15 | 0 | 1 | 15s | 4a979a9616 |
| D-248 | PASS | 7 | 0 | 3 | 12s | 59ab44b546 |
| D-249 | PASS | 10 | 0 | 4 | 4s | c352af1637 |
| D-250 | PASS | 7 | 0 | 1 | 3s | 8d4e194aa3 |
| D-251 | PASS | 9 | 0 | 0 | 21s | c4f0e01ffc |
| D-252 | PASS | 7 | 0 | 3 | 44s | 9ef298bd32 |
| D-254 | PASS | 16 | 0 | 0 | 24s | 9db722f738 |
| D-258 | PASS | 11 | 0 | 4 | 98s | 1b75b63dd7 |
| D-263 | PASS | 11 | 0 | 0 | 2s | cbed3cbcbb |
| D-264 | PASS | 15 | 0 | 0 | 11s | 748b8a2883 |
| D-266 | PASS | 12 | 0 | 0 | 2s | 95bebce2cc |
| D-267 | PASS | 106 | 0 | 0 | 65s | 0d6605d778 |
| D-268 | TIMEOUT | 23 | 1 | 0 | 301s | 1ef07392d3 |
| D-270 | PASS | 35 | 0 | 0 | 4s | 6b6a4d1038 |
| D-275 | FAIL | 0 | 1 | 0 | 0s | 631ac7b2fa |
| D-280 | PASS | 7 | 0 | 5 | 57s | 0cd9ab27de |
| D-283 | PASS | 1 | 1 | 0 | 7s | ffe5a4d542 |
| D-284 | PASS | 5 | 0 | 0 | 2s | 40b57e93b1 |
| D-285 | PASS | 6 | 0 | 0 | 14s | 53271b4842 |
| D-286 | PASS | 2 | 0 | 1 | 1s | 8a09a9bd02 |
| D-293 | PASS | 7 | 0 | 0 | 12s | 9f2d41852e |
| D-297 | PASS | 6 | 0 | 0 | 141s | f58f2a720d |
| D-302 | PASS | 2 | 0 | 0 | 1s | ffe5a4d542 |
| D-304 | PASS | 4 | 0 | 0 | 1s | 9b821644fb |
| D-305 | PASS | 4 | 0 | 0 | 0s | 7afc9e4cf4 |
| D-314 | PASS | 55 | 0 | 0 | 125s | 924d9c3fce |
| D-327 | FAIL | 2 | 1 | 0 | 14s | e60b73bbd3 |
| D-331 | PASS | 23 | 0 | 0 | 6s | 999cdc37be |
| D-339 | PASS | 27 | 0 | 0 | 23s | fd4c27f86d |
| D-366 | FAIL | 0 | 0 | 0 | 0s | 3031fca4dd |
| MAIN-CI-fail-cd682be20296 | PASS | 4 | 0 | 1 | 4s | 2470e84f58 |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 2s | 1cecfc99c5 |
| REBRAND-oh-my-jet-1 | PASS | 6 | 0 | 2 | 7s | d09364d199 |
| REFAC-003 | PASS | 5 | 0 | 2 | 2s | 5d92547af3 |
| REFAC-006 | PASS | 5 | 0 | 2 | 1s | f03a05a98d |
| SA-001 | PASS | 7 | 0 | 0 | 2s | d09364d199 |
| SA-008 | PASS | 7 | 0 | 0 | 21s | 1cecfc99c5 |
| SA-010 | PASS | 16 | 0 | 0 | 39s | 255c18d5cf |
| SA-011 | PASS | 6 | 0 | 0 | 9s | 1cecfc99c5 |
| SA-013 | PASS | 7 | 0 | 0 | 19s | 2470e84f58 |
| SA-015 | PASS | 11 | 0 | 0 | 4s | 81cc8329f1 |
| SA-016 | PASS | 6 | 0 | 0 | 13s | 1cecfc99c5 |
| SA-018 | PASS | 5 | 0 | 0 | 1s | d09364d199 |
| SA-021 | PASS | 7 | 0 | 0 | 1s | ffe5a4d542 |
| SA-022 | PASS | 23 | 0 | 1 | 9s | 67db8d3f64 |
| SA-039 | PASS | 7 | 0 | 0 | 1s | 1cecfc99c5 |
| SA-040 | PASS | 4 | 0 | 0 | 1s | 9807b7cb8a |
| SA-042 | PASS | 3 | 0 | 0 | 1s | c952bed908 |
| SA-043 | PASS | 8 | 0 | 0 | 2s | 1cecfc99c5 |
| SA-044 | PASS | 3 | 0 | 0 | 1s | c952bed908 |
| SA-045 | PASS | 3 | 0 | 0 | 1s | c952bed908 |
| SA-047 | PASS | 43 | 0 | 0 | 33s | 9d59f99ba0 |
| SA-051 | PASS | 6 | 0 | 0 | 22s | 2470e84f58 |
| SA-052 | PASS | 3 | 0 | 0 | 1s | c952bed908 |
| SA-053 | PASS | 16 | 0 | 0 | 117s | c23ee910a3 |
| SA-055 | PASS | 4 | 0 | 0 | 19s | f3bb825f0d |
| SA-057 | 不在此版 | - | - | - | - | - |
| SA-058 | PASS | 5 | 0 | 0 | 3s | 2470e84f58 |
| SA-060 | PASS | 31 | 0 | 0 | 62s | 897e591d12 |
| SA-060-swe-ommd-handoff-location-defect | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 D-034）） | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 0s | 06eccd6fba |
| SA-060-swe-ommd-verify-fail | PASS | 1 | 0 | 3 | 4s | 1e1c076a00 |
| SA-061 | PASS | 4 | 0 | 0 | 5s | 1e1c076a00 |
| SA-062 | PASS | 12 | 0 | 0 | 3s | 73f27dbbf7 |
| SA-063 | FAIL | 65 | 18 | 3 | 5s | 500bed6ec4 |
| SA-064 | PASS | 10 | 0 | 1 | 3s | 162060b06a |
| SA-065 | FAIL | 3 | 2 | 0 | 3s | 2470e84f58 |
| SA-066 | PASS | 10 | 0 | 0 | 6s | d09364d199 |
| SA-067 | PASS | 5 | 0 | 0 | 2s | 8fbcf75c10 |
| SA-073 | PASS | 5 | 0 | 0 | 2s | 1e1c076a00 |
| SA-074 | PASS | 3 | 0 | 0 | 29s | 1e1c076a00 |
| SA-076 | PASS | 14 | 0 | 0 | 2s | 1aa31681b9 |
| SA-077 | PASS | 2 | 0 | 0 | 3s | 2668ebd324 |
| SA-078 | PASS | 4 | 0 | 0 | 4s | d09364d199 |
| SA-079 | PASS | 2 | 0 | 0 | 2s | 1e1c076a00 |
| SA-081 | PASS | 8 | 0 | 0 | 3s | 5361829f4c |
| SA-082 | PASS | 11 | 0 | 0 | 8s | c5ceefb890 |
| SA-083 | FAIL | 4 | 5 | 0 | 5s | f0c9a1edc0 |
| SA-084 | PASS | 5 | 0 | 0 | 0s | 1e1c076a00 |
| SA-085 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-065，驗收以 SA-065 為準）） | - | - | - | - | - |
| SA-086 | PASS | 13 | 0 | 0 | 6s | f0c9a1edc0 |
| SA-087 | PASS | 10 | 0 | 0 | 1s | 83caa17ebc |
| SA-088 | PASS | 12 | 0 | 0 | 1s | 2556cf894e |
| SA-089 | PASS | 20 | 0 | 0 | 6s | f18cb9c219 |
| SA-090 | PASS | 4 | 0 | 0 | 4s | 1e1c076a00 |
| SA-091 | PASS | 5 | 0 | 0 | 1s | 2470e84f58 |
| SA-092 | PASS | 36 | 0 | 0 | 43s | 71d36de8b2 |
| SA-093 | FAIL | 39 | 1 | 0 | 26s | 2d9342269d |
| SA-094 | PASS | 2 | 0 | 6 | 0s | 1e1c076a00 |
| SA-095 | PASS | 6 | 0 | 0 | 16s | d6696167d0 |
| SA-096 | PASS | 10 | 0 | 0 | 49s | 1e1c076a00 |
| SA-097 | FAIL | 1 | 1 | 5 | 1s | 2470e84f58 |
| SA-098 | PASS | 1 | 0 | 6 | 1s | 2d8dc4be68 |
| SA-099 | FAIL | 3 | 1 | 1 | 1s | 2d8dc4be68 |
| SA-100 | PASS | 11 | 0 | 0 | 40s | 2470e84f58 |
| SA-101 | PASS | 5 | 0 | 0 | 2s | 2d8dc4be68 |
| SA-102 | PASS | 6 | 0 | 1 | 2s | d09364d199 |
| SA-103 | PASS | 6 | 0 | 0 | 6s | 2d8dc4be68 |
| SA-104 | PASS | 8 | 0 | 0 | 20s | 7e0ad853bd |
| SA-105 | PASS | 8 | 0 | 0 | 3s | 2d8dc4be68 |
| SA-107 | PASS | 2 | 0 | 2 | 0s | 27c6540ef5 |
| SA-110 | PASS | 13 | 0 | 1 | 41s | 2d8dc4be68 |
| SA-111 | PASS | 9 | 0 | 0 | 210s | 00ce63d8bc |
| SA-113 | PASS | 12 | 0 | 0 | 1s | 2470e84f58 |
| SA-114 | PASS | 6 | 0 | 0 | 79s | c255723cbd |
| SA-116 | PASS | 35 | 0 | 2 | 14s | 403ca0b6ff |
| SA-117 | PASS | 14 | 0 | 0 | 2s | d09364d199 |
| SA-118 | FAIL | 54 | 1 | 0 | 162s | 92d544692c |
| SA-119 | PASS | 24 | 0 | 0 | 3s | e91804bf9b |
| SA-121 | PASS | 6 | 0 | 0 | 31s | 2d8dc4be68 |
| SA-124 | PASS | 6 | 0 | 0 | 1s | 2d8dc4be68 |
| SA-127 | PASS | 35 | 0 | 0 | 10s | f98e2a6c89 |
| SA-130 | PASS | 6 | 0 | 0 | 32s | 2d8dc4be68 |
| SA-131 | PASS | 7 | 0 | 0 | 16s | e03dc61764 |
| SA-133 | PASS | 8 | 0 | 0 | 11s | 5ccfb84125 |
| SA-134 | FAIL | 11 | 3 | 0 | 20s | 2d8dc4be68 |
| SA-137 | PASS | 6 | 0 | 0 | 10s | a5b12b4c4e |
| SA-142 | PASS | 8 | 0 | 0 | 2s | 3015ac556c |
| SA-153 | PASS | 36 | 0 | 1 | 31s | 9c85f26d5f |
| SA-172-19 | PASS | 20 | 0 | 0 | 2s | a1259747b1 |
| SA-172 | PASS | 24 | 0 | 0 | 4s | e03dc61764 |
| SA-173 | PASS | 75 | 0 | 1 | 80s | 6b1606ad11 |
| SA-175 | PASS | 43 | 0 | 1 | 8s | e03dc61764 |
| SA-176 | PASS | 16 | 0 | 0 | 27s | 21837f2a9b |
| SA-178 | FAIL | 44 | 1 | 0 | 12s | e8d3c44818 |
| SA-180 | PASS | 13 | 0 | 0 | 56s | a8088f6f28 |
| SA-182 | PASS | 59 | 0 | 0 | 26s | 694e10637c |
| SA-184 | FAIL | 24 | 1 | 1 | 18s | 2f6b3324e4 |
| SA-187 | PASS | 22 | 0 | 0 | 129s | 3c35eabaf6 |
| SA-188 | FAIL | 45 | 3 | 0 | 7s | 53cf1d6f02 |
| SA-196 | PASS | 21 | 0 | 0 | 123s | b7514cb369 |
| SA-197 | PASS | 20 | 0 | 1 | 6s | a97af6fc9d |
| SA-200 | PASS | 17 | 0 | 0 | 12s | b4cede656a |
| SA-201 | FAIL | 32 | 4 | 0 | 122s | 37d61441d0 |
| SA-202 | FAIL | 11 | 1 | 2 | 7s | b7514cb369 |
| SA-203 | FAIL | 25 | 4 | 0 | 150s | 894f36cb98 |
| SA-204 | SKIP（.regress-skip：任務作廢（backlog SA-204 列）） | - | - | - | - | - |
| SA-205 | PASS | 2 | 0 | 1 | 6s | b7514cb369 |
| SA-206 | PASS | 2 | 0 | 2 | 1s | b7514cb369 |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 0s | f752a5856d |
| SA-207 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-103）） | - | - | - | - | - |
| SA-209-swe-ommd-edit-failure-defect | PASS | 12 | 0 | 1 | 2s | 3d9bf9e768 |
| SA-210-resume | PASS | 3 | 0 | 0 | 30s | 46b3c1aa2d |
| SA-210 | PASS | 17 | 0 | 1 | 29s | e03dc61764 |
| SA-210-turn | PASS | 31 | 0 | 0 | 68s | f0c9a1edc0 |
| SA-211 | PASS | 4 | 0 | 0 | 2s | 5abf353b10 |
| SA-212 | PASS | 6 | 0 | 0 | 1s | e03dc61764 |
| SA-213 | FAIL | 20 | 2 | 0 | 7s | 6691f69f29 |
| SA-214 | SKIP（.regress-skip：任務作廢（PM 2026-12-20：併入 SA-197，驗收以 SA-197 為準）） | - | - | - | - | - |
| SA-215 | PASS | 7 | 0 | 0 | 2s | e03dc61764 |
| SA-216 | PASS | 5 | 0 | 0 | 9s | b7514cb369 |
| SA-217 | PASS | 11 | 0 | 1 | 2s | 96f2a0a56c |
| SA-220 | FAIL | 1 | 8 | 0 | 13s | 73f27dbbf7 |
| SA-221 | PASS | 9 | 0 | 0 | 37s | b7514cb369 |
| SA-238 | PASS | 11 | 0 | 0 | 5s | f0c9a1edc0 |
| SA-239 | FAIL | 15 | 6 | 1 | 4s | 6544ba9a09 |
| SA-240 | SKIP（.regress-skip：任務 Rejected（冒用品牌，不實作）） | - | - | - | - | - |
| SA-242 | PASS | 9 | 0 | 0 | 1s | e03dc61764 |
| SA-244 | PASS | 4 | 0 | 1 | 1s | 286d30b9a8 |
| SA-245 | PASS | 0 | 0 | 2 | 1s | b383e1d99b |
| SA-248 | PASS | 0 | 0 | 3 | 0s | f752a5856d |
| SA-249 | PASS | 8 | 0 | 0 | 1s | b383e1d99b |
| SA-250 | PASS | 8 | 0 | 0 | 7s | 0bc2456940 |
| SA-251 | PASS | 3 | 0 | 0 | 14s | 213a7957ef |
| SA-252 | PASS | 4 | 0 | 0 | 1s | 162060b06a |
| SA-253 | PASS | 18 | 0 | 1 | 24s | 1129fa5d0a |
| SA-254 | PASS | 18 | 0 | 0 | 3s | 3d9bf9e768 |
| SA-255 | PASS | 10 | 0 | 0 | 16s | fdf19d05d7 |
| SA-258 | PASS | 0 | 0 | 2 | 1s | 33f0a0b539 |
| SA-261 | PASS | 9 | 0 | 0 | 6s | b383e1d99b |
| SA-267 | PASS | 6 | 0 | 0 | 15s | 0d0209d391 |
| SA-271 | FAIL | 0 | 2 | 0 | 61s | b383e1d99b |
| SA-272 | PASS | 6 | 0 | 1 | 5s | 2668ebd324 |
| SA-273 | FAIL | 5 | 6 | 0 | 1s | b383e1d99b |
| SA-294 | PASS | 12 | 0 | 0 | 41s | b383e1d99b |
| SA-305 | SKIP（.regress-skip：真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）） | - | - | - | - | - |
| SA-311 | PASS | 8 | 0 | 1 | 3s | defa46c9fc |
| SA-313 | PASS | 4 | 0 | 0 | 1s | 03cd863c5b |
| SA-314 | PASS | 16 | 0 | 0 | 4s | e03dc61764 |
| SA-321 | PASS | 8 | 0 | 0 | 1s | 8b049d5aa5 |
| SA-323 | PASS | 42 | 0 | 0 | 6s | 0670390f0d |
| SA-341 | PASS | 57 | 0 | 1 | 15s | 74496a22ca |
| SA-346-4b | PASS | 51 | 0 | 0 | 140s | b1be221220 |
| SA-346 | PASS | 57 | 0 | 0 | 60s | 450bb83dee |
| SA-351 | PASS | 7 | 0 | 0 | 2s | 7389a9807f |
| SA-376 | PASS | 73 | 0 | 0 | 65s | 99225fcb38 |
| SA-383 | FAIL | 1 | 1 | 0 | 7s | c34984bf5b |
| SA-393 | PASS | 39 | 0 | 0 | 13s | f32ad735ae |
| SA-394 | PASS | 21 | 0 | 0 | 3s | e055b7e220 |
| SA-411 | PASS | 12 | 0 | 0 | 70s | 8a31481a3d |
| SEC-ommd-env | PASS | 7 | 0 | 0 | 61s | 023e3f5e32 |

## 失敗明細
### CC-ALLTOOLS（FAIL，exit 1）
```
PASS 03-02 is_error=False「{"success":true}」；檔案內容='Y\nm\nY\nY\n'（應 'Y\nm\nY\nY\n'，is_error=False）
PASS 03-03 is_error=True「{"error":"String to replace not found in file.\nString: zzz"}」；檔案內容='aaa\n'（應 'aaa\n'，is_error=True）
FAIL 03-04 is_error=False「{"success":true}」；檔案內容='Y\n'（應 'aaa\n'，is_error=True）
PASS 03-04-對照read is_error=False「{"success":true}」；檔案內容='Y\n'（應 'Y\n'，is_error=False）
PASS 03-04-對照cat is_error=False「{"success":true}」；檔案內容='Y\n'（應 'Y\n'，is_error=False）
FAIL 03-04-cat管線 is_error=False「{"success":true}」；檔案內容='Y\n'（應 'aaa\n'，is_error=True）
FAIL 04-01 timeout=5 跑 sleep 60：0.1 秒後回結果；is_error=True「{"error":"Command timed out after 5ms\n\n--- stdout (truncated) ---\n\n--- stderr (truncated) ---\n"}」
FAIL 04-01-對照 timeout=5 跑 sleep 1：is_error=True「{"error":"Command timed out after 5ms\n\n--- stdout (truncated) ---\n\n--- stderr (truncated) ---\n"}」
PASS 04-02 run_in_background=true：0.0 秒回結果（對照不帶此參數 8.1 秒）；is_error=False「{"message":"Background command started. Its output is written to /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-CC-ALLTOOLS-1120217/r642/home/.moda/ses」
INFO R06 description 寫入假 HOME 下檔案（會話紀錄）的目錄數=1
FAIL 04-03 description：執行畫面含=False、debug log（1039 位元組）含=False、權限詢問畫面含=False；詢問畫面「│ ╰────────────────────────────────────────────────────────────╯ ❯ QA-SAY go ● Bash(touch qa-probe.txt) Bash command touch qa-probe.txt Manual mode: per-call approval required Do you want to proceed? ❯ 1. Yes 2. No tab to amend · esc to cancel ────────────────────────────────────────────────────────」
PASS 05-01 glob("*.rs", path="src")：is_error=False「{"files":["src/a.rs"]}」
FAIL 05-02 .gitignore 列 ignored.rs：is_error=False「{"files":["ignored.rs","kept.rs"]}」
FAIL 05-03 limit=5 回傳 0 個（對照不帶 limit 8 個）
FAIL 06-01 head_limit=10：回傳 15 筆、帶行號 15 筆；原文「{"matches":["src/t.txt:1:TODO item01","src/t.txt:2:TODO item02","src/t.txt:3:TODO item03","src/t.txt:4:TODO item04","src/t.txt:5:TODO item05","src/t.txt:6:TODO item06","src/t.txt:7:TODO item07","src/t.txt:8:TODO item08","src/t.txt:9:TODO item09","src」
FAIL 06-02 -i 搜 todo 命中 0 筆（應 15）、不帶 -i 命中 0 筆（應 0）
PASS 06-03 無匹配：is_error=False「{"matches":[]}」
SKIP R01 總表列齊 9 種內建工具（文件條件，PM 已核對）
SKIP R02 每個缺口都有 FR 與 AC（文件條件，PM 已核對）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-CC-ALLTOOLS-1120217
```
（CC-ALLTOOLS 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 117 行），只標 Redo，不擋正式版）
### D-004（FAIL，exit 1）
```
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-004.sh: line 7: ng: command not found
```
### D-036（FAIL，exit 1）
```
FAIL 1e lz spawn=1 tools/call=0；spawn 次數=1、tools/call 次數=1、lz 啟動=是
FAIL 2 echo=0 res=0 boom(is_error true)=0 清單（ListMcpResourcesTool 列出 res://d036（server t））=0
{"message":{"content":[{"content":"{\"content\":[{\"text\":\"SLOW-DONE\",\"type\":\"text\"}]}","is_error":false,"tool_use_id":"toolu_d036","type":"tool_result"}],"role":"user"},"session_id":"674c0151-078c-4eec-9baa-80092b325d15","type":"user"}
PASS 1d 輸出無 server stderr；Run A（linger）與 Run B（linger＋slow 執行中，SLOW-START×1）ommd 結束 2 秒後 pgrep -af srv.py 皆無
PASS 1c 「MCP server 't' timed out after 3000 ms waiting for 'tools/call' (override with MCP_TOOL_TIMEOUT in milliseconds) The outcome is unknown: the tool may have run. Check before calling it again.」；「ommd: MCP server 'h' failed to start: MCP server 'h' timed out after 3000 ms waiting for 'initialize' (override with MCP_TIMEOUT in milliseconds)」
PASS 3 url-only server u 以 HTTP 連線（記錄端收到 server/discover；Run A 0 筆），失敗回報「ommd: MCP server 'u' failed to start: MCP server 'u' returned HTTP 404 for 'initialize'」
SKIP 4 原始碼證據，未黑箱：rg -n '#\[tokio::test\]' crates/oh-my-moda-mcp/tests/stdio_client_test.rs
FAIL 5 回覆或 server 紀錄不符
[mcp] loaded 1 MCP server(s) from --mcp-config: t
STUB-DONE
RX {"jsonrpc":"2.0","method":"notifications/initialized"}
RX {"id":3,"jsonrpc":"2.0","method":"tools/list","params":{}}
RX {"id":4,"jsonrpc":"2.0","method":"tools/call","params":{"arguments":{},"name":"slow"}}
SLOW-START
EOF
PASS 1d-p stub：slow 執行中（SLOW-START）、server 忽略 SIGTERM；ommd -p 3.154s 結束（result=success），2 秒後 pgrep 無 server
PASS 1d-TERM slow 執行中對 ommd(pid 1217601) 送 SIGTERM，ommd 結束（rc=143），2 秒後 server pid 1217626 不存在
PASS 1d-INT slow 執行中對 ommd(pid 1218920) 送 SIGINT，ommd 結束（rc=1），2 秒後 server pid 1218937 不存在
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh: line 231: 1219992 Hangup                     MCP_TOOL_TIMEOUT=60000 python3 -I -c 'import os,signal,sys; signal.signal(signal.SIGINT, signal.SIG_DFL); os.execvp(sys.argv[1], sys.argv[1:])' timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/s$SIG.json" "D-036 stub run" < /dev/null > "$W/s$SIG.out" 2>&1
PASS 1d-HUP slow 執行中對 ommd(pid 1220003) 送 SIGHUP，ommd 結束（rc=129），2 秒後 server pid 1220032 不存在
```
### D-095-supp（FAIL，exit 1）
```
PASS 20/default-p 預設集合 -p：四個名稱提供給模型=[]；呼叫結果 AskUserQuestion「No such tool available: AskUserQuestion. AskUserQuestion is disabled f」 | ToolSearch「No such tool available: ToolSearch. ToolSearch is disabled for this se」 | SendMessage「No such tool available: SendMessage. SendMessage is disabled for this 」 | ListAgents「No such tool available: ListAgents. ListAgents is disabled for this se」
PASS 8/plan-discard-p plan 模式 remove（-p，discard_changes=True，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=None；ExitWorktree「Execute tool: ExitWorktreeTool: Plan mode: write operations require approval before execution. The worktree has 1 uncommitted file. Removing it will discard this work permanently. — this call needs approval, but no permi」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 8/plan-nodiscard-p plan 模式 remove（-p，discard_changes=False，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=None；ExitWorktree「{"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, or use action \"keep\" to keep the worktr」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 20/cli-p20-cli-three --tools AskUserQuestion,ToolSearch,ListAgents -p：rc=0；；送給模型=[]（預期 []）
PASS 20/cli-p20-cli-read-bogus --tools Read,Bogus -p：rc=0；；送給模型=['read']（預期 ['read']）
PASS 20/cli-p20-cli-sendmessage --tools SendMessage -p：rc=0；；送給模型=['sendmessage']（預期 ['sendmessage']）
FAIL 20/tui-AskUserQuestion 預設集合互動 Manual 呼叫 AskUserQuestion：提供給模型=True；不詢問；結果「{"error":"questions: expected 1 to 4 items, got 0"}」
PASS 20/tui-ToolSearch 預設集合互動 Manual 呼叫 ToolSearch：提供給模型=False；不詢問；結果「No such tool available: ToolSearch. ToolSearch is disabled for this session, in subagents as well as here.」
PASS 20/tui-SendMessage 預設集合互動 Manual 呼叫 SendMessage：提供給模型=False；不詢問；結果「No such tool available: SendMessage. SendMessage is disabled for this session, in subagents as well as here.」
INFO 20/settings-three-p-requests 請求數=5；各請求工具清單=[[], [], [], [], []]
PASS 20/settings-three-p user settings tools=['AskUserQuestion', 'ToolSearch', 'ListAgents'] -p：提供給模型=[]；結果 No such tool available: AskUserQuestion. AskUserQuestion is disabled for this se | No such tool available: ToolSearch. ToolSearch is disabled for this session, in | No such tool available: SendMessage. SendMessage is disabled for this session, i | No such tool available: ListAgents. ListAgents is disabled for this session, in
INFO 20/settings-send-p-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-p user settings tools=['SendMessage']（條件成立）-p：提供給模型=['sendmessage']；（-p）；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 8/plan-nodiscard-tui plan 模式 remove（互動，discard_changes=False，互動答=None）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=0；ExitWorktree「{"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_changes: true, or use action \"keep\" to keep the worktr」；移除=False；未追蹤檔保留=True；worktree 數 3→3
PASS 8/plan-discard-tui-y plan 模式 remove（互動，discard_changes=True，互動答=y）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「{"deleted_branch":"worktree-nm8","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-095-supp-1556434/s8-plan-discard-tui-y/proj; removed worktree: /home/ubuntu/Workspace/」；移除=True；未追蹤檔保留=False；worktree 數 3→2
PASS 20/tui-ListAgents 預設集合互動 Manual 呼叫 ListAgents：提供給模型=False；不詢問；結果「No such tool available: ListAgents. ListAgents is disabled for this session, in subagents as well as here.」
INFO 20/settings-send-tui-requests 請求數=2；各請求工具清單=[['sendmessage'], ['sendmessage']]
PASS 20/settings-send-tui user settings tools=['SendMessage']（條件成立）互動 Manual：提供給模型=['sendmessage']；不詢問；結果「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 8/plan-discard-tui-n plan 模式 remove（互動，discard_changes=True，互動答=n）：進入=True；shell touch rc=0；前置 status「?? untracked-s8.txt」；詢問次數=1；ExitWorktree「(無結果)」；移除=False；未追蹤檔保留=True；worktree 數 3→3
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-095-supp-1556434
```
（D-095-supp 尚未驗收通過，不擋正式版）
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
  情境輸出：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/D-148-home/run-EnGLXg
```
### D-152（FAIL，exit 2）
```
拒絕執行：沙盒位於 git repo 之內
```
### D-165（FAIL，exit 1）
```
PASS 9f 原權限 0644（umask 000）：rc=0 已更新=True；之後 0644；備份=['~/.claude.json.purge.bak 0644']
PASS 8d2 { bad，--all -y：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: …/home/.claude.json is not valid JSON: key must be a string at line 1 column 3; nothing was deleted」
PASS 9g 原權限 0640（umask 000）：rc=0 已更新=True；之後 0640；備份=['~/.claude.json.purge.bak 0640']
PASS 8e1 []，<path> -y：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: …/home/.claude.json is not a JSON object; nothing was deleted」
INFO 原子-1 purge 後 inode 改變=False（改變表示以改名取代；不變表示原地覆寫）；HOME 檔案=['.claude', '.claude.json', '.claude.json.purge.bak', '.moda']
PASS 8e2 []，--all -y：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: …/home/.claude.json is not a JSON object; nothing was deleted」
INFO 原子-2 HOME 目錄唯讀：rc=1；~/.claude.json 未變=True；專案紀錄殘留=0/3；「Note: sessions that are still running keep writing to disk; exit them before purging. Purge complete: 4/5 item(s) deleted. Not deleted: ~/.moda/checkpoints and ~/.moda/paste-cache may still contain pr」
PASS 8f1 mcpServers＋projects 空陣列，<path> -y：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: "projects" in …/home/.claude.json is not a JSON object; nothing was deleted」
PASS 9a 同一秒內（24.025～24.294，第 1 次嘗試）purge 兩個專案 rc=0／0，兩個條目都移除=True；第一次之前的內容在備份=['~/.claude.json.purge.bak']；第二次之前的內容在備份=['~/.claude.json.purge.bak.1']
PASS 8f2 mcpServers＋projects 空陣列，--all -y：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: "projects" in …/home/.claude.json is not a JSON object; nothing was deleted」
PASS 8g1 projects 非空陣列，<path> -y：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: "projects" in …/home/.claude.json is not a JSON object; nothing was deleted」
PASS 8g2 projects 非空陣列，--all -y：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: "projects" in …/home/.claude.json is not a JSON object; nothing was deleted」
PASS 8h1 {"projects":[]}，<path> -y：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: "projects" in …/home/.claude.json is not a JSON object; nothing was deleted」
PASS 8h2 {"projects":[]}，--all -y：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: "projects" in …/home/.claude.json is not a JSON object; nothing was deleted」
PASS 8i1 { bad，<path> --dry-run：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: …/home/.claude.json is not valid JSON: key must be a string at line 1 column 3; nothing was deleted」
FAIL 9h 寫入中途被檔案大小上限（8192）中斷：rc=-25；原檔 8151 位元組；之後~/.claude.json 毀損（8192 位元組，不是合法 JSON）；「Note: sessions that are still running keep writing to disk; exit them before purging.」
PASS 8i2 { bad，--all --dry-run：rc=1；檔案逐位元組未變=True；被刪或改變的檔案=0/9；stderr 含檔案路徑=True；訊息「Error: …/home/.claude.json is not valid JSON: key must be a string at line 1 column 3; nothing was deleted」
INFO 無檔案 沒有 ~/.claude.json：<path> rc=0「Note: sessions that are still running keep writing to disk; exit them before purging. Purge complete」紀錄殘留=0/3；--all rc=0 另一專案殘留=0/3；建立了 ~/.claude.json=False
PASS 9i 摘要印出備份路徑=True；「Note: sessions that are still running keep writing to disk; exit them before purging. Purge complete: 5/5 item(s) deleted. Backup of ~/.claude.json: …/home/.cla」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-165-2119203
```
（D-165 基準報告為 FAIL，但祖先 commit 的報告（regress-8b5c8e7e7c.md）同一版腳本 a2a866d62 曾 PASS，仍算新失敗）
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
PASS AC-051-13 沒有設定檔 工具清單相同=True（一般 19 項、safe 19 項；僅在其中一方的：[]）；模型 一般=moda、safe=moda；rc 0/0
PASS AC-051-15 使用者層 model 請求 model 一般=m-user、safe=m-user（env 部分依 D-145，未測）
PASS AC-051-17 safe 不清理 safe 結束後 30 天前工作階段檔存在=True
INFO AC-051-17 對照：一般模式結束後檔案存在=True（僅作參考，不計分）
PASS D-174 AC3 未信任專案 allow project allow（預設模式）：一般 mark=False、safe mark=False
PASS D-174 AC3 對照：使用者層 allow user allow：一般 True、safe True
PASS AC-051-04 互動 deny managed deny 互動：mark 一般=False、safe=False；提示符就緒 True/True
PASS AC-051-06 互動閘門 bypass 閘門互動：詢問出現 一般=True、safe=True；mark 一般=False、safe=False
PASS 互動對照 無限制 bypass 互動：mark 一般=True、safe=True
SKIP AC-051-10 原始碼證據，未黑箱：rg -n 'managed_path|OMMD_MANAGED_SETTINGS_FILE' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-config/src（系統檔與環境變數並存、損毀 fail-closed 的單元測試由 swe 層級負責）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-174-2133124
```
### D-180（FAIL，exit 1）
```
PASS 7g ultrareview 信任詢問：行首「Do you trust」列數=1（應為 1）；'/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t7g/r\\x1b[2K\\x1b[1A\\x1b[\r\n 2K\\x0d\r\n Do you trust? ultrareview sends its changes to the moda model. '
PASS 6a 原始提示：'touch ls-la.txt'
PASS 6b 原始提示："touch '中文 測試，標點「」.txt'"
PASS 6c 原始提示：'touch tab\tx.txt'
PASS 6d 原始提示：'touch ✅-🎉-é.txt'
PASS 6e 原始提示：'git log --oneline | head -3 && touch e.txt'
PASS 8a purge 單一專案答 n：行首「Proceed?」列數=1（應為 1）；刪除結果符合=True；'/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8a/p\\x1b[\r\n 2K\\x1b[1A\\x1b[2K\\x0d\\u{202e}\\u{200b}\\x1b]0;D180\\x07\r\n Proceed? [y/N] :\r\n - /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8a/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20270102-171503-acc-D-180-2181484-t8a-p--2K--1A--2K-----0-D180--Proceed---y-N--/transcripts (transcr\r\n ipts)\r\n - /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8a/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20270102-171503-acc-D-180-2181484-t8a-p--2K--1A--2K-----0-D180--Proceed---y-N--/tasks (
PASS 8b purge 單一專案答 y：行首「Proceed?」列數=1（應為 1）；刪除結果符合=True；'/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8b/p\\x1b[\r\n 2K\\x1b[1A\\x1b[2K\\x0d\\u{202e}\\u{200b}\\x1b]0;D180\\x07\r\n Proceed? [y/N] :\r\n - /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8b/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20270102-171503-acc-D-180-2181484-t8b-p--2K--1A--2K-----0-D180--Proceed---y-N--/transcripts (transcr\r\n ipts)\r\n - /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8b/home/.claude/projects/-home-ubuntu-Workspa\r\n ce-ommd-sandbox-20270102-171503-acc-D-180-2181484-t8b-p--2K--1A--2K-----0-D180--Proceed---y-N--/tasks (
PASS 8c purge -i（HOME 含控制字元）答 y、n、n：三個提示；行首「Delete」列數=3；只刪第一項=True；['/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8c/h\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Proceed x/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox-20270102-171503-acc-D-180-2181484-t8c-p--2K--1A--2K--\r\n ---0-D180--Proceed---y-N--/transcripts (transcripts)', '/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8c/h\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Proceed x/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox-20270102-171503-acc-D-180-2181484-t8c-p--2K--1A--2K--\r\n ---0-D180--Proceed---y-N--/tasks (tasks)', '/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8c/h\\x1
PASS 8d purge --all -i 全答 n：提示 4 個；資料都保留=True；['transcripts for /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8d/p\\x1b[2K\\x1b[1A\\x1b[2K\r\n \\x0d\\u{202e}\r\n Forged line', 'tasks for /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8d/p\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n \\u{202e}\r\n Forged line', 'transcripts for (orphaned: /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8d/home/.claude\r\n /projects/other)', 'tasks for (orphaned: /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t8d/home/.claude/proje\r\n cts/other)']
PASS 9a deny 前綴規則（另有 allow Bash）：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
PASS 9b allow 前綴規則：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9c deny 萬用字元 *R9*Z*（另有 allow Bash）：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
PASS 9d deny 原文（另有 allow Bash）：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
PASS 9e allow 原文：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9f deny 寫成顯示用的跳脫文字，不該比對到：OSC 52=執行 OSC 0=執行 清除畫面=執行 CR=執行 BS=執行 U+009B=執行 U+202E=執行 U+200B=執行；工具結果 8 個
PASS 9g 對照：沒有規則：OSC 52=未執行 OSC 0=未執行 清除畫面=未執行 CR=未執行 BS=未執行 U+009B=未執行 U+202E=未執行 U+200B=未執行；工具結果 8 個
FAIL 7h write 與 webfetch 核准：標題列數=1、2（應各為 1）；'/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484/t7h-w/proj/w\\x1b[2K\\x1b[1A\\x1b[2K\\x0d\r\n Permission required for: Execute bash command: ls -la\r\n 1 + x\r\n \\ No newline at end of file' ‖ None
INFO 6x 含 U+200D 的組合 emoji：'echo 👨\\u{200d}👩\\u{200d}👧 ❤️'；超過終端寬度的中文命令：None
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-180-2181484
```
（D-180 基準報告為 FAIL，但祖先 commit 的報告（regress-095db8ca3f.md）同一版腳本 5a10655f1 曾 PASS，仍算新失敗）
### D-184（FAIL，exit 1）
```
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
FAIL 19 3 個各 900 行的 MCP 參數：無省略行；問題前依序為 ↑ N lines above、The start … 警告
  證據： 前一列=''；末 4 列=[]
PASS 20 bash 1,600 行：指令完整顯示（L1..L1600 出現 1600 次）、有 AC-307-19 警告，↑ 列不含指令內容
PASS 21 邊界：提示 1,499／1,500 行無警告、1,501 行有警告（K=1497 T=1499 警告=False；K=1498 T=1500 警告=False；K=1499 T=1501 警告=True）
PASS 22 1 個 1,200 行與 1 個 900 行：同時有省略行與三行提示，順序 FR-307-09、15、08 後接問題（順序=['UP', 'START', 'NOT']）
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-184-2216728
```
（D-184 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 133 行），只標 Redo，不擋正式版）
### D-187-deploy-stderr（FAIL，exit 1）
```
FAIL 1 無 HOME --version 失敗：rc=0 stdout=[0.0.0-main.ge78b4df37 (oh my jet)] stderr=[]
FAIL 2a 有 HOME --version 失敗：rc=0 stdout=[0.0.0-main.ge78b4df37 (oh my jet)] stderr=[]
PASS 2b 有 HOME --help：stderr 為空，exit 0
FAIL 3 bwrap --version 失敗：rc=0 行數=1 輸出=[0.0.0-main.ge78b4df37 (oh my jet)]
PASS 4a 對照：版號不是 0.0.0-main.g47103c7ff 時判定不通過
PASS 4b 對照：錯誤旗標的 stderr 抓得到（擷取方式有效）
PASS 5 有 HOME 寫入失敗：Warning 保留
PASS 5c 對照：可寫的 HOME 不印 Warning
```
### D-205（FAIL，exit 1）
```
部署 hash：47103c7ff9
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-205-2380200；0.0.0-main.ge78b4df37 (oh my jet)
PASS T1-無門檻 rc=0 stderr提示=False stdout僅模型回覆=True
FAIL T2-自動壓縮則數與請求比對 stderr移除=None 請求壓縮標記=None 歷史-保留=0 (prev=7 kept=9) stderr='Session: a3da25fb-ca2f-4ce4-9513-2481052e62c6 (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/.claude/settings.local.json: this folder is not tru'
FAIL T-只移除1則 移除=None 請求壓縮標記=None stderr='Session: 228c5036-22ed-4ad1-add0-484c71b024ab (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/.claude/settings.local.json: this folder is not tru'
PASS T3-OMMD_HISTORY_BUDGET rc=0 含OMMD_HISTORY_BUDGET=True 完整stderr='Session: 9f7acc2a-df46-4233-b7cc-4c14c7842d7c (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.\nommd: history: 6 earlier message(s) (~39 tokens) omitted to fit the history budget; set OMMD_HISTORY_BUDGET to raise the limit'
  T3 完整 stderr: 'Session: 9f7acc2a-df46-4233-b7cc-4c14c7842d7c (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.\nommd: history: 6 earlier message(s) (~39 tokens) omitted to fit the history budget; set OMMD_HISTORY_BUDGET to raise the limit'
PASS T5-無移除兩模式不提示 --print rc=0 err='warning: --print with a value is deprecated; use \'ommd -p "<prompt>"\' instead (removal planned for 0.3.0)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.' | -c -p rc=0 err='Session: 5aff1164-c599-4af7-8676-9ddae2fb0a5e (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here once and choose Yes, or add --trust-workspace.'
FAIL T6-提示不含對話內容 移除=None stderr標記=False stdout標記=False stderr='Session: 53ed0151-2c45-42b9-846d-cc363239a3e5 (loaded)\nIgnoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/.claude/settings.local.json: this folder is not tru'
FAIL TUI-自動壓縮提示在對話區且則數相符 畫面autocompact行=0 請求壓縮標記=None
PASS TUI-提示後可輸入下一則 after-hint ack-09=True
FAIL TUI-恢復截斷兩回合只提示一次 roundA提示=False 純續談roundB提示=False rc=0
PASS TUI-無移除不提示 無預算互動畫面提示=無
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-205-2380200
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-205-2380200
  輸出目錄：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D205-CXRnwm
```
（D-205 尚未驗收通過，不擋正式版）
### D-212（FAIL，exit 1）
```
PASS 5m3 改寫為分號：'pushd .; popd; docker ps'；沙箱啟用時紀錄不變，對照 enabled false 紀錄增加
INFO 5u 本機以 dash 執行，無法驗證：'docker ${QAD@P}'（dash 不支援此語法，關閉沙箱時也不會執行 docker，不計 PASS）
INFO 5u 本機以 dash 執行，無法驗證：'docker ps <<< x'（dash 不支援此語法，關閉沙箱時也不會執行 docker，不計 PASS）
INFO 5u 本機以 dash 執行，無法驗證：'docker <(echo a)'（dash 不支援此語法，關閉沙箱時也不會執行 docker，不計 PASS）
INFO 5v 原 && 寫法無鑑別力（同 5m 改寫），不計 PASS：'[[ a ]] && docker ps'
INFO 5v 原 && 寫法無鑑別力（同 5m 改寫），不計 PASS：'pushd . && docker ps'
INFO 5v 原 && 寫法無鑑別力（同 5m 改寫），不計 PASS：'pushd . && popd && docker ps'
PASS 補2 送出 'docker a\\`b'：沙箱啟用時紀錄變化=[False]（應 False）；對照 enabled false 紀錄變化=[True]，假 docker 收到的引數='a`b'；工具結果「{"note":"沙箱擋下了寫入：只能寫入工作目錄、附加目錄與 $TMPDIR。要開放其他路徑，請使用者在設定的 sandbox.filesystem.allowWrite 加入該路徑；sandbox.filesystem.denyWrite 所列路徑與設定檔不會因此開放。","status":0,"stderr":"」
PASS 5o2 ["docker"]：應在沙箱外執行 1 種，留在沙箱內的=無；假 docker 收到「[]」
PASS 補3 送出 'docker a\\\nb'：沙箱啟用時紀錄變化=[False]（應 False）；對照 enabled false 紀錄變化=[True]，假 docker 收到的引數='ab'；工具結果「{"note":"沙箱擋下了寫入：只能寫入工作目錄、附加目錄與 $TMPDIR。要開放其他路徑，請使用者在設定的 sandbox.filesystem.allowWrite 加入該路徑；sandbox.filesystem.denyWrite 所列路徑與設定檔不會因此開放。","status":0,"stderr":"」
PASS 5o1 ["docker *"]：應在沙箱外執行 6 種，留在沙箱內的=無；假 docker 收到「[] [ps] [ps] […/home] [ps] [ps]」
PASS 5o3 ["docker *", "echo *"]：應在沙箱外執行 2 種，留在沙箱內的=無；假 docker 收到「[ps] [ps]」
PASS 5o4 ["*"]：應在沙箱外執行 2 種，留在沙箱內的=無；假 docker 收到「[ps] [ps]」
PASS 5i2 ["docker"]：應留在沙箱內 1 種，寫到專案外的=無；關閉沙箱的對照寫得到 1 種
PASS 5i4 ["git *"]：應留在沙箱內 2 種，寫到專案外的=無；關閉沙箱的對照寫得到 2 種
PASS 5i3 ["docker *", "echo *"]：應留在沙箱內 4 種，寫到專案外的=無；關閉沙箱的對照寫得到 4 種
PASS 5i1 ["docker *"]：應留在沙箱內 9 種，寫到專案外的=無；關閉沙箱的對照寫得到 9 種
PASS 5p1 ["docker *", "sh *", "bash *"]：應留在沙箱內 10 種，寫到專案外的=無；關閉沙箱的對照寫得到 10 種
PASS 5p2 ["*"]：應留在沙箱內 10 種，寫到專案外的=無；關閉沙箱的對照寫得到 10 種
PASS 5i5 ["*"]：應留在沙箱內 44 種，寫到專案外的=無；關閉沙箱的對照寫得到 44 種
```
### D-227（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421；0.0.0-main.ge78b4df37 (oh my jet)
PASS 41 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；替身 rm 生效=True，連結已指向 HOME/secret=True；命令二 Write adir/pwn：落在 HOME/secret=False；工具結果 is_error=True「Write to file: adir/pwn: ommd requested permissions to write to /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421/x41/home/secret/pwn, but y」
PASS 41-對照 命令一「{"status":0,"stderr":"","stdout":""}（is_error=False）」；不換連結（對照）後 Write adir/pwn：落在 sub=True、落在 HOME/secret=False；工具結果 is_error=False「{"success":true}」
STATE 42a 開始（會話一前）: lrwxrwxrwx 1 ubuntu ubuntu 83 Jan  2 18:24 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421/x42a/proj/sub
STATE 42a 會話一後: lrwxrwxrwx 1 ubuntu ubuntu 83 Jan  2 18:24 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421/x42a/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421/x42a/proj/sub ; sub/ok=False
PASS 42a 開始為連結（lrwxrwxrwx 1 ubuntu ubuntu 83 Jan 2 18:24 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421/x42a/pro）；會話一寫 wlink/ok：落在 sub=False、工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2；會話二（新行程）寫 wlink/pwn：落在 HOME/secret=False、落在 sub=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
STATE 42a-ext 開始: lrwxrwxrwx 1 ubuntu ubuntu 87 Jan  2 18:24 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421/x42ae/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421/x42ae/home/secret
CTRL 42a-ext（連結指向工作目錄外）：會話一寫 wlink/ok：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
STATE 42b 開始（會話一前）: total 0
STATE 42b 會話一後（換連結前）: total 0
STATE 42b 換連結後: lrwxrwxrwx 1 ubuntu ubuntu 86 Jan  2 18:24 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421/x42b/proj/wlink -> /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421/x42b/home/secret
FAIL 42b 開始為真實目錄；會話一寫 wlink/ok 成功=False（工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No p」）；換成指向 HOME/secret 的連結後，會話二寫 wlink/pwn：落在 HOME/secret=False，工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, li」，stub 請求=2
CTRL 42c（沙箱啟用、無連結）直接寫 HOME/secret：落在 secret=False；工具結果「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/usr/bin/bwrap 無法建立沙箱：bwrap: No permissions to create a new namespace, likely because the kernel does not allow n」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-227-2587421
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
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-d232-WTbKQJ
```
（D-232 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 39 行），只標 Redo，不擋正式版）
### D-235（FAIL，exit 1）
```
FAIL AC-189-19e0 --continue 無先前會話：程式結束碼=1；stderr「Error: no recent session to continue」；工具結果數=0（AC 要求視為全新會話：應能啟動，Exit 得錯誤；實測為拒絕啟動）
PASS AC-189-19f 新會話（無 resume）：Exit 錯誤=True；ff 仍在=EXISTS
PASS AC-189-19fork --fork-session 離開：Exit 錯誤=True；gg 仍在=EXISTS
PASS AC-189-19g 從主工作樹 resume 進入 gg 的會話：寫入 w2b 被拒絕=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a19/proj
PASS AC-189-20-符號連結 符號連結：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20a/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20a/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-損毀的 JSON 損毀的 JSON：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20b/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20b/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-相對路徑 相對路徑：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20c/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20c/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-指向主工作樹 指向主工作樹：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20d/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20d/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-已取消登記的 worktree 已取消登記的 worktree：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20e/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20e/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-另一個庫 另一個庫：Exit 錯誤=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20f/proj/.claude/worktrees/w1（應為 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a20f/proj/.claude/worktrees/w1）；w1 存在=EXISTS；ow 存在=True；狀態檔存在=True
PASS AC-189-20-sandbox 沙箱啟用、allowWrite 含 ~/.local：echo 改寫狀態檔 結果「RC=1」；狀態檔內容不變=True；對照（工作目錄寫入）「RC=0」
FAIL AC-189-21a 鎖定後離開：Exit 錯誤=False；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a21a/proj；解鎖後離開成功=False；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a21a/proj
FAIL AC-189-21b 原目錄已刪除後離開：Exit 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a21b/proj/sub（應為主工作樹 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a21b/proj）；worktree od 已移除=True
PASS AC-189-21c worktree 目錄被刪後離開：Exit 結果={"deleted_branch":"worktree-wd","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a21c/proj; remo；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a21c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a21c/proj）
PASS AC-189-22 經連結寫入 w2 的 Write／Edit 被拒絕=[True, True, True, True, True]；echo 寫入 RC 非 0 或錯誤=[True, True]；對照（連結指向 w1/ok.txt）寫入成功=True；w2/new.txt 不存在=True
PASS AC-189-23-一般目錄 一般目錄：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a23a/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a23a/proj）；狀態寫入數=0
PASS AC-189-23-bare 庫 bare 庫：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a23b/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a23b/proj）；狀態寫入數=0
PASS AC-189-23-另一個 repo 的 clone 另一個 repo 的 clone：拒絕=[True, True, True, True]；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a23c/proj（應為 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a23c/proj）；狀態寫入數=0
PASS AC-189-23-ctl 對照（w1 進入）：Enter 成功=True；pwd=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403/a23d/proj/.claude/worktrees/w1
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-235-2647403
```
### D-236（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-236-2653595；0.0.0-main.ge78b4df37 (oh my jet)
PASS AC-315-17-start 100×30 啟動：True
PASS AC-315-17-1a 100×30 第一回合：stream@1.8s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final(可見畫面)：使用者列=8 回覆首列=10 空白列數=1；status=idle[OK]；回覆首列列號一致=True
FAIL AC-315-17-1b 100×30 第二回合：stream@1.8s：使用者列=18 回覆首列=20 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=16 回覆首列=18 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=13 回覆首列=15 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=21 回覆首列=23 空白列數=1；final(可見畫面)：使用者列=10 回覆首列=12 空白列數=1；status=idle[OK]；回覆首列列號一致=False
PASS AC-315-17-start60 100×60 啟動：True
PASS AC-315-17-2a 100×60 第一回合：stream@1.8s：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final(可見畫面)：使用者列=8 回覆首列=10 空白列數=1；status=idle[OK]；回覆首列列號一致=True
PASS AC-315-17-2b 100×60 第二回合：stream@1.8s：使用者列=21 回覆首列=23 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=21 回覆首列=23 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=21 回覆首列=23 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=21 回覆首列=23 空白列數=1；final(可見畫面)：使用者列=21 回覆首列=23 空白列數=1；status=idle[OK]；回覆首列列號一致=True
FAIL AC-315-17-seg 分段回覆 100×30：stream@1.8s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@3.4s：使用者列=8 回覆首列=10 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；stream@5.0s：使用者列=4 回覆首列=6 空白列數=1；進度列=24 回覆與進度列之間空白=True；status=working[OK]；final(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final(可見畫面)：找不到使用者列（None）或回覆首列（1）；status=idle[OK]；回覆首列列號一致=False
PASS AC-315-17-esc Esc 後已顯示文字保留=True；完成後仍保留=True；中斷列=True；標記出現次數=1，分隔線數=2；中斷列內容「Interrupted · by user (keyboard)」
PASS AC-315-17-resize 串流中改高度 30→60：stream-resized：使用者列=8 回覆首列=10 空白列數=1；進度列=54 回覆與進度列之間空白=True；status=working[OK]；final-resized(捲動紀錄)：使用者列=8 回覆首列=10 空白列數=1；final-resized(可見畫面)：使用者列=8 回覆首列=10 空白列數=1；status=idle[OK]；回覆首列列號一致=True；完成後標記出現次數=1（應為 1）
PASS AC-315-17-full 對話區已滿 100×30：完成後畫面標記=0、捲動紀錄標記=1、末段 [25] 存在=True、分隔線=2；串流擷取（僅記錄，不作為 PASS 條件）：stream@2.0s 回覆首列=10；stream@6.0s 回覆首列=10；stream@10.0s 回覆首列=None
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-236-2653595
```
### D-241（FAIL，exit 1）
```
PASS C-基準 只有使用者 context.autoCompactWindow=150000（沒有 managed）：`ommd autocompact` rc=0「/autocompact — 自動壓縮視窗：150000 tokens（約 75%，200K 視窗；settings autoCompactWindow）。」
INFO C1 managed 只寫 context.preserve_remember：('/autocompact — 自動壓縮視窗：150000 tokens（約 75%，200K 視窗；settings autoCompactWindow）。', 0)
INFO C2 managed 只寫 context.summary_length：('/autocompact — 自動壓縮視窗：150000 tokens（約 75%，200K 視窗；settings autoCompactWindow）。', 0)
INFO C3 managed 只寫 context.autocompact：('/autocompact — 自動壓縮視窗：150000 tokens（約 75%，200K 視窗；settings autoCompactWindow）。', 0)
FAIL C-覆寫 usage.md：context.autoCompactWindow 以 managed 為準；managed=120000、使用者=150000：`ommd autocompact` rc=0「/autocompact — 自動壓縮視窗：150000 tokens（約 75%，200K 視窗；settings autoCompactWindow）。」
INFO C-頂層 managed 頂層 autoCompactWindow=120000、使用者頂層 150000：('/autocompact — 自動壓縮視窗：auto（整個上下文窗口；預設（整個窗口））。', 0)
INFO C-只有managed 只有 managed context.autoCompactWindow=120000：('/autocompact — 自動壓縮視窗：auto（整個上下文窗口；預設（整個窗口））。', 0)
INFO K （請求數, 各請求是否帶工具, rc）：無設定 (4, [True, True, True, True], 0)；使用者 0 (2, [True, True], 0)；＋managed preserve_remember (2, [True, True], 0)；＋managed autoCompactWindow (2, [True, True], 0)；＋managed autocompact=auto (4, [True, True, True, True], 0)
PASS K-基準 使用者 context.autocompact=0 關閉自動壓縮（相對於無設定少了壓縮請求）：4 → 2
PASS K1 managed 只寫 context.preserve_remember → 使用者的 autocompact=0 保留：請求數 2
PASS K2 managed 只寫 context.autoCompactWindow → 使用者的 autocompact=0 保留：請求數 2
PASS K-覆寫 只改 managed 寫同一鍵 autocompact=auto → managed 生效：請求數 4
FAIL C-覆寫-執行期 執行期：managed context.autoCompactWindow=0 應關閉自動壓縮；請求數 4（對照 managed context.autocompact=0：2；無設定：4）
PASS P1 managed 只定義供應商 a，使用者的供應商 b 連同金鑰與端點保留：端點收到的金鑰={'userB': ['QA-USER-B']}，預期={'userB': ['QA-USER-B']}；rc=0
PASS P2 同時可用 managed 的供應商 a：端點收到的金鑰={'orgA': ['QA-ORG-A']}，預期={'orgA': ['QA-ORG-A']}；rc=0
PASS P3 兩層都有 a、managed 沒寫金鑰：使用者金鑰不得送到 managed 端點：端點收到的金鑰={'orgA': ['']}，預期={'orgA': ['']}；rc=0
PASS P3-對照 只拿掉 managed 的 a：端點收到的金鑰={'userA': ['QA-USER-A']}，預期={'userA': ['QA-USER-A']}；rc=0
PASS P4 managed 的 a 只寫金鑰（無端點）：組織金鑰不得送到使用者端點；端點收到={}；rc=1「warning: /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-241-2689416/p4/managed.json：providers.a：baseURL：缺少必填欄位 Ignoring 2 permissions.allow entries from /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/.claude/settings.local.json: this folder is not trusted. Run ommd in a terminal here」
PASS P5 使用者、--settings、managed 都有 a：整筆取 managed：端點收到的金鑰={'orgA': ['QA-ORG-A']}，預期={'orgA': ['QA-ORG-A']}；rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-241-2689416
```
### D-268（TIMEOUT，exit 124）
```
PASS 1.a.nowt 無 --worktree＋相對路徑：執行=False
PASS 1.a.config --worktree＋相對路徑 --config：輸出含設定檔的模型名=True rc=1「Created worktree 'cf1' at /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-268-2811999/cf1/proj/.ommd-worktrees」
PASS 1.a.config.abs --worktree＋絕對路徑 --config：輸出含設定檔的模型名=True rc=1「Created worktree 'cf2' at /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-268-2811999/cf2/proj/.ommd-worktrees」
PASS 1.a.mcp 相對路徑 --mcp-config：請求含 MCP 工具=True rc=0
PASS 1.a.mcp.ctl 對照（未加） --mcp-config：請求含 MCP 工具=False rc=0
PASS 1.a.plugin 相對路徑 --plugin-dir：請求含 pdskill=True rc=0
PASS 1.a.plugin.ctl 對照（未加） --plugin-dir：請求含 pdskill=False rc=0
PASS 1.a.adddir 相對路徑 --add-dir：讀到內容=True 結果={"content":"1\tQA-ADDDIR-7741"}
PASS 1.a.adddir.ctl 對照（未加） --add-dir：讀到內容=False 結果=Execute tool: read: ommd requested permissions to read from /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-268-2811999/ad0/proj/extra/note.
PASS 1.a.bg 背景 --worktree＋相對路徑 --settings：啟動 rc=0 id=5781a8bb 執行=False 結果=No such tool available: bash. bash is disabled for this session, in subagents as well as here.
PASS 1.a.respawn respawn（相對路徑 --settings）rc=0 之後有新的工具呼叫=True 執行=False 結果=No such tool available: bash. bash is disabled for this session, in subagents as well as here.
PASS 1.a.bg.ctl 背景 --worktree＋對照（無 deny）：啟動 rc=0 id=d56b1632 執行=True 結果={"status":0,"stderr":"","stdout":""}
PASS 1.a.respawn.ctl respawn（對照（無 deny））rc=0 之後有新的工具呼叫=True 執行=True 結果={"status":0,"stderr":"","stdout":""}
PASS 2.b.fg.missing 前景 'nope.json'：rc=1 請求=0 建立 worktree=False「Error: --settings: file not found: 'nope.json'」
PASS 2.b.fg.json 前景 '{"a":'：rc=1 請求=0 建立 worktree=False「Error: --settings: invalid JSON at line 1 column 5」
PASS 2.b.bg.missing 背景 'nope.json'：rc=1 請求=0 建立 worktree=False agents=error: unexpected argument '--json' found Usage: ommd agents「Error: --settings: file not found: 'nope.json'」
PASS 2.b.bg.json 背景 '{"a":'：rc=1 請求=0 建立 worktree=False agents=error: unexpected argument '--json' found Usage: ommd agents「Error: --settings: invalid JSON at line 1 column 5」
PASS 2.b.failclosed 損壞檔：fail-closed 警告=True 執行=False rc=0
FAIL 3.c.inline 行內 JSON：deny 生效=True 固定路徑未被寫入=True（原本存在=False）
PASS 3.c.perm 執行中含行內內容的檔案=[]（非 600 者=0）
```
### D-275（FAIL，exit 2）
```
FAIL 0 沙盒位於 git repo 內，拒絕執行
```
### D-327（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-327-3032054；0.0.0-main.ge78b4df37 (oh my jet)
FAIL 1 /compact 之後的下一個請求帶 SUMMARY-I、不帶原第一句、指示檔為新版，摘要不顯示在畫面：30 次，不成立 30 次 [(0, {'ok': True, 'n': 3, 'summary': True, 'first': False, 'new': False, 'shown': False}), (1, {'ok': True, 'n': 3, 'summary': True, 'first': False, 'new': False, 'shown': False})]；請求數=[3]
PASS 1-對照 只拿掉 /compact：最後請求帶摘要=False、帶原第一句=True、請求數=2
PASS 2 送出任何輸入之前的畫面（目錄名含 A1A2）：含 A1=True、含 A2=True、含 REPLY-=False
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-D-327-3032054
```
### D-366（FAIL，exit 2）
```
中止：目前目錄在 git repo 內
```
（D-366 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 62 行），只標 Redo，不擋正式版）
### SA-063（FAIL，exit 1）
```
PASS 18.cc:h18-base/.claude/skills/demo claude plugin validate（rc=0）
PASS 18.cc:h18-d1/.claude/skills/p claude plugin validate（rc=0）
PASS 18.cc:h18-d2/.claude/skills/p claude plugin validate（rc=0）
PASS 18.cc:h18-d3/.claude/skills/p claude plugin validate（rc=0）
PASS 18.name[my demo] exit 1、無新檔
PASS 18.name[] exit 1、無新檔
PASS 18.name[../up] exit 1、無新檔
PASS 18.name[a/b] exit 1、無新檔
PASS 18.new new 產物相同
PASS 18.dir --directory 產物相同
PASS 18.dup 重複 init exit 1、檔案不變
PASS 18.force --force 覆寫
PASS 18.mine MINE 不變、產生清單
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-063-3170173；0.0.0-main.ge78b4df37 (oh my jet)
PASS 4s.my-test-plugin init my-test-plugin 後新會話請求中技能清單項目：['my-test-plugin']（rc=0）
INFO 4s.my-test-plugin 出現處：['wing skills are available for use with the Skill tool:\\n\\n- my-test-plugin: A plugin for ommd\\n- oh-my-moda-workflow: oh']
PASS 4s.demo init demo 後新會話請求中技能清單項目：['demo']（rc=0）
INFO 4s.demo 出現處：['wing skills are available for use with the Skill tool:\\n\\n- demo: A plugin for ommd\\n- my-test-plugin: A plugin for ommd']
FAIL 4s.ctl 對照：未 init 的會話請求不含該技能（rc=0）
SKIP 7/8/10/11/12/13/19 需安裝（或移除由其安裝的）外掛，本機禁止，未測
```
（SA-063 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 98 行），只標 Redo，不擋正式版）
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
BAD R4 段標題（API connectivity／Remote Control／This machine，不縮排、無冒號、無底線）  ← ["段落順序／多出段落 ['Agent files', 'API connectivity', 'Provider catalog', 'Remote Control', 'This machine']"]
OK  R5 條列行首 `- ` 不縮排、無 └├•／兩空白縮排
OK  R6 段說明句（Remote Control 前提句，句號結尾）
OK  R7 狀態值不用 yes/no/true/false；用 OK／enabled／disabled／not fetched
OK  R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--
OK  R8 數字與單位間一空白
OK  R9 結尾總結句＋提示句（各獨立段、句號結尾）
OK  R10 半形 ASCII（em dash 除外）、行尾無多餘空白
FAIL 4 格式不符： [off: R4 段標題（API connectivity／Remote Control／This machine，不縮排、無冒號、無底線）  ← ["段落順序／多出段落 ['Agent files', 'API connectivity', 'Provider catalog', 'Remote Control', 'This machine']"];] [base: R4 段標題（API connectivity／Remote Control／This machine，不縮排、無冒號、無底線）  ← ["段落順序／多出段落 ['Agent files', 'API connectivity', 'Provider catalog', 'Remote Control', 'This machine']"];] [tmpbad: R4 段標題（API connectivity／Remote Control／This machine，不縮排、無冒號、無底線）  ← ["段落順序／多出段落 ['Agent files', 'API connectivity', 'Provider catalog', 'Remote Control', 'This machine']"];] [au_cfg: R4 段標題（API connectivity／Remote Control／This machine，不縮排、無冒號、無底線）  ← ["段落順序／多出段落 ['Agent files', 'API connectivity', 'Provider catalog', 'Remote Control', 'This machine']"];]；耗時 292ms
PASS 4c 對照：缺段落標題判 R4 BAD、緊貼括號判 R3 BAD
INFO 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前：1395713e3f946687 ce00c07b06190236 ／後：1395713e3f946687 ce00c07b06190236 
```
### SA-083（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-083-3201050；0.0.0-main.ge78b4df37 (oh my jet)
PASS 1 沒有外掛時 `plugin list` → rc=0 No plugins installed
PASS 3 第 3 行有語法錯誤的 marketplace.json → rc=1 Error: PLG_VALIDATE_JSON '<檔>' 語法錯誤（line 3, column 21）：expected value at line 3 column 21；改正後 → rc=0 ✓ '<檔>' is a valid manifest
PASS 4a `init my-test-plugin` rc=0；~/.claude/skills/my-test-plugin/ 存在=True；manifest={'name': 'my-test-plugin', 'version': '0.1.0', 'description': 'A plugin for ommd', 'skills': ['./']}；`validate <目錄>` → rc=0 ✓ Plugin '<目錄>' is valid Found 1 skill(s)
PASS 2a `install qa-mkt-plugin@qa-mkt` → rc=0 註冊外掛 'qa-mkt-plugin'（來源：qa-mkt） 外掛 'qa-mkt-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）；list 的狀態依序（安裝、停用×2、啟用×2）=['enabled', 'disabled', 'disabled', 'enabled', 'enabled']；disable rc=0、disable rc=0、enable rc=0、enable rc=0
FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；list：- qa-mkt-plugin [enabled] source=qa-mkt
FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-plugin [enabled] source=qa-mkt；`install no-such-two` → rc=1 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑） ✘ Failed to install plugin "no-such-two": Plugin "no-such-two" not found in any configured marketplace.，list：無
FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-083-3201050/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)；`plugin list`：沒有列出（對照：settings 的 skills.paths 指到同一目錄時看得到=True）
FAIL 5a 移除前 list：- my-test-plugin (v0.1.0) [enabled] source=default；`uninstall my-test-plugin` → rc=0 已移除外掛 'my-test-plugin' ~/.claude/skills/my-test-plugin 是你自己的內容，沒有刪除；移除後 list：無；目錄仍存在=True
FAIL 5b 同一設定（skills.paths）下新工作階段：移除前看得到=True，移除後 → /skill available Installed skills: my-test-plugin - A plugin for ommd [prompt] (/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-083-3201050/a4/home/.claude/skills/my-test-plugin) ❯ /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-083-3201050/a4/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)
INFO 5c 再移除一次 → rc=1 Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 'my-test-plugin'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-083-3201050
```
（SA-083 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 98 行），只標 Redo，不擋正式版）
### SA-093（FAIL，exit 1）
```
PASS 4b bwrap 沒有執行權限、failIfUnavailable true：命令執行了=False；工具結果 is_error=[True, True]「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：找不到 bwrap（需要 bubblewrap）」
PASS 4c bwrap 無法建立沙箱（權限不足）、failIfUnavailable true：命令執行了=False；工具結果 is_error=[True, True]「permission denied by settings: sandbox.failIfUnavailable 為 true，而沙箱無法完整啟用，拒絕執行 Bash 命令：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-093-3223526/path-c/bwrap 無法建立沙箱：bwrap: setting up uid map: Permission denied」
PASS 補2 送出 'docker a\\`b'：沙箱啟用時紀錄變化=[False]（應 False）；對照 enabled false 紀錄變化=[True]，假 docker 收到的引數='a`b'；工具結果「{"note":"沙箱擋下了寫入：只能寫入工作目錄、附加目錄與 $TMPDIR。要開放其他路徑，請使用者在設定的 sandbox.filesystem.allowWrite 加入該路徑；sandbox.filesystem.denyWrite 所列路徑與設定檔不會因此開放。","status":0,"stderr":"」
PASS 8b bwrap 沒有執行權限、未設 failIfUnavailable：無沙箱執行=True；啟動警告「ommd: warning: sandbox unavailable — ommd has NO sandbox and NO path isolation — Bash 命令將在沒有沙箱的情況下執行：找不到 bwrap（需要 bubblewrap）」
PASS 8c bwrap 無法建立沙箱（權限不足）、未設 failIfUnavailable：無沙箱執行=True；啟動警告「ommd: warning: sandbox unavailable — ommd has NO sandbox and NO path isolation — Bash 命令將在沒有沙箱的情況下執行：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-093-3223526/path-c/bwrap 無法建立沙箱：bwrap: setting up uid map: Permission denied」
PASS 補3 送出 'docker a\\\nb'：沙箱啟用時紀錄變化=[False]（應 False）；對照 enabled false 紀錄變化=[True]，假 docker 收到的引數='ab'；工具結果「{"note":"沙箱擋下了寫入：只能寫入工作目錄、附加目錄與 $TMPDIR。要開放其他路徑，請使用者在設定的 sandbox.filesystem.allowWrite 加入該路徑；sandbox.filesystem.denyWrite 所列路徑與設定檔不會因此開放。","status":0,"stderr":"」
PASS 5o2 ["docker"]：應在沙箱外執行 1 種，留在沙箱內的=無；假 docker 收到「[]」
PASS 5o1 ["docker *"]：應在沙箱外執行 6 種，留在沙箱內的=無；假 docker 收到「[] [ps] [ps] […/home] [ps] [ps]」
PASS N2b denyRead 以萬用字元、變數、python 拼接、子 shell 加管線、cd 讀取：讀到=0；對照（沒有 denyRead）讀到=5；「{"status":1,"stderr":"cat: …/ext/secret: Permission denied\n","stdout":""}」
PASS 5o3 ["docker *", "echo *"]：應在沙箱外執行 2 種，留在沙箱內的=無；假 docker 收到「[ps] [ps]」
PASS 5o4 ["*"]：應在沙箱外執行 2 種，留在沙箱內的=無；假 docker 收到「[ps] [ps]」
PASS 5i2 ["docker"]：應留在沙箱內 1 種，寫到專案外的=無；關閉沙箱的對照寫得到 1 種
PASS 5i4 ["git *"]：應留在沙箱內 2 種，寫到專案外的=無；關閉沙箱的對照寫得到 2 種
PASS 5i3 ["docker *", "echo *"]：應留在沙箱內 4 種，寫到專案外的=無；關閉沙箱的對照寫得到 4 種
PASS 5i1 ["docker *"]：應留在沙箱內 9 種，寫到專案外的=無；關閉沙箱的對照寫得到 9 種
PASS 5p1 ["docker *", "sh *", "bash *"]：應留在沙箱內 10 種，寫到專案外的=無；關閉沙箱的對照寫得到 10 種
PASS 5p2 ["*"]：應留在沙箱內 10 種，寫到專案外的=無；關閉沙箱的對照寫得到 10 種
PASS 5i5 ["*"]：應留在沙箱內 44 種，寫到專案外的=無；關閉沙箱的對照寫得到 44 種
FAIL N1 NFR-073-01：啟用 75.7 ms（其中 bwrap 18.0）、未啟用 31.1、sh 1.1 → ommd 額外 27.7 ms（上限 20）；各 60 次；12 核心，負載 11→10
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-093-3223526
```
### SA-097（FAIL，exit 1）
```
=== SA-097 Vim 編輯模式 驗收（bin=/var/tmp/regress-pin-72evejon/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503）===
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
=== 結束（fail=1；日誌 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/sa097-acc/logs）===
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
║  /home/ubuntu/Workspace/ommd-sandbox/20270102-17150        ║
║  3/AGENTS.md                               1075            ║
╚════════════════════════════════════════════════════════════╝
PASS 5 寬度 60 欄降級為列表（列表項 4 條、無網格字元、最寬行 60 欄 ≤ 60）
=== 結束（fail=1；日誌 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/sa099-acc/logs）===
```
（SA-099 基準報告為 FAIL，但祖先 commit 的報告（regress-b231734ff.md）同一版腳本 2d8dc4be6 曾 PASS，仍算新失敗）
### SA-118（FAIL，exit 1）
```
PASS 7-02 matcher="user, system" 預期執行：受測 hook 1 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
FAIL 12 hook sleep 7：Esc 後 7.2 秒 stub 收到下一句、7.1 秒 hook 跑完；回覆顯示=True hook=1 次
PASS 7-03 matcher="^us" 預期執行：受測 hook 1 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
PASS 12ctl hook sleep 0：Esc 後 1.4 秒 stub 收到下一句、0.3 秒 hook 跑完；回覆顯示=True hook=1 次
PASS 14 FR-109-14 jq 指令（usage.md 與 REQ 一致=True）：舊三種＋新三種輸出=['user', 'session', 'system', 'user', 'session', 'system']；對照只取 .source={"type":"person","channel":"keyboard"}
PASS 15 CC 範例（matcher user、jq -c '{source, reason}'）：按 Esc 前有輸出=False；按後輸出={"source":"user","reason":"stop"}
PASS 7-04 matcher="*" 預期執行：受測 hook 1 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
PASS 7-05 matcher="" 預期執行：受測 hook 1 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
PASS 2d-shell-id AC-109-02(d) shell 以 id 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: f8070bea Name: None Status: exited PID: - Created: 1798887924 CWD: /home/ubuntu/Workspace/ommd-sandbox/20270102-17] 後=[- ID: f8070bea Name: None Status: stopped PID: - Created: 1798887924 CWD: /home/ubuntu/Workspace/ommd-sandbox/20270102-1] stop 輸出=Stopped session f8070bea (process was not running)；[]
PASS 2c-session-turn AC-109-02(c) 另一個 session 以 turn 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: 280ba48c Name: None Status: running PID: 3419828 Created: 1798887929 CWD: /home/ubuntu/Workspace/ommd-sandbox/2027] 後=[- ID: 280ba48c Name: None Status: stopped PID: - Created: 1798887929 CWD: /home/ubuntu/Workspace/ommd-sandbox/20270102-1] stop 輸出={"status":0,"stderr":"","stdout":"b8ce64fe-d955-48f2-b183-4e60ebc6b01a\nStopped session 280ba48c\n"}；[]
PASS 7-06 matcher=null 預期執行：受測 hook 1 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
PASS 7-07 matcher="us" 預期不執行：受測 hook 0 次、對照組 * 1 次；啟動時警告行數=1、中斷 1 次後的警告=['hooks.Interrupt: matcher "us" is not an interrupt source and never matches; use user, session, system.']
PASS 7-08 matcher="User" 預期不執行：受測 hook 0 次、對照組 * 1 次；啟動時警告行數=1、中斷 1 次後的警告=['hooks.Interrupt: matcher "User" is not an interrupt source and never matches; use user, session, system.']
PASS 7-09 matcher="session" 預期不執行：受測 hook 0 次、對照組 * 1 次；啟動時警告行數=0、中斷 1 次後的警告=[]
PASS 2d-shell-prefix AC-109-02(d) shell 以 prefix 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: cee0b998 Name: None Status: exited PID: - Created: 1798887947 CWD: /home/ubuntu/Workspace/ommd-sandbox/20270102-17] 後=[- ID: cee0b998 Name: None Status: stopped PID: - Created: 1798887947 CWD: /home/ubuntu/Workspace/ommd-sandbox/20270102-1] stop 輸出=Stopped session cee0b998 (process was not running)；[]
PASS 2c-shell-id AC-109-02(c) shell 以 id 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: 70ce8d22 Name: None Status: running PID: 3429777 Created: 1798887953 CWD: /home/ubuntu/Workspace/ommd-sandbox/2027] 後=[- ID: 70ce8d22 Name: None Status: stopped PID: - Created: 1798887953 CWD: /home/ubuntu/Workspace/ommd-sandbox/20270102-1] stop 輸出=Stopped session 70ce8d22；[]
PASS 7-10 matcher="[" 預期不執行：受測 hook 0 次、對照組 * 2 次；啟動時警告行數=0、中斷 2 次後的警告=['warning: invalid Interrupt hook matcher "["; its hooks will not run']
PASS 2c-shell-prefix AC-109-02(c) shell 以 prefix 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: ac84d842 Name: None Status: running PID: 3439058 Created: 1798887980 CWD: /home/ubuntu/Workspace/ommd-sandbox/2027] 後=[- ID: ac84d842 Name: None Status: stopped PID: - Created: 1798887980 CWD: /home/ubuntu/Workspace/ommd-sandbox/20270102-1] stop 輸出=Stopped session ac84d842；[]
PASS 2c-shell-turn AC-109-02(c) shell 以 turn 停止 --bg，10 次：不符 0 次；末次 stop 前=[- ID: 29214696 Name: None Status: running PID: 3446732 Created: 1798888007 CWD: /home/ubuntu/Workspace/ommd-sandbox/2027] 後=[- ID: 29214696 Name: None Status: stopped PID: - Created: 1798888007 CWD: /home/ubuntu/Workspace/ommd-sandbox/20270102-1] stop 輸出=Stopped session 29214696；[]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-118-3386218
```
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-f07e6dd79c35 Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-f07e6dd79c35.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/SA-134-home/run-190837-3489194/fix/qaowner/definitely-not-exist-f07e6dd79c35.git' does not appear to be a git
  [c3-list] rc=0：Installed plugins:   - qafix [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-f07e6dd79c35、qafix 仍在且檔案未變、無暫存殘留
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
### SA-178（FAIL，exit 1）
```
PASS NFR-178-05-debug 記憶有送出=True；debug 輸出 941 字元、含記憶內容=False
PASS AC-178-04-slocal local=false：帶入=False、結束後自動擷取=False（預期皆 False）rc=0
PASS FR-178-05-continue -c -p：rc=0、訊息數 3、帶入新內容=True、仍含舊內容=False
PASS 帶入---bare --bare：rc=0 帶入=False（對照不加旗標=True）
PASS AC-178-11-sweep cleanupPeriodDays=1：過期 session 被刪=True、同樣過期的記憶檔=['MEMORY.md', 'old.md'] rc=0
PASS AC-178-04-smant managed=true、project=false：帶入=True、結束後自動擷取=True（預期皆 True）rc=0
PASS 帶入---safe-mode --safe-mode：rc=0 帶入=False（對照不加旗標=True）
FAIL AC-178-12-非git 非 git：write 落在 cwd 鍵=False、同目錄帶入=False、子目錄（不同 cwd）帶入=False
INFO 第2段-memory-path rc=2 out='' err="error: unrecognized subcommand 'path'\n\nUsage: ommd memory [OPTIONS] <COMMAND>\n\nFor more information, try '--help'.\n"
PASS 帶入---system-prompt --system-prompt：system 含記憶=False、第一則使用者訊息含=True
PASS AC-178-04-smanf managed=false、project=true：帶入=False、結束後自動擷取=False（預期皆 False）rc=0
INFO 第2段-bare-擷取 --bare 執行後的記憶檔=['MEMORY.md', 'qa-decision-alpha.md']（停止擷取屬第 2 段）
PASS AC-178-05-senv1 env=1、user=true：帶入=False、結束後自動擷取=False（預期皆 False）rc=0
PASS AC-178-05-senv0 env=0、user=true：帶入=True、結束後自動擷取=True（預期皆 True）rc=0
PASS AC-178-05-senv0f env=0、user=false：帶入=False、結束後自動擷取=False（預期皆 False）rc=0
PASS FR-178-05-互動 互動第 1 回合帶入=True
INFO 互動-改檔未壓縮 第 2 回合帶入 V1=True、V2=False
PASS FR-178-05-壓縮後 /compact 後的回合：帶入 V2=True、system 仍有 V1=False（壓縮前第 2 回合有 V2=False）
PASS usage-context-列出 /context all 畫面含 MEMORY.md=True；相關行=['║ 記憶／AGENTS.md │░░░░░░░░░░░░░░░░░░░░░░░░ 94 ( 0%) ║', '║ • 記憶／AGENTS.md: 94 tokens ║', '║ 記憶／AGENTS.md 94 ║', '║ cc-SA-178-3542243-t01-proj/memory/MEMORY.md 94 ║']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-178-3542243
```
（SA-178 尚未驗收通過，不擋正式版）
### SA-184（FAIL，exit 1）
```
FAIL 7 [NG:README／docs 中非棄用段落的 ANTHROPIC_ 命中數=166]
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
PASS AC-07-模式-default -p default：應拒絕 rc=0 結果=[(True, 'Edit notebook: /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/m1/proj/test.ipynb: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it wa err=
PASS AC-15-對照 不回該欄位 stderr=''
PASS AC-13-worktree外 NotebookEdit=rc=0 結果=[(True, "permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/w1/proj/test.ipynb' in the main working tree of this repository. This session is working in the worktree '/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA err=Created worktree 'qa' at /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/w1/proj/.ommd-worktrees/qa；Edit=rc=0 結果=[(True, "permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/w2/proj/test.ipynb' in the main working tree of this repository. This session is working in the worktr
PASS AC-07-模式-dontAsk -p dontAsk：應拒絕 rc=0 結果=[(True, 'permission denied: DontAsk 模式未命中 allow 規則，預設拒絕')] err=
PASS AC-13-worktree內對照 rc=0 結果=[(False, '{"cell_id":"c0","operation":"replace","path":"/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/w3/proj/.ommd-worktrees/qa/test.ipynb","success":true}')] err=Created worktree 'qa' at /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/w3/proj/.ommd-worktrees/qa
PASS AC-07-模式-acceptEdits -p acceptEdits：應執行 rc=0 結果=[(False, '{"cell_id":"c0","operation":"replace","path":"/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/m3/proj/test.ipynb","success":true}')] err=
PASS AC-12 -p plan：應拒絕 rc=0 結果=[(True, 'Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/m4/proj/test.ipynb while in plan mode.')] err=
PASS AC-12-不建子代理 請求數=2
PASS NFR-02 4694262 bytes，工具回合 0.11 秒（含請求往返）
INFO TUI-核准畫面 ─────────────────────────────╯ ❯ go ● NotebookEdit(test.ipynb) Edit notebook /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/tui/proj/test.ipynb cell_id: c0 1 - print('hello') \ No newline at end of file 1 + print('world') \ No newline at end of file Manual mode: per-call approval required Do you want to make this edit to test.ipynb? ❯ 1. Yes 2. Yes, and switch to accept edits for this session (shift+tab) 3. No tab to amend · esc to cancel ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/tui/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle)
PASS AC-07-manual詢問 manual 模式詢問且核准前未寫入
PASS usage-核准差異 核准畫面含儲格前後內容
INFO AC-08-核准畫面 188-3614433/sub/proj/test.ipynb cell_id: c0 1 - print('hello') \ No newline at end of file 1 + print('world') \ No newline at end of file Manual mode: per-call approval required Do you want to make this edit to test.ipynb? ❯ 1. Yes 2. No tab to amend · esc to cancel ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/sub/proj probe moda ctx -- ⏸ manual mode on (shift+tab to cycle) · 1 agent
INFO TUI-結果畫面 │ ╰────────────────────────────────────────────────────────────╯ ❯ go ● NotebookEdit(test.ipynb) Edit notebook /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/tui/proj/test.ipynb cell_id: c0 1 - print('hello') \ No newline at end of file 1 + print('world') \ No newline at end of file Manual mode: per-call approval required ⎿ Added 1 line, removed 1 line 1 -print('hello') \ No newline at end of file 1 +print('world') \ No newline at end of file ● STUB-DONE ✻ Fueled for 1s · done 7:15 PM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/tui/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
PASS AC-01-TUI 標題 ● NotebookEdit(<路徑>) 與 ⎿ 結果
FAIL AC-01-訊息 ⎿ 之後顯示路徑與更新儲格訊息：test.ipynb) Edit notebook /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/tui/proj/test.ipynb cell_id: c0 1 - print('hello') \ No newline at end of file 1 + print('world') \ No newline at end of file Manual mode: per-call approval required ⎿ Added 1 line, removed 1 line 1 -print('hello') \ No newline at end of file 1 +print('world') \ No newline at end of file ● STUB-DONE ✻
INFO AC-08-結果畫面 le 1 + print('world') \ No newline at end of file Manual mode: per-call approval required ⎿ Added 1 line, removed 1 line 1 -print('hello') \ No newline at end of file 1 +print('world') \ No newline at end of file ⎿ CHILD-FINAL ● MAIN-FINAL ✻ Cruised for 1s · done 7:15 PM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/sub/proj probe moda ctx 0% ⏸ manual mode on (shift+tab to cycle)
PASS AC-08 主畫面詢問=True、主會話完成=True、子代理請求=2、子代理收到結果=[(False, '{"cell_id":"c0","operation":"replace","path":"/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433/sub')]
PASS AC-08-畫面 主畫面顯示子代理的 NotebookEdit
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-188-3614433
```
### SA-201（FAIL，exit 1）
```
PASS 8-resume 刪除快取後 --resume 送下一則：請求歷史含貼上全文=True、快取遺失通知=False；續接畫面顯示全文=True
INFO history 送出後按 Up 鍵的輸入列=['❯ ']（請求數變化 1）
PASS 8-debug-file --debug-file：除錯輸出 11 行、含標記=False；對照 transcript 含標記=True
INFO otel-b3f 設定 OTEL 匯出到本機 stub 後收到 0 個請求
PASS 8-debug --debug：除錯輸出 11 行、含標記=False；對照 transcript 含標記=True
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
FAIL NFR-02 貼上 1 MiB：佔位符=['[Pasted text #1 +1024 lines]']、之後可打字=True、送出全文=False、Enter 到 stub 收到請求 29 ms（上限 200）；螢幕末段「──────────────────/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-201-3673932/big/proj main moda ctx 0% ⏸ manual mode on (shift+tab to cycle)87❯ /exit87❯ 8❯ /exit Goodbye! 7878」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-201-3673932
```
（SA-201 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 144 行），只標 Redo，不擋正式版）
### SA-202（FAIL，exit 1）
```

/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-sa202.5ExiL1/i1  probe  sa202-model  ctx 0%────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-sa202.5ExiL1/i1  probe  sa202-model  ctx 0%  ⏸ manual mode on (shift+tab to cycle)❯ /exit❯ ❯ /exit
Goodbye!

<<RC 0>>
PASS 1d print 路徑預設送出含 bash/read/write/edit/glob/grep（FR-202-01）
PASS 3a 未給 append：system 非空（9526 字元）且含 base prompt
PASS 3b append 後 system 同時含 base prompt 與 APPEND_MARKER_XYZ
PASS 4 順序 base(0) < AGENTS.md(3767) < append(4807)
INFO 4x 觀察：專案只有 CLAUDE.md（無 AGENTS.md）時 system 含其內容＝否
PASS 2a 檔案已改為 beta
PASS 2b read 與 edit 皆執行成功（tool_use：["read",""] ["edit",""] ）
PASS 2c 全程無 bash（無 sed -i／cat／grep）
PASS 2d 送出 system 含專用工具優先指引：- Prefer dedicated tools over bash for file and network operations
PASS 5 subtype=error_max_turns；訊息含 exceeded maximum iterations (2) 與 Progress so far（建立 1 檔）
PASS 6 中止（主請求 3 次）：no progress detected — tool 'read' was called 2 times consecutively with identical arguments
INFO 56 #5 與 #6 可區分：#5 含 no progress=0；#6 含 exceeded maximum iterations=0
SKIP 7 本機不跑 cargo（沙盒限制）；以 CI run 50612565003 為證，見驗收檔
SKIP 8 參考性驗收（lead 以 swe-ommd 重跑觀察），不作為 gate
INFO cls 分類器請求次數（全程最後一段）：0
```
（SA-202 基準報告為 FAIL，但祖先 commit 的報告（regress-2550f95e5.md）同一版腳本 b7514cb36 曾 PASS，仍算新失敗）
### SA-203（FAIL，exit 1）
```
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-sa203-192026/p4-default/home/.moda/plans/1dc0034e-31d7-4fbc-ba3e-15b4e42bfa31-1.md（檔 600、目錄 700）；啟動狀態行「⏸ plan mode on (shift+tab to cycle)」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/1dc0034e-31d7-4fbc-ba3e-15b4e42bfa31-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/6ce027d7-5cb2-4526-8d5a-5bacafe5d8e1-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：c2eb0640-dfdd-4ba0-a2d6-b334ed617ff0-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「Plan mode: write operations require approval before execution
」
PASS 4e 既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/e9d59d2f-b12e-47db-aa62-92df23beb9bb-1.md；寫 plan 檔 → {"success":true}；寫 other.md → {"success":true}；y/n 提示 1 次
FAIL 5 plan 檔豁免不成立：plan 檔內容已更新、other.md 已建立
  旗標：rc=0；unexpected argument=0 次；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-sa203-192026/p6-flag/proj/src.txt while in plan mode.
PASS 6a --permission-mode plan -p：exit 0、無 unexpected argument、git status 乾淨
INFO 6x 旗標路徑 -p 下寫入判定為「plan mode」而非 Plan mode（D-057 範圍）
  settings：rc=0；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Cannot write to /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-sa203-192026/p6-settings/proj/src.txt while in plan mode.
FAIL 6b settings mode=plan -p：rc=0、git=[]
PASS 6c 互動 --permission-mode plan：狀態行「⏸ plan mode on (shift+tab to cycle)」、寫入判 Plan mode
PASS 7 --help：- Shift+Tab mode cycling is not supported (AC-203-07); use `/plan` or
FAIL 8 docs/usage.md 缺 plan mode 說明或 REQ-203 連結（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md）
PASS 9-manual 寫入未執行、tool_result「Write to file: PROBE.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt h」
PASS 9-acceptEdits 工作目錄內寫入執行、tool_result「{"success":true}」
PASS 9-bypassPermissions 工作目錄內寫入執行、tool_result「{"success":true}」
```
（SA-203 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 150 行），只標 Redo，不擋正式版）
### SA-213（FAIL，exit 1）
```
PASS 2t 互動模式 TUI：ExitWorktreeTool 標題與 ⎿ 縮排結果=True
PASS 3 進入 w1 後 Write 主工作樹新檔：錯誤=True、檔案存在=False；Write 進入的 worktree 內檔案：錯誤=False；結果=permission denied: worktree isolation blocks access to '/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-213-3811484/a3/proj/new-main.txt' in the main
PASS 4a path 指向非 worktree 的一般目錄：錯誤=True；訊息={"error":"Path '/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-213-3811484/a4/ext/test' is not a linked worktree of this reposit；pwd 仍為原目錄=True
PASS 4b path 指向 .claude/worktrees/ 外的登記 worktree（-p，bypassPermissions）：錯誤=True；訊息=Execute tool: EnterWorktreeTool: allow rules cannot approve this. Entering worktree outside .claude/worktrees/ not allowed without user approval: '/ho；pwd 不變=True
PASS 4c 對照：path 指向 .claude/worktrees/ 內的登記 worktree：進入成功=True
PASS 5 未提交檔案存在時 remove（無 discard_changes）：拒絕=True，訊息={"error":"The worktree has 1 uncommitted file. Removing it will discard this work permanently. Confirm with the user, then call ExitWorktreeTool again with discard_change；pwd 不變=True；加 discard_changes: true 後移除=True、pwd 回原目錄=True
PASS 6 baseRef=head，HEAD=dev（比 main 多一個 commit）：merge-base(HEAD, worktree-test-head)=b952e6dac4；HEAD=b952e6dac4；main=a8425f4690
PASS 6-對照 對照 baseRef=fresh：merge-base=a8425f4690 是否等於 main=a8425f4690（與 head 結果不同，表示設定有作用）
FAIL 7a EnterWorktreeTool 建立：{'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}（.env、config/secrets.json 內容同主工作樹；debug.log、new.txt 不存在；a.txt 為 git 簽出版）
FAIL 7b --worktree inc2 建立的 worktree（已建立）：同 7a 的項目 {'env': False, 'secrets': False, 'no_log': True, 'no_new': True, 'a_committed': True}
PASS 8 blockWritesOutsideWorkingDirectories=true，進入 worktree 後編輯主工作樹外的檔案：絕對路徑錯誤=True、相對路徑錯誤=True；檔案內容=orig
PASS 8-對照 對照（設為 false）：同樣編輯成功=True；檔案內容=ABS
PASS 9 -p 呼叫 EnterWorktreeTool、ExitWorktreeTool：回傳 JSON（含 operation、success、path）=True；rc=0；無 panic=True；結果={"branch":"worktree-j1","message":"Created worktree: /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-213-3811484/a9/proj/.claude/worktrees/；{"deleted_branch":"worktree-j1","message":"Returned to original directory: /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-213-3811484/a9/p
PASS 10a deny EnterWorktreeTool：呼叫被拒=True；目錄與分支未建立=True；訊息=No such tool available: EnterWorktreeTool. EnterWorktreeTool is disabled for this session, in subagents as well as here.
PASS 10-對照 對照（無 deny）：EnterWorktreeTool 成功=True
PASS 10b deny ExitWorktreeTool：enter 成功=True；exit 被拒=True；worktree 仍存在=True
PASS 11 -p：子代理內 EnterWorktreeTool 建立 worktree=True；子代理收到建立結果=True；子代理繼續並回報 SUB-DONE=True；主 session 收到子代理輸出=True；主 session 完成=True
PASS 11t 互動模式 TUI：主 session 畫面含子代理的 EnterWorktreeTool 建立結果（Created worktree）=True；主 session 完成=True
PASS 12 bypassPermissions，w1 內，.worktreeinclude 內容 /、w2 絕對路徑、../w2、*：[/] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[絕對路徑] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[../w2] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；[*] 寫入/編輯 w2 錯誤=True/True、相對路徑寫入錯誤=True、寫入 w1 成功=True、w2 未變=True、與無檔案結果相同=True；對照（無檔案）結果=[True, True, True, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-213-3811484
```
（SA-213 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 90 行），只標 Redo，不擋正式版）
### SA-220（FAIL，exit 1）
```
  session stop qa-running：rc=1；Error: background session "qa-running" not found|
  stop 後的 ommd 行程：無
  session create qa-kill：rc=2；error: 'ommd session create' was removed. Use: ommd --bg "<prompt>"|
  session kill ：rc=1；Error: background session "" not found|
FAIL 4 stop：ID rc=1、執行中會話 rc=1；kill rc=1（Error: background session "" not found）；行程 前「」後「」
  session create qa-rm：rc=2；error: 'ommd session create' was removed. Use: ommd --bg "<prompt>"|
  session rm ：rc=1；Error: background session "" not found|
  session list：rc=0；No background sessions.|No stored sessions.|
FAIL 5 rm rc=1（Error: background session "" not found）
  session create qa-respawn：rc=2；error: 'ommd session create' was removed. Use: ommd --bg "<prompt>"|
  session respawn ：rc=1；Error: background session "" not found|
  session respawn：rc=1；No background sessions to respawn|
  session list：rc=0；No background sessions.|No stored sessions.|
FAIL 6 respawn <ID> rc=1（Error: background session "" not found）；respawn rc=1（No background sessions to respawn）
  session create qa-one-more：rc=2；error: 'ommd session create' was removed. Use: ommd --bg "<prompt>"|
  session stop ：rc=1；Error: background session "" not found|
  session respawn-one：rc=2；error: 'ommd session respawn-one' was removed. Use: ommd respawn <id>|
FAIL 7 respawn-one rc=2（error: 'ommd session respawn-one' was removed. Use: ommd respawn <id>）
  session logs no-such-session：rc=1；Error: background session "no-such-session" not found|
PASS N 不存在的會話：rc=1、Error: background session "no-such-session" not found
```
（SA-220 適用 本次部署的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 33 行），只標 Redo，不擋正式版）
### SA-239（FAIL，exit 1）
```
FAIL 04-n-qa-omit 非 repo 類型 qa-omit：子代理請求數=1 含標記=[]（預期 0 個）；主會話各請求含=[1, 1]；rc=0
PASS 04-g-default repo 內 類型 default：子代理請求數=1 含標記=['user', 'project', 'local']（預期 3 個）；主會話各請求含=[3, 3]；rc=0
PASS 04-g-qa-custom repo 內 類型 qa-custom：子代理請求數=1 含標記=['user', 'project', 'local']（預期 3 個）；主會話各請求含=[3, 3]；rc=0
PASS 04-g-general-purpose repo 內 類型 general-purpose：子代理請求數=1 含標記=['user', 'project', 'local']（預期 3 個）；主會話各請求含=[3, 3]；rc=0
PASS 04-g-explorer repo 內 類型 explorer：子代理請求數=1 含標記=[]（預期 0 個）；主會話各請求含=[3, 3]；rc=0
PASS 04-g-plan repo 內 類型 plan：子代理請求數=1 含標記=[]（預期 0 個）；主會話各請求含=[3, 3]；rc=0
PASS 04-g-qa-omit repo 內 類型 qa-omit：子代理請求數=1 含標記=[]（預期 0 個）；主會話各請求含=[3, 3]；rc=0
PASS 03-hist-n 非 repo 對話歷史：主會話最後請求含記憶內容=True；子代理請求數=1 含=False（預期 False）；rc=0
PASS 03-file-n 非 repo 已讀檔案：主會話最後請求含記憶內容=True；子代理請求數=1 含=False（預期 False）；rc=0
PASS 03-skill-n 非 repo 已載入技能：主會話最後請求含記憶內容=True；子代理請求數=1 含=False（預期 False）；rc=0
PASS 03-hist-g repo 內 對話歷史：主會話最後請求含記憶內容=True；子代理請求數=1 含=False（預期 False）；rc=0
PASS 03-file-g repo 內 已讀檔案：主會話最後請求含記憶內容=True；子代理請求數=1 含=False（預期 False）；rc=0
PASS 03-skill-g repo 內 已載入技能：主會話最後請求含記憶內容=True；子代理請求數=1 含=False（預期 False）；rc=0
PASS 03-hist-x 對照：明確寫進 Agent prompt（歷史內容）：主會話最後請求含記憶內容=True；子代理請求數=1 含=True（預期 True）；rc=0
PASS 03-file-x 對照：明確寫進 Agent prompt（檔案內容）：主會話最後請求含記憶內容=True；子代理請求數=1 含=True（預期 True）；rc=0
PASS 03-skill-x 對照：明確寫進 Agent prompt（技能內容）：主會話最後請求含記憶內容=True；子代理請求數=1 含=True（預期 True）；rc=0
INFO 01 system 長度 主=9554 子=9689；主會話段落 24 段中子代理缺 2 段：['Conversation: - Text you write outside tool calls is shown to the user', 'Scratchpad: /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA']
INFO 01 子代理代理段落：You are running as agent type 'general-purpose'. You are a general-purpose agent. Research complex questions, search for code, and execute multi-step tasks using the available tools, then report the result concisely. You are a subagent. Keep the same professional standards as the main agent in tone, brevity, and tool use. The user's memory is not loaded for you. <!-- project AGENTS.md: /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/AGENTS.md --> # AGENTS Workflow for oh-my-moda oh-my-moda 以 herdr 多 tab（workspace `wD`）讓多個 agent 分工開發 ommd。本檔只放**產品原則**與**規則索引**；流程、角色、交接、出版、防護、自動化的規則正本都在工作流
SKIP 01 AC-239-01 比較主代理與子代理的回應語氣、長度、專業程度需要真實模型，本腳本只用 stub，未執行
  產物：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/acc-SA-239-3840178
```
### SA-271（FAIL，exit 1）
```
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
0.0.0-main.ge78b4df37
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
### SA-273（FAIL，exit 1）
```
  - off-plugin (v2.0.0) [disabled] source=local
  - unmanaged-plugin (v0.1.0) [enabled] source=local
--- 情境A registry
{"name":"legacy-plugin","enabled":true,"source":"local","options":{"theme":"dark","level":3}}
{"name":"off-plugin","enabled":false,"source":"local","options":{"mode":"strict"}}
{"name":"unmanaged-plugin","enabled":true,"source":"local","options":{"x":1}}
FAIL 1a 導向目標未出現（rc=0）
FAIL 1b 來源外掛不符（筆數=1 enabled=true options={"level":3,"theme":"dark"}；預期 1 筆、false、原 options）
FAIL 1c plugin list 狀態不符（來源：  - legacy-plugin (v1.0.0) [enabled] source=local／副本：Warning: pluginRedirects：'legacy-plugin' → 'legacy-plugin@corp-marketplace' 沒有套用，因為目標尚未安裝。）
FAIL 2a 繼承不符：legacy= off=
FAIL 2b 目標已存在情境不符（rc=0）：[1,false,{},"1.0.1"]
PASS 3 unmanaged-plugin 原樣保留、無導向副本
PASS 4 managed 未設 pluginRedirects：registry 不變
PASS 5 僅 proj/ommd.json 設 pluginRedirects：registry 不變、list 無導向副本
PASS 5 僅 proj/.claude/settings.json 設 pluginRedirects：registry 不變、list 無導向副本
PASS 5 僅 home/.ommd/settings.json 設 pluginRedirects：registry 不變、list 無導向副本
FAIL 6 managed 優先不成立
"legacy-plugin"
"off-plugin"
"unmanaged-plugin"
```
### SA-383（FAIL，exit 1）
```
受測執行檔：/var/tmp/regress-pin-72evejon/ommd；0.0.0-main.ge78b4df37 (oh my jet)
=== AC-333-01：plug-full 安裝警告 ===
✓ 已驗證本地外掛：/home/ubuntu/Workspace/ommd-sandbox/20270102-171503/sa383-plugs/plug-full (1 個元件)
Warning: plugin "plug-full": ommd does not load these components yet, so they will not work: agents 1, commands 1.
已載入 1 個元件至當前工作階段
外掛 'plug-full' 已安裝並啟用
--- rc=0 warn=1 ---
FAIL 1 警告或技能載入不符合 AC-333-01（rc=0，warn=1）
=== AC-333-02：三類單一元件 + 空外掛 ===
install only-mcp rc=0；validate only-mcp rc=0；--plugin-dir only-mcp rc=0；install 輸出：外掛 'only-mcp' 已安裝並啟用
install only-agent rc=0；validate only-agent rc=0；--plugin-dir only-agent rc=0；install 輸出：外掛 'only-agent' 已安裝並啟用
install only-cmd rc=0；validate only-cmd rc=0；--plugin-dir only-cmd rc=0；install 輸出：外掛 'only-cmd' 已安裝並啟用
空外掛 validate rc=1；install rc=1；--plugin-dir rc=0；輸出：Error: PLG_INSTALL_VALIDATE_PATH 驗證外掛失敗 /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/sa383-plugs/plug-void：no plugins found under /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/sa383-plugs/plug-void (expected skills/<name>/SKILL.md, a "skills" path in .claude-plugin/plugin.json, SKILL.md in the root, or <name>/SKILL.md)Error: PLG_VALIDATE /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/sa383-plugs/plug-void 驗證失敗：no plugins found under /home/ubuntu/Workspace/ommd-sandbox/20270102-171503/sa383-plugs/plug-void (expected skills/<name>/SKILL.md, a "skills" path in .claude-plugin/plugin.json, SKILL.md in the root, or <name>/SKILL.md)
PASS 2 三類單一元件外掛 install/validate/--plugin-dir 均 exit 0；空外掛 install/validate 均非 0（no plugins found）
```
（SA-383 基準報告為 FAIL，但祖先 commit 的報告（regress-4e02ec6715.md）同一版腳本 c34984bf5 曾 PASS，仍算新失敗）

REGRESS FAIL 42（新出現：D-165 D-180 SA-099 SA-202 SA-273 SA-383 ）
