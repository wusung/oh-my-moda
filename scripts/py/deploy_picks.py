"""部署 commit 是否含某任務 commit：祖先、release 線 cherry-pick、backport 登記（deploy_contains.py、acc_stale.py 共用）。

起因（PUMP-deployed-check-backport，2026-12-20）：OMMD-UTF8-ERROR 的 481b60721／b95407b98 由 D-062 backport
58304c259 帶進 release/v0.8.0（訊息「(cherry picked from commit b95407b98, notes excluded)」：短 sha、括號前有附註），
58304c259 是部署 v0.8.0-rc.10／rc.11 的祖先；舊判定只認祖先、合併清單與「(cherry picked from commit <sha>)」
（緊接右括號；acc_stale 另限 40 位）→ 推進器誤推 lead「標 Deployed 但不在部署」。

判定（任一成立即「在部署內」）：
  a) 是部署 commit 的祖先（呼叫端決定是否採用：有合併清單時 deploy_contains 以清單取代本條）；
  b) `git log main..<部署>` 有 commit 訊息含 `cherry picked from commit <sha>`（7～40 位，後面可接附註），
     且 sha 與任務 commit 前綴相符，或與任務 commit 自己訊息中的 pick 來源相符（同源 pick：main 與 release 線各自 pick
     同一個 task 分支 commit，例 D-164 4dc48710c／94675562c 都 pick 3057141f9，DEPLOYED-PRECHECK-acceptance-script 2026-12-23）；該 pick commit 在同範圍內被標準 revert（`This reverts commit <pick>`）者不算。
     每個部署 hash 只跑一次 git log（Deploy 物件內快取）。
  c) backport 登記檔（backport-register.sh 寫入，<狀態目錄>/release/backports，每行「分支 鍵 版號 head 登記時main 旗標」）
     中某分支最後一筆已封存（head 不是「-」）、head 是部署的祖先，且符合其一：
     - 鍵（sha12）與任務 commit 前綴相符；分支 commit 訊息 cherry-pick 任務 commit；任務 commit 訊息 cherry-pick 分支 commit
       （先修本線後 forward-merge 到 main 的 RELEASE-v… 分支）；
     - 以 ID 對應（鍵＝任務 ID，或分支 commit 標題帶 ID，邊界精確，例 58304c259「D-062 backport: OMMD-UTF8-ERROR Redo…」）：
       只認登記時 main（第 5 欄）已含的任務 commit——backport 只取代登記當下 main 上已有的合併，之後才合入 main
       的同 ID 修正須另由 a)／b) 帶入，否則不在部署內（PR #511 review）；沒有 main commit 的任務（先修本線）只比鍵。
     分支 commit＝分支自己的 commit：head 扣掉 main 與 head^ 已含的本線 tag（v<X.Y>.*，即開分支的基底 rc／正式版），
     不含 release 線上其他 backport／rc commit；分支 commit 被部署 release 線（main..部署）或分支本身標準 revert
     （`This reverts commit <sha>`，或標題 `Revert "<原標題>"`）者不算（同 b）。
"""
import re

PICK_RE = re.compile(r"cherry picked from commit ([0-9a-f]{7,40})(?![0-9a-f])")
REVERT_RE = re.compile(r"This reverts commit ([0-9a-f]{7,40})(?![0-9a-f])")
REVERT_TITLE = re.compile(r'^Revert "(.*)"$')
SHA_KEY = re.compile(r"^[0-9a-f]{7,40}$")
SEMVER = re.compile(r"^([0-9]+\.[0-9]+)\.[0-9]+")


def same(a, b):
    """兩個 sha（可短）指同一 commit：較短者（≥7 位）是較長者的前綴。"""
    return min(len(a), len(b)) >= 7 and (a.startswith(b) or b.startswith(a))


def title(body):
    return body.lstrip().partition("\n")[0].strip()


def log_bodies(ctx, *rng):
    """→ [(commit 40 位, 訊息)]；git 失敗 → []。"""
    rc, o, _ = ctx.git("log", "--format=%x1e%H%x00%B", *rng, timeout=300)
    out = []
    for rec in (o.split("\x1e") if rc == 0 else []):
        h, sep, body = rec.partition("\x00")
        if sep:
            out.append((h.strip(), body))
    return out


def reverted(bodies):
    """bodies 中被標準 revert 的 → ({sha}, {原標題})。"""
    shas = {s for _h, b in bodies for s in REVERT_RE.findall(b)}
    titles = {m.group(1) for _h, b in bodies for m in [REVERT_TITLE.match(title(b))] if m}
    return shas, titles


def live(bodies, rev):
    """扣掉被 revert（sha 或標題）的 commit。"""
    shas, titles = rev
    return [(h, b) for h, b in bodies if not any(same(h, r) for r in shas) and title(b) not in titles]


def picked_sources(bodies):
    """bodies 中 cherry-pick 的來源 sha（扣掉同範圍內被 revert 的 pick commit）→ {來源 sha: pick commit}。"""
    out = {}
    for h, b in live(bodies, (reverted(bodies)[0], set())):
        for s in PICK_RE.findall(b):
            out.setdefault(s, h)
    return out


