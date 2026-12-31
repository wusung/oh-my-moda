"""SA-258：Claude Code 公司帳號登入（inferenceIdpOidc）的行為。在 bwrap（斷網、隔離 HOME、假憑證）內執行，用法見 run.sh。
argv: <claude> <情境> <輸出檔>。IdP 與閘道是本機 https stub，憑證由沙盒內產生的 CA 簽發，以 NODE_EXTRA_CA_CERTS 信任。"""
import base64, http.server, json, os, pty, re, select, socket, ssl, subprocess, sys, threading, time, urllib.parse, urllib.request
exe, sc, out = sys.argv[1:4]
W = '/work/proj'; H = '/work/home'; C = H + '/.claude'; T = '/work/tls'
for d in (W, C, T): os.makedirs(d)
sh = lambda *a, **k: subprocess.run(a, check=True, capture_output=True, **k).stdout
def put(p, v, mode=0o644): open(p, 'w').write(v if isinstance(v, str) else json.dumps(v)); os.chmod(p, mode)
sh('openssl', 'req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-keyout', T + '/ca.key', '-out', T + '/ca.pem', '-days', '2', '-subj', '/CN=probe-ca', '-addext', 'basicConstraints=critical,CA:TRUE', '-addext', 'keyUsage=critical,keyCertSign')
sh('openssl', 'req', '-newkey', 'rsa:2048', '-nodes', '-keyout', T + '/s.key', '-out', T + '/s.csr', '-subj', '/CN=localhost')
put(T + '/ext', 'subjectAltName=DNS:localhost,IP:127.0.0.1\nbasicConstraints=CA:FALSE\n')
sh('openssl', 'x509', '-req', '-in', T + '/s.csr', '-CA', T + '/ca.pem', '-CAkey', T + '/ca.key', '-CAcreateserial', '-out', T + '/s.pem', '-days', '2', '-extfile', T + '/ext')
b64 = lambda b: base64.urlsafe_b64encode(b).rstrip(b'=').decode()
mod = bytes.fromhex(sh('openssl', 'rsa', '-in', T + '/s.key', '-noout', '-modulus').decode().strip().split('=')[1])
log = []; note = lambda s: log.append(s)
seq = [0]; state = {'nonce': 'none', 'phase': 'login', 'gw401': 0}
def jwt(kind, life=3600, **over):
    seq[0] += 1; now = int(time.time())
    claims = {'iss': IDP, 'aud': 'cid-1', 'sub': 'user-1', 'email': 'person@example.test', 'name': 'Probe Person', 'iat': now, 'exp': now + life, 'nonce': state['nonce'], 'kind': f'{kind}-{seq[0]}', **over}
    claims = {k: v for k, v in claims.items() if v is not None}
    head = f"{b64(json.dumps({'alg': 'RS256', 'kid': 'k1'}).encode())}.{b64(json.dumps(claims).encode())}"
    return head + '.' + b64(sh('openssl', 'dgst', '-sha256', '-sign', T + '/s.key', input=head.encode()))
def show(tok):
    try: return '<' + json.loads(base64.urlsafe_b64decode(tok.split('.')[1] + '==='))['kind'] + '>'
    except Exception: return tok
def tokens():
    login = state['phase'] == 'login'; life = 3600; over = {}
    if login and sc == 'short-life': life = 8
    if login: over = {'bad-nonce': {'nonce': 'x'}, 'bad-aud': {'aud': 'other'}, 'bad-exp': {'exp': 1000}, 'bad-iss': {'iss': 'https://evil.test'}, 'aud-list': {'aud': ['cid-1', 'other']}, 'no-nonce': {'nonce': None}}.get(sc, {})
    r = {'token_type': 'Bearer', 'expires_in': life, 'id_token': jwt('id', life, **over), 'access_token': jwt('access', life)}
    if sc == 'bad-sig': r['id_token'] = r['id_token'][:-8] + 'AAAAAAAA'
    if sc == 'no-id-token': del r['id_token']
    if sc not in ('expiring-no-refresh', 'no-refresh'): seq[0] += 1; r['refresh_token'] = f'rt-{seq[0]}'
    return r
