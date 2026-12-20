"""部署 commit 是否含某任務 commit：祖先、release 線 cherry-pick、backport 登記（deploy_contains.py、acc_stale.py 共用）。

起因（PUMP-deployed-check-backport，2026-12-20）：OMMD-UTF8-ERROR 的 481b60721／b95407b98 由 D-062 backport
58304c259 帶進 release/v0.8.0（訊息「(cherry picked from commit b95407b98, notes excluded)」：短 sha、括號前有附註），
58304c259 是部署 v0.8.0-rc.10／rc.11 的祖先；舊判定只認祖先、合併清單與「(cherry picked from commit <sha>)」
（緊接右括號；acc_stale 另限 40 位）→ 推進器誤推 lead「標 Deployed 但不在部署」。

判定（任一成立即「在部署內」）：
  a) 是部署 commit 的祖先（呼叫端決定是否採用：有合併清單時 deploy_contains 以清單取代本條）；
  b) `git log main..<部署>` 有 commit 訊息含 `cherry picked from commit <sha>`（7～40 位，後面可接附註），
     且 sha 與任務 commit 前綴相符；該 pick commit 在同範圍內被標準 revert（`This reverts commit <pick>`）者不算。
     每個部署 hash 只跑一次 git log（Deploy 物件內快取）。
  c) backport 登記檔（backport-register.sh 寫入，<狀態目錄>/release/backports，每行「分支 鍵 版號 head 登記時main 旗標」）
     中某分支最後一筆已封存（head 不是「-」）、head 是部署的祖先，且符合其一：鍵＝任務 ID；鍵（sha12）與任務 commit 前綴相符；
     分支上的 commit（main..head）標題帶任務 ID（邊界精確，例 58304c259「D-062 backport: OMMD-UTF8-ERROR Redo…」）
     或訊息 cherry-pick 任務 commit。
"""
import re

PICK_RE = re.compile(r"cherry picked from commit ([0-9a-f]{7,40})(?![0-9a-f])")
REVERT_RE = re.compile(r"This reverts commit ([0-9a-f]{7,40})(?![0-9a-f])")
SHA_KEY = re.compile(r"^[0-9a-f]{7,40}$")


def same(a, b):
    """兩個 sha（可短）指同一 commit：較短者（≥7 位）是較長者的前綴。"""
    return min(len(a), len(b)) >= 7 and (a.startswith(b) or b.startswith(a))


def log_bodies(ctx, rng):
    """→ [(commit 40 位, 訊息)]；git 失敗 → []。"""
    rc, o, _ = ctx.git("log", "--format=%x1e%H%x00%B", rng, timeout=300)
    out = []
    for rec in (o.split("\x1e") if rc == 0 else []):
        h, sep, body = rec.partition("\x00")
        if sep:
            out.append((h.strip(), body))
    return out


def picked_sources(bodies):
    """bodies 中 cherry-pick 的來源 sha（扣掉同範圍內被 revert 的 pick commit）→ {來源 sha: pick commit}。"""
    reverted = {s for _h, b in bodies for s in REVERT_RE.findall(b)}
    out = {}
    for h, b in bodies:
        if any(same(h, r) for r in reverted):
            continue
        for s in PICK_RE.findall(b):
            out.setdefault(s, h)
    return out


def id_re(i):
    return re.compile(r"(?<![\w-])" + re.escape(i) + r"(?![\w-])")


def read_register(path):
    """登記檔 → {分支: (鍵, head)}，每個分支取最後一筆；只回已封存（head 不是「-」）的。檔案不存在 → {}。"""
    last = {}
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            for line in fh:
                f = line.split()
                if len(f) >= 4:
                    last[f[0]] = (f[1], f[3])
    except OSError:
        return {}
    return {br: kh for br, kh in last.items() if kh[1] != "-"}


class Deploy:
    """部署 hash h 的內容查詢；release 線 pick 與 backport 分支訊息各只讀一次。"""

    def __init__(self, ctx, h, reg=None):
        self.ctx, self.h, self.reg = ctx, h, reg
        self._picks, self._bps, self._anc = None, None, {}

    def ancestor(self, c):
        if c not in self._anc:
            self._anc[c] = self.ctx.git("merge-base", "--is-ancestor", c, self.h)[0] == 0
        return self._anc[c]

    def picks(self):
        if self._picks is None:
            self._picks = picked_sources(log_bodies(self.ctx, f"main..{self.h}"))
        return self._picks

    def picked(self, c):
        """c 被部署的 release 線 cherry-pick → 來源 sha；否則 None。"""
        return next((s for s in self.picks() if same(s, c)), None)

    def backports(self):
        """已封存且 head 在部署內的 backport → [(分支, 鍵, 分支 commit 的 (sha, 訊息)…)]。"""
        if self._bps is None:
            self._bps = []
            for br, (key, head) in sorted(read_register(self.reg).items() if self.reg else []):
                if self.ancestor(head):
                    self._bps.append((br, key, log_bodies(self.ctx, f"main..{head}")))
        return self._bps

    def backport(self, i, shas, by_key_only=False):
        """任務 i（commit shas）由已部署的 backport 帶入 → 分支名；否則 None。
        先比鍵（任一分支鍵相符即用該分支），再比分支 commit（by_key_only＝只比鍵：沒有 main commit 的先修本線任務）。"""
        for br, key, _b in self.backports():
            if key == i or (SHA_KEY.match(key) and any(same(key, s) for s in shas)):
                return br
        if by_key_only:
            return None
        pat = id_re(i) if i else None
        for br, _k, bodies in self.backports():
            for _h, b in bodies:
                if (pat and pat.search(b.lstrip().partition("\n")[0])) or any(
                        same(p, s) for p in PICK_RE.findall(b) for s in shas):
                    return br
        return None

    def contains(self, i, c, carried=(), ancestor=True):
        """→ 依據字串或 None：祖先、cherry-pick <sha9>、backport <分支>。"""
        if ancestor and self.ancestor(c):
            return "祖先"
        for x in [c, *carried]:
            if self.picked(x):
                return f"cherry-pick {x[:9]}"
        br = self.backport(i, [c, *carried])
        return f"backport {br}" if br else None