def id_re(i):
    return re.compile(r"(?<![\w-])" + re.escape(i) + r"(?![\w-])")


def read_register(path):
    """登記檔 → {分支: (鍵, 版號, head, 登記時 main 或 None)}，每個分支取最後一筆；只回已封存（head 不是「-」）的。"""
    last = {}
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            for line in fh:
                f = line.split()
                if len(f) >= 4:
                    last[f[0]] = (f[1], f[2], f[3], f[4] if len(f) >= 5 and f[4] != "-" else None)
    except OSError:
        return {}
    return {br: v for br, v in last.items() if v[2] != "-"}


class Deploy:
    """部署 hash h 的內容查詢；release 線 pick 與 backport 分支訊息各只讀一次。"""

    def __init__(self, ctx, h, reg=None):
        self.ctx, self.h, self.reg = ctx, h, reg
        self._line, self._picks, self._bps, self._anc, self._msg = None, None, None, {}, {}

    def is_anc(self, c, d):
        if (c, d) not in self._anc:
            self._anc[(c, d)] = self.ctx.git("merge-base", "--is-ancestor", c, d)[0] == 0
        return self._anc[(c, d)]

    def ancestor(self, c):
        return self.is_anc(c, self.h)

    def line(self):
        """main..部署 的 (sha, 訊息)。"""
        if self._line is None:
            self._line = log_bodies(self.ctx, f"main..{self.h}")
        return self._line

    def picks(self):
        if self._picks is None:
            self._picks = picked_sources(self.line())
        return self._picks

    def picked(self, c):
        """c 被部署的 release 線 cherry-pick → 來源 sha；否則 None。"""
        return next((s for s in self.picks() if same(s, c)), None)

    def own_commits(self, head, ver):
        """backport 分支自己的 commit：head 扣掉 main 與 head^ 已含的本線 tag（開分支的基底）。"""
        m = SEMVER.match(ver or "")
        tags = []
        if m:
            rc, o, _ = self.ctx.git("tag", "--merged", f"{head}^", "-l", f"v{m.group(1)}.*")
            tags = o.split() if rc == 0 else []
        return log_bodies(self.ctx, head, "^main", *[f"^{t}" for t in tags])

    def backports(self):
        """已封存且 head 在部署內的 backport → [(分支, 鍵, 登記時 main, 未被 revert 的分支 commit (sha, 訊息)…)]。"""
        if self._bps is None:
            self._bps = []
            regs = sorted(read_register(self.reg).items()) if self.reg else []
            rv = reverted(self.line()) if regs else (set(), set())
            for br, (key, ver, head, rmain) in regs:
                if self.ancestor(head):
                    own = self.own_commits(head, ver)
                    rv2 = reverted(own)
                    self._bps.append((br, key, rmain, live(own, (rv[0] | rv2[0], rv[1] | rv2[1]))))
        return self._bps

    def msg(self, c):
        if c not in self._msg:
            rc, o, _ = self.ctx.git("log", "-1", "--format=%B", c)
            self._msg[c] = o if rc == 0 else ""
        return self._msg[c]

    def backport(self, i, shas, by_key_only=False):
        """任務 i（commit shas，第一個是待查 commit）由已部署的 backport 帶入 → 分支名；否則 None。
        by_key_only＝只比鍵＝ID（沒有 main commit 的先修本線任務）。"""
        if by_key_only:
            return next((br for br, key, _r, _b in self.backports() if key == i), None)
        for br, key, _r, _b in self.backports():
            if SHA_KEY.match(key) and any(same(key, s) for s in shas):
                return br
        pat = id_re(i) if i else None
        for br, key, rmain, bodies in self.backports():
            old = bool(shas) and rmain is not None and self.is_anc(shas[0], rmain)   # 登記時 main 已含
            if old and (key == i or (pat and any(pat.search(title(b)) for _h, b in bodies))):
                return br
            if any(same(p, s) for _h, b in bodies for p in PICK_RE.findall(b) for s in shas):
                return br
            if any(same(p, h) for s in shas for p in PICK_RE.findall(self.msg(s)) for h, _b in bodies):
                return br
        return None

    def contains(self, i, c, carried=(), ancestor=True):
        """→ 依據字串或 None：祖先、cherry-pick <sha9>、backport <分支>。"""
        if ancestor and self.ancestor(c):
            return "祖先"
        for x in [c, *carried]:
            if self.picked(x):
                return f"cherry-pick {x[:9]}"
        for x in [c, *carried]:   # 同源 pick：x 自己也是 pick（D-164 4dc48710c／94675562c 同 pick 3057141f9）
            src = next((p for p in PICK_RE.findall(self.msg(x)) if self.picked(p)), None)
            if src:
                return f"cherry-pick 同源 {src[:9]}"
        br = self.backport(i, [c, *carried])
        return f"backport {br}" if br else None
