"""`git log <ref> --format=<格式> -- <路徑…>` 的增量快取（accept_facts.py 經 acc_stale.MemoCtx 使用；PUMP-perf 2026-12-24）。

起因：推進器規則 6 對約 150 個 Done／Deployed 任務各跑一次 `git log main --format='%H %ct' -- <驗收檔>`（acc_stale.acc_commits），
  main 約 1.5 萬個 commit，每次 0.3～1.1 秒（負載高時），一輪 60～170 秒；兩輪之間 main 通常只多幾個 handoff 自動提交。

增量（結果與重跑完整 git log 相同；tests/test_path_log_cache.py 以真 git repo 比對）：
  快取記上次的 ref commit O 與各路徑組的完整輸出。本次 ref＝M：
  - M＝O → 直接沿用。
  - 取 M 的第一親代鏈上、不可由 O 到達的 commit F（`git log --first-parent --diff-merges=first-parent --no-renames --name-only O..M`），
    鏈須接到 O（最後一個的第一親代＝O），否則整份快取作廢。
  - 某路徑組：F 中沒有 merge 改到它（對第一親代）→ 預設歷史簡化在每個 merge 都只走第一親代（TREESAME），佇列始終只有一個 commit，
    走到 O 之後與上次相同 → 新輸出＝F 中改到它的非 merge commit（鏈序，依格式重排欄位）＋上次輸出。
    F 中有 merge 改到它（衝突解決、分支帶入同一檔）→ 該組重跑完整 git log。
  只支援格式中的 %H、%ct 與空白（其他格式不快取，一律重跑）。快取檔寫入失敗不影響結果。

用法（程式內）：c = PathLogCache(不經快取的 git 函式, 快取檔); c.log(ref, fmt, paths) → (rc, stdout, stderr)；結束時 c.save()。
"""
import json
import os
import re

FMT_OK = re.compile(r"^(%H|%ct| )+$")


class PathLogCache:
    def __init__(self, git, path):
        """git：不經快取的 git 呼叫（pr_lib.Ctx.git 同介面）。"""
        self.git, self.path, self.used, self.delta, self.heads = git, path, {}, {}, {}
        try:
            with open(path, encoding="utf-8") as f:
                d = json.load(f)
            self.old = d if isinstance(d, dict) and isinstance(d.get("logs"), dict) else {}
        except (OSError, ValueError):
            self.old = {}

    def head(self, ref):
        """本程序內第一次解析的 ref commit（同一輪各 ID 用同一個 commit）。"""
        if ref not in self.heads:
            rc, o, _ = self.git("rev-parse", "-q", "--verify", f"{ref}^{{commit}}")
            self.heads[ref] = o.strip() if rc == 0 and o.strip() else None
        return self.heads[ref]

    def chain(self, old, new):
        """→ [(sha, ct, 是否 merge, {改動路徑})]（新到舊）；鏈接不到 old → None。"""
        if old == new:
            return []
        rc, o, _ = self.git("log", "--first-parent", "--diff-merges=first-parent", "--no-renames", "--name-only",
                                "--format=%x00%H %ct %P", f"{old}..{new}", timeout=300)
        if rc != 0:
            return None
        out = []
        for rec in o.split("\x00")[1:]:
            head, _, files = rec.partition("\n")
            p = head.split()
            if len(p) < 3:
                return None
            out.append((p[0], p[1], len(p) > 3, p[2], {x for x in files.split("\n") if x}))
        if not out or out[-1][3] != old:
            return None
        return [(s, ct, m, fs) for s, ct, m, _p, fs in out]

    def log(self, ref, fmt, paths):
        key = "\x00".join([ref, fmt, *paths])
        new = self.head(ref)
        prev = self.old.get("logs", {}).get(key)
        res = None
        if new and prev and FMT_OK.match(fmt) and isinstance(prev, list) and len(prev) == 2:
            o, txt = prev
            if ref not in self.delta:
                self.delta[ref] = self.chain(o, new) if isinstance(o, str) else None
            f, ps = self.delta[ref], set(paths)
            if f is not None and not any(m and fs & ps for _s, _ct, m, fs in f):
                add = "".join(fmt.replace("%H", s).replace("%ct", ct) + "\n" for s, ct, m, fs in f if not m and fs & ps)
                res = (0, add + txt, "")
        if res is None:   # 以解析好的 commit 跑：輸出與記下的 ref commit 一致（跑的期間 ref 移動也不錯配）
            res = self.git("log", new or ref, f"--format={fmt}", "--", *paths)
        if new and res[0] == 0:
            self.used[key] = [new, res[1]]
        return res

    def save(self):
        if not self.used:
            return
        try:
            tmp = f"{self.path}.tmp{os.getpid()}"
            with open(tmp, "w", encoding="utf-8") as f:
                json.dump({"logs": self.used}, f, ensure_ascii=False)
            os.replace(tmp, self.path)
        except OSError:
            pass
