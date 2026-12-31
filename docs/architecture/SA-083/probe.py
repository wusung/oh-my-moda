"""SA-083：CC 的 marketplace 行為。用法：probe.py <claude> <情境> <輸出檔>；由 run.sh 在斷網沙盒內執行。"""
import http.server, json, os, pathlib, re, subprocess, sys, threading
CC, SC, OUT = sys.argv[1:4]
W = pathlib.Path('/work'); H = W/'home'; P = W/'proj'
out = open(OUT, 'w')
def say(*a): print(*a, file=out, flush=True)
bodies = []
class S(http.server.BaseHTTPRequestHandler):
    """/git/ 交給 git http-backend；其他當成模型端點，記下請求後回 400。"""
    def log_message(self, *a): pass
    def do_GET(self): self.go()
    def do_POST(self): self.go()
    def go(self):
        body = self.rfile.read(int(self.headers.get('content-length') or 0))
        if not self.path.startswith('/git/'):
            bodies.append(body.decode('utf-8', 'replace'))
            msg = b'{"type":"error","error":{"type":"invalid_request_error","message":"stub"}}'
            self.send_response(400); self.send_header('content-length', str(len(msg))); self.end_headers(); self.wfile.write(msg); return
        path, _, q = self.path.partition('?')
        env = dict(os.environ, GIT_PROJECT_ROOT='/work/srv', GIT_HTTP_EXPORT_ALL='1', PATH_INFO=path[4:], QUERY_STRING=q,
                   REQUEST_METHOD=self.command, CONTENT_TYPE=self.headers.get('content-type', ''), CONTENT_LENGTH=str(len(body)),
                   HTTP_CONTENT_ENCODING=self.headers.get('content-encoding', ''), GIT_PROTOCOL=self.headers.get('git-protocol', ''))
        r = subprocess.run(['git', 'http-backend'], input=body, env=env, capture_output=True).stdout
        head, _, data = r.partition(b'\r\n\r\n'); code = 200; hs = []
        for l in head.decode().split('\r\n'):
            k, _, v = l.partition(': ')
            if k == 'Status': code = int(v[:3])
            elif k: hs.append((k, v))
        self.send_response(code); [self.send_header(*h) for h in hs]; self.send_header('content-length', str(len(data))); self.end_headers(); self.wfile.write(data)
srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), S); PORT = srv.server_address[1]
threading.Thread(target=srv.serve_forever, daemon=True).start()
for d in (H, P, W/'srv'): d.mkdir(parents=True)
E = {'HOME': str(H), 'PATH': '/usr/bin:/bin', 'LANG': 'C.UTF-8', 'TERM': 'dumb', 'ANTHROPIC_BASE_URL': f'http://127.0.0.1:{PORT}',
     'ANTHROPIC_API_KEY': 'fake', 'CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC': '1', 'DISABLE_AUTOUPDATER': '1', 'GIT_CONFIG_NOSYSTEM': '1'}
(H/'.gitconfig').write_text(f'[user]\n name=t\n email=t@example.invalid\n[url "http://127.0.0.1:{PORT}/git/"]\n insteadOf = https://github.com/\n[init]\n defaultBranch=main\n')
(H/'.claude.json').write_text(json.dumps({'hasCompletedOnboarding': True, 'projects': {str(P): {'hasTrustDialogAccepted': True}}}))
def sh(*a, cwd=P): return subprocess.run(a, cwd=cwd, env=E, capture_output=True, text=True, timeout=60, stdin=subprocess.DEVNULL)
def cc(*a):
    r = sh(CC, *a); say(f"$ claude {' '.join(a)}\nexit {r.returncode}\n" + (r.stdout + r.stderr).strip()[:1500].replace(str(PORT), 'PORT'))
def put(p, t): p = pathlib.Path(p); p.parent.mkdir(parents=True, exist_ok=True); p.write_text(t if isinstance(t, str) else json.dumps(t))
def plugin(d, name=None, version=None, manifest=True):
    if manifest:
        m = {'name': name or 'good'}; m.update({'version': version} if version else {}); put(d/'.claude-plugin/plugin.json', m)
    put(d/'skills/hello/SKILL.md', '---\nname: hello\ndescription: say hello\n---\nhi\n')
    put(d/'hooks/hooks.json', {'hooks': {'SessionStart': [{'hooks': [{'type': 'command', 'command': 'echo "root=$CLAUDE_PLUGIN_ROOT data=$CLAUDE_PLUGIN_DATA" >> /work/hook'}]}]}})
    put(d/'.mcp.json', {'mcpServers': {'s1': {'command': '/bin/false'}}})