class S(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def reply(self, code, v, kind='application/json'):
        b = (v if isinstance(v, str) else json.dumps(v)).encode()
        self.send_response(code); self.send_header('content-type', kind); self.send_header('content-length', str(len(b))); self.end_headers(); self.wfile.write(b)
class Idp(S):
    def do_GET(self):
        note(f'IDP GET {self.path}')
        if 'openid-configuration' in self.path:
            return self.reply(200, {'issuer': 'https://other.test' if sc == 'discovery-issuer' else IDP, 'authorization_endpoint': IDP + '/authorize', 'token_endpoint': IDP + '/token', 'jwks_uri': IDP + '/jwks', 'revocation_endpoint': IDP + '/revoke', 'end_session_endpoint': IDP + '/logout'})
        self.reply(200, {'keys': [{'kty': 'RSA', 'kid': 'k1', 'alg': 'RS256', 'use': 'sig', 'n': b64(mod), 'e': 'AQAB'}]})
    def do_POST(self):
        f = dict(urllib.parse.parse_qsl(self.rfile.read(int(self.headers.get('content-length', 0))).decode()))
        note(f'IDP POST {self.path} auth={self.headers.get("authorization")} ' + json.dumps({k: '<43 字>' if k == 'code_verifier' and len(v) == 43 else re.sub(r':\d+', ':PORT', v) for k, v in f.items()}))
        if f.get('grant_type') == 'refresh_token':
            if sc == 'parallel': time.sleep(1)
            if sc == 'refresh-400': return self.reply(400, {'error': 'invalid_grant'})
            if sc.startswith('refresh-500'): return self.reply(500, {'error': 'server_error'})
        self.reply(200, tokens())
class Gw(S):
    def seen(self):
        a = self.headers.get('authorization') or ''
        note(f'GATEWAY {self.command} {self.path.split("?")[0]} authorization={a[:7] + show(a[7:])} x-api-key={self.headers.get("x-api-key")} x-extra={self.headers.get("x-extra")}')
    def do_GET(self): self.seen(); self.reply(200, {'data': []})
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get('content-length', 0))) or b'{}'); self.seen()
        if sc.startswith('gw-401') and (sc == 'gw-401-always' or state['gw401'] == 0):
            state['gw401'] += 1; return self.reply(401, {'type': 'error', 'error': {'type': 'authentication_error', 'message': 'expired'}})
        msg = {'id': 'm', 'type': 'message', 'role': 'assistant', 'model': 'x', 'content': [], 'stop_reason': None, 'stop_sequence': None, 'usage': {'input_tokens': 1, 'output_tokens': 1}}
        if not body.get('stream'): return self.reply(200, {**msg, 'content': [{'type': 'text', 'text': 'ok'}], 'stop_reason': 'end_turn'})
        ev = [{'type': 'message_start', 'message': msg}, {'type': 'content_block_start', 'index': 0, 'content_block': {'type': 'text', 'text': ''}},
              {'type': 'content_block_delta', 'index': 0, 'delta': {'type': 'text_delta', 'text': 'REPLY'}}, {'type': 'content_block_stop', 'index': 0},
              {'type': 'message_delta', 'delta': {'stop_reason': 'end_turn', 'stop_sequence': None}, 'usage': {'output_tokens': 1}}, {'type': 'message_stop'}]
        self.reply(200, ''.join(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n" for e in ev), 'text/event-stream')
def serve(h, tls=True):
    s = http.server.ThreadingHTTPServer(('127.0.0.1', 0), h)
    if tls: x = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); x.load_cert_chain(T + '/s.pem', T + '/s.key'); s.socket = x.wrap_socket(s.socket, server_side=True)
    threading.Thread(target=s.serve_forever, daemon=True).start(); return f'http{"s" if tls else ""}://localhost:{s.server_port}'
IDP = serve(Idp, sc != 'http-issuer'); GW = serve(Gw, sc != 'http-gateway')
oidc = {'clientId': 'cid-1', 'issuer': IDP}; env_in = {'ANTHROPIC_BASE_URL': GW}; user = {}; more = {}; managed = {}
if sc == 'access-token': oidc |= {'bearerTokenType': 'access_token', 'scopes': 'api.read', 'resource': 'https://res.test/x'}
elif sc == 'access-no-scopes': oidc |= {'bearerTokenType': 'access_token'}
elif sc == 'no-offline': oidc |= {'appendOfflineAccess': False, 'scopes': 'openid email'}
elif sc == 'scopes-append': oidc |= {'scopes': 'openid email'}
elif sc == 'endpoints': oidc = {'clientId': 'cid-1', 'authorizationUrl': IDP + '/authorize', 'tokenUrl': IDP + '/token'}
elif sc == 'missing-client': del oidc['clientId']
elif sc == 'string-value': oidc = IDP
elif sc == 'unknown-field': oidc |= {'futureThing': 1}
elif sc == 'localhost-port': oidc |= {'redirectHost': 'localhost', 'redirectPort': 45671}
elif sc == 'port-busy': oidc |= {'redirectPort': 45672}; busy = socket.socket(); busy.bind(('127.0.0.1', 45672)); busy.listen()
elif sc == 'top-level-url': managed = {'ANTHROPIC_BASE_URL': GW}; env_in = {}
elif sc == 'env-url-only': env_in = {}; more = {'ANTHROPIC_BASE_URL': GW}
elif sc == 'env-url-differs': more = {'ANTHROPIC_BASE_URL': 'http://127.0.0.1:9'}
elif sc == 'other-creds':
    user = {'apiKeyHelper': 'touch /work/helper-ran; echo sk-helper'}
    more = {'ANTHROPIC_API_KEY': 'sk-ant-fake-000', 'ANTHROPIC_AUTH_TOKEN': 'fake-auth', 'ANTHROPIC_CUSTOM_HEADERS': 'Authorization: Bearer custom\nX-Api-Key: custom\nX-Extra: kept'}
if sc in ('user-only', 'flag-user-only'): user = {'inferenceIdpOidc': oidc}
os.makedirs('/etc/claude-code', exist_ok=True); put('/etc/hosts', '127.0.0.1 localhost\n'); put('/etc/nsswitch.conf', 'hosts: files\n')
def manage(o): put('/etc/claude-code/managed-settings.json', {'env': env_in, **managed, **({} if sc in ('user-only', 'flag-user-only') else {'inferenceIdpOidc': o})})
manage(oidc); put(C + '/settings.json', user)
put(C + '/.claude.json', {'hasCompletedOnboarding': True, 'theme': 'dark', 'projects': {W: {'hasTrustDialogAccepted': True}}})
put('/work/browser', '#!/bin/sh\necho "$1" >> /work/url\n', 0o755)
env = {'HOME': H, 'PATH': '/usr/bin:/bin', 'LANG': 'C.UTF-8', 'TERM': 'xterm', 'CLAUDE_CONFIG_DIR': C, 'BROWSER': '/work/browser', 'NODE_EXTRA_CA_CERTS': T + '/ca.pem', 'DISABLE_AUTOUPDATER': '1',
       'CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC': '1', 'CLAUDE_CODE_MAX_RETRIES': '0', **more}
clean = lambda t: re.sub(r'\b(state|code_challenge)=[\w-]{43}', r'\1=<隨機>', re.sub(r'(localhost|127\.0\.0\.1):\d+', r'\1:PORT', re.sub(r'\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07]*\x07|\r', '', t)))
def run(*args, quiet=False):
    r = subprocess.run([exe, *args], cwd=W, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=25)
    note(f'$ claude {" ".join(args)}\nexit={r.returncode}\nstdout: {clean(r.stdout).strip()[:1500]}\nstderr: {clean(r.stderr).strip()[:1500]}')
def hit(u):
    try: r = urllib.request.urlopen(u, timeout=10); note(f'CALLBACK {r.status} {re.sub("<[^>]+>", " ", r.read().decode())[-160:].strip()!r}')
    except urllib.error.HTTPError as e: note(f'CALLBACK {e.code} {re.sub("<[^>]+>", " ", e.read().decode())[-160:].strip()!r}')
    except Exception as e: note(f'CALLBACK {type(e).__name__}')
def login(wait=40):
    note('$ claude auth login（PTY）'); a, b = pty.openpty(); p = subprocess.Popen([exe, 'auth', 'login'], cwd=W, env=env, stdin=b, stdout=b, stderr=b, start_new_session=True); os.close(b)
    text = b''; end = time.time() + wait; done = pressed = False
    while time.time() < end:
        if select.select([a], [], [], 0.1)[0]:
            try: text += os.read(a, 65536)
            except OSError: break
        if not pressed and b'enter to open' in text: pressed = True; os.write(a, b'\r')
        if not done and os.path.exists('/work/url'):
            done = True; time.sleep(0.3); u = open('/work/url').read().split()[0]; q = dict(urllib.parse.parse_qsl(urllib.parse.urlsplit(u).query))
            state['nonce'] = q.get('nonce', 'none'); back = q.get('redirect_uri', '')
            note(f'AUTHORIZE {clean(u.split("?")[0])} ' + json.dumps({k: f'<{len(v)} 字>' if k in ('state', 'nonce', 'code_challenge') else clean(v) for k, v in q.items()}))
            if sc == 'cancel': os.write(a, b'\x03'); continue
            if sc == 'bad-state': hit(back + '?code=c0&state=wrong'); hit(back.replace('callback', 'nope') + '?code=c0&state=' + q['state'])
            if sc == 'denied': hit(back + '?error=access_denied&error_description=no%20way&state=' + q['state'])
            else: hit(back + '?code=c1&state=' + q.get('state', ''))
    if p.poll() is None and time.time() >= end: note(f'（{wait} 秒後仍在執行，由實測結束）'); p.kill()
    note(f'exit={p.wait()}\n輸出：{clean(text.decode(errors="replace")).strip()[-1800:]}'); state['phase'] = 'later'
def stored():
    for r, _, fs in os.walk(C):
        for f in fs:
            if 'cred' in f.lower() or 'gateway' in f.lower() or 'idp' in f.lower():
                t = clean(open(os.path.join(r, f)).read()); note(f'STORED {os.path.join(r, f)} mode={oct(os.stat(os.path.join(r, f)).st_mode)[-3:]} ' + re.sub(r'eyJ[\w-]+\.[\w-]+\.[\w-]+', lambda m: show(m[0]), t)[:900])
try:
    if sc == 'not-signed-in': run('-p', 'hi'); run('auth', 'status')
    elif sc.startswith('flag-'):  # 明確指定公司登入
        if sc == 'flag-help': run('auth', 'login', '--help')
        else: run('auth', 'login', '--organization-gateway')
    else:
        login(); stored()
        if sc == 'user-only': raise SystemExit
        left = {'expiring': -5, 'expiring-no-refresh': -5, 'refresh-400': -5, 'refresh-500': -5, 'parallel': -5, 'refresh-500-valid': 60}.get(sc, int(sc[5:]) if sc.startswith('left-') else None)
        if left is not None:  # 改寫保存的到期時間
            f = C + '/.credentials.json'; d = json.load(open(f)); d['hybridGatewayIdp']['bearerExpiresAt'] = int((time.time() + left) * 1000); put(f, d, 0o600); note(f'（把保存的到期時間改為 {left} 秒後）')
        if sc == 'client-changed': manage({**oidc, 'clientId': 'cid-2'})
        if sc == 'parallel':
            ps = [subprocess.Popen([exe, '-p', 'hi'], cwd=W, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True) for _ in range(3)]
            for p in ps: note('並行 -p：' + clean(p.communicate(timeout=40)[0]).strip()[:300] + f' exit={p.returncode}')
        else: run('-p', 'hi')
        stored()
        if sc in ('basic', 'expiring-no-refresh'): run('auth', 'status')
        if sc == 'basic': run('auth', 'logout'); stored(); run('auth', 'status'); run('-p', 'hi')
        if sc == 'other-creds': note(f'helper 執行過：{os.path.exists("/work/helper-ran")}')
except SystemExit: pass
except Exception as e: note(f'PROBE {type(e).__name__}: {str(e)[:300]}')
open(out, 'w').write(clean('\n'.join(log)) + '\n'); os._exit(0)
