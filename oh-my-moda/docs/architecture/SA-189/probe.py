"""SA-189：.worktreeinclude、--worktree、EnterWorktree。"""
import json,os,sys,subprocess,threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages'])
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def setup(k,user=None,trust=True,big=False,extra_inc=()):
    d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w)
    E={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','GIT_AUTHOR_NAME':'p','GIT_AUTHOR_EMAIL':'p@example.invalid','GIT_COMMITTER_NAME':'p','GIT_COMMITTER_EMAIL':'p@example.invalid'}
    g=lambda *a,c=w: subprocess.run(['git','-C',c,*a],env=E,check=True,capture_output=True,text=True).stdout.strip()
    subprocess.run(['git','init','-q','-b','main',w],env=E,check=True)
    def put(p,s='x\n'):
        os.makedirs(os.path.dirname(w+'/'+p),exist_ok=True); open(w+'/'+p,'w').write(s)
    ign=['.env','.claude/settings.local.json','.claude/x.local','.claude/sub/','.mcp.json','data/','link-file','link-dir','link-in','.claude/worktrees/']
    put('.gitignore','\n'.join(ign)+'\n'); put('tracked.txt','v1\n'); put('.worktreeinclude','\n'.join(['.env','.claude/settings.local.json','.claude/x.local','.claude/sub/','.mcp.json','data/','link-file','link-dir','link-in','not-ignored.txt',*extra_inc])+'\n')
    g('add','.gitignore','tracked.txt','.worktreeinclude'); g('commit','-qm','c1')
    subprocess.run(['git','clone','-q','--bare',w,d+'/o.git'],env=E,check=True); g('remote','add','origin',d+'/o.git'); g('fetch','-q','origin'); g('remote','set-head','origin','main')
    put('tracked.txt','v2-local\n'); g('commit','-qam','c2-local')
    put('.env','E\n'); put('.claude/settings.local.json','{}\n'); put('.claude/x.local'); put('.claude/sub/y'); put('.mcp.json','{}\n'); put('data/a.txt'); put('not-ignored.txt')
    os.makedirs(d+'/outside/od'); open(d+'/outside/of','w').write('OUT\n'); open(d+'/outside/od/z','w').write('OUT\n')
    os.symlink(d+'/outside/of',w+'/link-file'); os.symlink(d+'/outside/od',w+'/link-dir'); os.symlink('.env',w+'/link-in')
    if big:
        with open(w+'/data/big.bin','wb') as f: f.truncate(300*1024*1024)
        for i in range(3000): open(w+f'/data/n{i}','w').write('x')
    if user is not None: json.dump(user,open(h+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'projects':{w:{'hasTrustDialogAccepted':trust}}},open(h+'/.claude.json','w'))
    return d,h,w,E,g
def claude(w,E,args,calls=()):
    env=dict(E,SHELL='/usr/bin/bash',ANTHROPIC_BASE_URL=f'http://127.0.0.1:{srv.server_port}',ANTHROPIC_API_KEY='sk-ant-fake-000000000000',CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC='1',DISABLE_AUTOUPDATER='1',CLAUDE_CODE_MAX_RETRIES='0')
    Q.clear(); R.clear(); Q.extend(calls)
    r=subprocess.run([exe,'-p','go',*args],cwd=w,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=80)
    res=[str(c.get('content'))[:250] for m in (R[-1] if R else []) if isinstance(m['content'],list) for c in m['content'] if c.get('type')=='tool_result']
    return r,res
def listing(t):
    out=[]
    for root,dirs,files in os.walk(t):
        for n in files+[x for x in dirs if os.path.islink(os.path.join(root,x))]:
            p=os.path.join(root,n); rel=os.path.relpath(p,t)
            if rel=='.git' or rel.startswith('data/n') and rel!='data/n0': continue
            out.append(rel+('→'+os.readlink(p) if os.path.islink(p) else ''))
    return sorted(out)
def show(label,w,g,r,name='w1'):
    t=w+'/.claude/worktrees/'+name
    print(f'## {label}｜rc={r.returncode} stderr={r.stderr.strip()[:300]!r}')
    if os.path.isdir(t): print('   HEAD=',g('log','-1','--format=%s',c=t),'branch=',g('branch','--show-current',c=t)); print('   內容',listing(t),flush=True)
    else: print('   無 worktree',flush=True)
for label,kw,args in (('預設 --worktree',{},[]),('baseRef=head',{'user':{'worktree':{'baseRef':'head'}}},[]),('baseRef=fresh',{'user':{'worktree':{'baseRef':'fresh'}}},[]),('未信任 -p',{'trust':False},[]),('--restricted',{},['--restricted']),('大量 300MB＋3000 檔',{'big':True},[])):
    d,h,w,E,g=setup('c'+str(abs(hash(label))),**kw); r,_=claude(w,E,['--worktree','w1',*args]); show(label,w,g,r)
    if kw.get('big'): t=w+'/.claude/worktrees/w1'; print('   data 檔數',len(os.listdir(t+'/data')) if os.path.isdir(t+'/data') else None, 'big', os.path.getsize(t+'/data/big.bin') if os.path.exists(t+'/data/big.bin') else None)
# 同名
d,h,w,E,g=setup('same'); claude(w,E,['--worktree','w1']); t=w+'/.claude/worktrees/w1'
if os.path.isdir(t):
    open(t+'/keep.txt','w').write('k'); open(t+'/.env','w').write('CHANGED\n'); open(w+'/.env','w').write('MAIN2\n')
    r,_=claude(w,E,['--worktree','w1']); show('同名再開（worktree 有未提交檔）',w,g,r); print('   keep.txt',os.path.exists(t+'/keep.txt'),'.env',open(t+'/.env').read().strip() if os.path.exists(t+'/.env') else None)
    subprocess.run(['rm','-rf',t]); r,_=claude(w,E,['--worktree','w1']); show('目錄已刪、分支與登記仍在',w,g,r)
# linked worktree 內 EnterWorktree
d,h,w,E,g=setup('linked'); lw=d+'/lw'; g('worktree','add','-q','-b','feat',lw); open(lw+'/.env','w').write('LW\n')
os.makedirs(lw+'/.claude',exist_ok=True)
pj=json.load(open(h+'/.claude.json')); pj['projects'][lw]={'hasTrustDialogAccepted':True}; json.dump(pj,open(h+'/.claude.json','w'))
r,res=claude(lw,E,['--allowedTools','EnterWorktree'],[('EnterWorktree',{'name':'n1'})])
print('## linked worktree 內 EnterWorktree n1｜rc',r.returncode,res); print(g('worktree','list'))
for base in (w,lw):
    p=base+'/.claude/worktrees/n1'
    if os.path.isdir(p): print('   位置',p,'HEAD=',g('log','-1','--format=%s',c=p),'.env=',open(p+'/.env').read().strip() if os.path.exists(p+'/.env') else None)
r,_=claude(lw,E,['--worktree','n2']); print('## linked worktree 內 --worktree n2｜rc',r.returncode,r.stderr[:200]); print(g('worktree','list'))
os._exit(0)
