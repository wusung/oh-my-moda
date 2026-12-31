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
BASE=None
CASES=(('--comment 無 target',' mod','/code-review --comment'),('--comment 帶 PR','clean','/code-review --comment 12'),('路徑 target',' mod','/code-review a.py'),('detached HEAD 有修改','detached','/code-review'),('無任何 commit','nocommit','/code-review'),('預設分支叫 trunk、無 remote、有修改','trunk','/code-review'))
for i,(label,state,cmd) in enumerate(CASES):
    R.clear(); d=f'/tmp/c/{i}'; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w)
    E={'HOME':h,'PATH':'/usr/bin:/bin'}
    g=lambda *a: subprocess.run(['git','-C',w,'-c','user.name=p','-c','user.email=p@example.invalid',*a],env=E,check=True,capture_output=True)
    subprocess.run(['git','init','-q','-b','trunk' if state=='trunk' else 'main',w],env=E,check=True)
    open(w+'/a.py','w').write('def f(x):\n    return x\n')
    if state!='nocommit': g('add','a.py'); g('commit','-qm','init')
    if state=='detached': g('checkout','-q','--detach')
    if state!='clean': open(w+'/a.py','w').write('def f(x):\n    return x / 0\n')
    json.dump({'hasCompletedOnboarding':True,'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    r=subprocess.run([exe,'-p',cmd],cwd=w,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=60)
    print(f'## {label}｜rc={r.returncode}｜模型請求 {len(R)}｜stdout={r.stdout[:200]!r}｜stderr={r.stderr[:200]!r}',flush=True)
    if R:
        t='\n'.join(text(m) for m in R[0]); k=t.find('## Phase 0'); 
        extra=[l.strip()[:250] for l in t.split('\n') if re.search(r'--comment|inline comment|uncommitted|truncat|detached|too large|review target',l, re.I)]
        j=t.find("## Posting to GitHub"); print(t[j:j+900] if i==0 else "")
os._exit(0)