def market(root, name, entries): put(root/'.claude-plugin/marketplace.json', {'name': name, 'owner': {'name': 'o'}, 'plugins': entries})
def git_repo(root, dest):
    sh('git', 'init', '-q', cwd=root); sh('git', 'add', '-A', cwd=root); sh('git', 'commit', '-qm', 'x', cwd=root)
    (W/'srv'/dest).parent.mkdir(parents=True, exist_ok=True); say('clone', sh('git', 'clone', '-q', '--bare', str(root), str(W/'srv'/dest)).stderr)
def dump():
    for f in ('settings.json', 'plugins/known_marketplaces.json', 'plugins/installed_plugins.json'):
        p = H/'.claude'/f
        if p.exists(): say(f'--- ~/.claude/{f}\n' + re.sub(r'\d{4}-\d\d-\d\dT[\d:.]+Z', 'TIME', p.read_text()).replace(str(PORT), 'PORT'))
    root = H/'.claude/plugins'
    if root.exists():
        say('--- 目錄'); 
        for d, ds, fs in os.walk(root):
            ds[:] = [x for x in ds if x != '.git']; rel = os.path.relpath(d, root)
            if rel.count('/') <= 5: say(' ', rel, sorted(fs), [x for x in ds if os.path.islink(os.path.join(d, x))])
def session():
    bodies.clear(); (W/'hook').unlink(missing_ok=True); r = sh(CC, '-p', 'hi'); text = '\n'.join(bodies)
    say('--- 會話：技能', sorted(set(re.findall(r'[\w.@-]+:hello', text))), 'hook', (W/'hook').read_text().strip() if (W/'hook').exists() else None)
    cc('mcp', 'list')
A = ['plugin', 'marketplace']; one = [{'name': 'good', 'source': './p/good'}]
if SC == 'local':
    plugin(W/'mk/p/good', version='1.2.3'); market(W/'mk', 'mk', one); put(H/'.claude/settings.json', '{"zeta": 1, "alpha": 2}')
    cc(*A, 'add', str(W/'mk')); cc('plugin', 'install', 'good@mk'); cc('plugin', 'install', 'good@mk'); cc('plugin', 'list'); cc('plugin', 'list', '--json'); cc(*A, 'list', '--json'); dump(); session()
    cc(*A, 'add', str(W/'mk/.claude-plugin/marketplace.json')); dump(); cc(*A, 'remove', 'mk'); dump()
elif SC == 'names':
    plugin(W/'mk/p/good', name='inner', version='1'); plugin(W/'mk/p/bare', manifest=False)
    market(W/'mk', 'mk', one + [{'name': 'bare', 'source': './p/bare', 'version': '7', 'description': 'D'}])
    cc(*A, 'add', str(W/'mk')); cc('plugin', 'install', 'good@mk'); cc('plugin', 'install', 'inner@mk'); cc('plugin', 'install', 'bare@mk'); cc('plugin', 'list'); session(); cc('plugin', 'disable', 'inner'); cc('plugin', 'disable', 'good'); dump()
elif SC == 'order':
    for n in ('zz', 'aa'): plugin(W/n/'p/good', version='1'); market(W/n, n, one); cc(*A, 'add', str(W/n))
    cc('plugin', 'install', 'good'); cc('plugin', 'install', 'good@aa'); cc('plugin', 'list'); session(); cc('plugin', 'disable', 'good'); dump()
elif SC == 'git':
    plugin(W/'src/p/good', version='1.0'); plugin(W/'src/p/nov'); plugin(W/'out', name='esc'); os.symlink('../../out', W/'src/p/esc'); os.symlink('SKILL.md', W/'src/p/good/skills/hello/in.md'); os.symlink('/etc/ssl', W/'src/p/good/abs')
    market(W/'src', 'gm', one + [{'name': 'nov', 'source': './p/nov'}, {'name': 'esc', 'source': './p/esc'}]); git_repo(W/'src', 'o/r.git')
    cc(*A, 'add', 'o/r'); [cc('plugin', 'install', n + '@gm') for n in ('good', 'nov', 'esc')]; cc('plugin', 'list'); dump(); session()
    srv.RequestHandlerClass.do_GET = lambda s: s.send_error(503); say('=== git 伺服器停用'); cc('plugin', 'list'); session(); cc(*A, 'remove', 'gm'); dump()
elif SC == 'ref':
    plugin(W/'src/p/good', version='main'); market(W/'src', 'gm', one); sh('git', 'init', '-q', cwd=W/'src'); sh('git', 'add', '-A', cwd=W/'src'); sh('git', 'commit', '-qm', 'x', cwd=W/'src')
    sh('git', 'checkout', '-qb', 'dev', cwd=W/'src'); plugin(W/'src/p/good', version='dev'); git_repo(W/'src', 'o/r.git'); sh('git', 'checkout', '-q', 'main', cwd=W/'src')
    for s in ('o/r@dev', 'o/r#dev', f'http://127.0.0.1:{PORT}/git/o/r.git#dev', f'http://u:SECRET@127.0.0.1:{PORT}/git/o/r.git', 'https://github.com/o/r', f'http://127.0.0.1:{PORT}/git/o/r', 'o/r@nope', 'git@localhost:o/r.git'):
        say('##', s.replace(str(PORT), 'PORT')); cc(*A, 'add', s); p = H/'.claude/settings.json'; say(p.read_text().replace(str(PORT), 'PORT') if p.exists() else '沒有設定'); cc(*A, 'list'); cc(*A, 'remove', 'gm')
