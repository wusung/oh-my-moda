"""CC /code-review：main 上只有未提交改動。"""
import json,os,sys,subprocess,threading,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; R=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        if 'count_tokens' not in self.path and b.get('tools'): R.append(b['messages'])
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ANSWER'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def text(m): return m['content'] if isinstance(m['content'],str) else '\n'.join(c.get('text','') for c in m['content'] if c.get('type')=='text')
for i,(label,state,remote) in enumerate((('main 無 remote，工作樹修改',' mod',False),('main 無 remote，已 stage','staged',False),('main 無 remote，僅未追蹤檔','untracked',False),('main 有 origin/main 且同步，工作樹修改',' mod',True),('main 無 remote，乾淨','clean',False))):
    R.clear(); d=f'/tmp/c/{i}'; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w)
    g=lambda *a,c=w: subprocess.run(['git','-C',c,'-c','user.name=p','-c','user.email=p@example.invalid',*a],env={'HOME':h,'PATH':'/usr/bin:/bin'},check=True,capture_output=True)
    subprocess.run(['git','init','-q','-b','main',w],env={'HOME':h,'PATH':'/usr/bin:/bin'},check=True)
    open(w+'/a.py','w').write('def f(x):\n    return x\n'); g('add','a.py'); g('commit','-qm','init')
    if remote:
        subprocess.run(['git','clone','-q','--bare',w,d+'/o.git'],env={'HOME':h,'PATH':'/usr/bin:/bin'},check=True); g('remote','add','origin',d+'/o.git'); g('fetch','-q','origin'); g('remote','set-head','origin','main'); g('branch','-u','origin/main')
    if state in(' mod','staged'): open(w+'/a.py','w').write('def f(x):\n    return x / 0  # MARKER\n')
    if state=='staged': g('add','a.py')
    if state=='untracked': open(w+'/new.py','w').write('MARKER=1\n')
    json.dump({'hasCompletedOnboarding':True,'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    r=subprocess.run([exe,'-p','/code-review'],cwd=w,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=60)
    print(f'## {label}｜rc={r.returncode}｜模型請求 {len(R)}｜stdout={r.stdout[:200]!r}｜stderr={r.stderr[:200]!r}',flush=True)
    if R:
        t='\n'.join(text(m) for m in R[0])
        print('   提示含 MARKER:', 'MARKER' in t, '｜長度',len(t))
        open('/tmp/out-prompt-%d'%i,'w').write(t)
        if i==0: print(t[t.find('Unless a review target')-600:][:2600])
        for l in []:
            if re.search(r'git diff|uncommitted|未提交|HEAD|upstream|empty',l): print('     ',l.strip()[:260])
os._exit(0)