elif SC == 'redirect':
    for n in ('aa', 'bb'): plugin(W/n/'p/good', version=n); market(W/n, n, one); cc(*A, 'add', str(W/n))
    cc('plugin', 'install', 'good@aa'); cc('plugin', 'disable', 'good@aa'); cc('plugin', 'enable', 'good@aa')
    for m in ({'good': 'good@bb'}, {'good@aa': 'good'}, {'good@aa': 'good@bb'}):
        say('## pluginRedirects', m); put('/etc/claude-code/managed-settings.json', {'pluginRedirects': m}); cc('plugin', 'list'); session(); cc('plugin', 'list')
    dump()
elif SC == 'replace':
    for n in ('one', 'two'): plugin(W/n/'p/good', version=n); market(W/n, 'mk', one)
    cc(*A, 'add', str(W/'one')); cc('plugin', 'install', 'good@mk'); cc(*A, 'add', str(W/'two')); cc('plugin', 'list'); session(); dump()
    say('## 來源目錄不見'); (W/'two').rename(W/'gone'); cc('plugin', 'list'); session(); cc(*A, 'list')
elif SC == 'broken':
    plugin(W/'mk/p/good'); market(W/'mk', 'mk', one)
    for t in ('{ bad', '[]', '{"extraKnownMarketplaces": 5}', '{"extraKnownMarketplaces": {"old": {"source": {"source": "npm", "package": "x"}}}}'):
        put(H/'.claude/settings.json', t); say('## 設定', t); cc(*A, 'add', str(W/'mk')); say('設定之後：', (H/'.claude/settings.json').read_text()); cc(*A, 'list')
elif SC == 'entries':
    plugin(W/'mk/p/good', version='1'); plugin(W/'outside', name='out')
    ok = one + [{'name': 'gone', 'source': './p/gone'}, {'name': 'npm', 'source': {'source': 'npm', 'package': 'x'}}, {'name': 'comp', 'source': './p/comp', 'version': '1', 'skills': ['./sk/a']}]
    put(W/'mk/p/comp/sk/a/SKILL.md', '---\nname: hello\ndescription: d\n---\nhi\n')
    market(W/'mk', 'mk', ok); cc(*A, 'add', str(W/'mk')); [cc('plugin', 'install', n + '@mk') for n in ('good', 'gone', 'npm', 'comp')]; session(); cc(*A, 'remove', 'mk')
    for extra in ({'name': 'out', 'source': '../outside'}, {'name': 'in', 'source': './p/../p/good'}, {'name': 'bare', 'source': 'p/good'}, {'name': 'bad name', 'source': './p/good'}, {'name': 'good', 'source': './p/good'}, {'name': 'x'}):
        say('## 多一個條目', extra); market(W/'mk', 'mk', one + [extra]); cc(*A, 'add', str(W/'mk')); cc('plugin', 'install', extra['name'] + '@mk'); cc(*A, 'remove', 'mk')
elif SC == 'file':
    plugin(W/'mk/p/good', version='1'); market(W/'mk', 'mk', one); (W/'mk/marketplace.json').write_text((W/'mk/.claude-plugin/marketplace.json').read_text()); os.rename(W/'mk/.claude-plugin', W/'mk/x')
    cc(*A, 'add', str(W/'mk')); cc(*A, 'add', str(W/'mk/marketplace.json')); cc('plugin', 'install', 'good@mk'); session(); dump()
elif SC == 'project':
    plugin(W/'mk/p/good', version='1'); market(W/'mk', 'mk', one); put(P/'.claude/settings.json', {'extraKnownMarketplaces': {'mk': {'source': {'source': 'directory', 'path': str(W/'mk')}}}})
    cc(*A, 'list'); cc('plugin', 'install', 'good@mk'); cc(*A, 'remove', 'mk'); say((P/'.claude/settings.json').read_text())
elif SC == 'redirect-managed':
    for n in ('aa', 'bb'): plugin(W/n/'p/good', version=n); market(W/n, n, one)
    cc(*A, 'add', str(W/'aa')); cc('plugin', 'install', 'good@aa')
    put('/etc/claude-code/managed-settings.json', {'pluginRedirects': {'good@aa': 'good@bb'}, 'extraKnownMarketplaces': {'bb': {'source': {'source': 'directory', 'path': str(W/'bb')}}}})
    E['CLAUDE_CODE_SYNC_PLUGIN_INSTALL'] = '1'; session(); session(); cc('plugin', 'list'); dump()
say('完成')
