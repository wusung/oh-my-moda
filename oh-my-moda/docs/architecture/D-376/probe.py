"""D-376：CC 自動記憶的位置與 claude purge。只在 bwrap tmpfs 內；假 HOME。"""
import json,os,re,shutil,subprocess,sys,threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
assert not os.path.exists('/home'), 'real home mounted'
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        if b.get('tools'): C['sys']=json.dumps(b.get('system'),ensure_ascii=False)+json.dumps(b.get('messages'),ensure_ascii=False)
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ok'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
H='/tmp/h'; R='/tmp/r'
def env(): return {'HOME':H,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
G={'PATH':'/usr/bin:/bin','HOME':'/tmp','GIT_AUTHOR_NAME':'p','GIT_AUTHOR_EMAIL':'p@invalid','GIT_COMMITTER_NAME':'p','GIT_COMMITTER_EMAIL':'p@invalid'}
def git(cwd,*a): subprocess.run(['/usr/bin/git',*a],cwd=cwd,env=G,check=True,capture_output=True)
def session(cwd):
    C.clear()
    r=subprocess.run([exe,'-p','hi'],cwd=cwd,env=env(),capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL)
    m=re.findall(r'(/[^\s"`\\]*?memory[^\s"`\\]*/)',C.get('sys',''))
    return (m[0] if m else None), r
def reset():
    for d in (H,R,'/tmp/out'): shutil.rmtree(d,ignore_errors=True)
    os.makedirs(H+'/.claude'); os.makedirs(R+'/app/sub'); os.makedirs(R+'/app-2'); os.makedirs(R+'/plain/sub'); os.makedirs('/tmp/out')
    git(R+'/app','init','-q'); open(R+'/app/f','w').write('x'); git(R+'/app','add','f'); git(R+'/app','commit','-qm','i')
    git(R+'/app','worktree','add','-q',R+'/app-wt'); git(R+'/app','worktree','add','-q',R+'/app/.claude/worktrees/in'); os.makedirs(R+'/app/sub',exist_ok=True); git(R+'/app-2','init','-q')
def snap(*roots):
    out=[]
    for root in roots:
        for d,ds,fs in os.walk(root):
            for n in ds+fs:
                p=os.path.join(d,n)
                if os.path.islink(p): out.append(p+' -> '+os.readlink(p))
                elif os.path.isfile(p): out.append(p)
                elif not os.listdir(p): out.append(p+'/')
    return sorted(x for x in out if re.search(r'/projects/|^/tmp/out',x))
def short(x): return re.sub(r'[0-9a-f]{8}-[0-9a-f-]{27}','<uuid>',x).replace(H+'/.claude','~c')
print('=== 1. 記憶目錄位置')
reset()
os.symlink(R+'/app',R+'/app-link')
longd=R+'/'+'x'*120+'/'+'y'*120; os.makedirs(longd); os.makedirs(R+'/專案'); os.makedirs(R+'/筆記')
for d in ['app','app/sub','app-wt','app/.claude/worktrees/in','app-2','plain','plain/sub','app-link','專案','筆記']:
    m,r=session(f'{R}/{d}'); print(f'{d:28} -> {short(str(m))}'+('' if r.returncode==0 else f' rc={r.returncode} {r.stderr[:150]}'))
m,_=session(longd); print('long(>200)                   ->',short(str(m)))
print('dirs under projects:',sorted(os.listdir(H+'/.claude/projects')))
print('=== autoMemoryDirectory')
for layer,val in [('user','/tmp/out/mem'),('user','~/mymem'),('user','rel/mem'),('project','/tmp/out/mem-p'),('local','/tmp/out/mem-l'),('flag','/tmp/out/mem-f')]:
    reset(); cfg={'autoMemoryDirectory':val}; extra=[]
    if layer=='user': json.dump(cfg,open(H+'/.claude/settings.json','w'))
    elif layer=='project': os.makedirs(R+'/app/.claude',exist_ok=True); json.dump(cfg,open(R+'/app/.claude/settings.json','w'))
    elif layer=='local': os.makedirs(R+'/app/.claude',exist_ok=True); json.dump(cfg,open(R+'/app/.claude/settings.local.json','w'))
    if layer=='flag':
        C.clear(); r=subprocess.run([exe,'-p','hi','--settings',json.dumps(cfg)],cwd=R+'/app',env=env(),capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL); m=(re.findall(r'(/[^\s"`\\]*?mem[^\s"`\\]*/)',C.get('sys',''))or[None])[0]
    else:
        C.clear(); r=subprocess.run([exe,'-p','hi'],cwd=R+'/app',env=env(),capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL); m=(re.findall(r'(/[^\s"`\\]*?mem[^\s"`\\]*/)',C.get('sys',''))or[None])[0]
    print(f'{layer:8} {val:18} -> {short(str(m))}  err={r.stderr.strip()[:200]!r}')
def setup(pre=None,auto=None):
    reset()
    K={}
    for d in ['app','app/sub','app-wt','app-2']:
        if auto: json.dump({'autoMemoryDirectory':auto},open(H+'/.claude/settings.json','w'))
        m,_=session(f'{R}/{d}'); K[d]=m
    base=H+'/.claude/projects/'
    key=lambda d: base+re.sub(r'[^a-zA-Z0-9]','-',f'{R}/{d}')
    for k in {K['app'],K['app-2']}:
        os.makedirs(k+'topics',exist_ok=True)
        for f in ('MEMORY.md','a.md','topics/b.md','note.bin'): open(k+f,'w').write('m')
    if pre: pre(K,key)
    return K,key
def purge(tag,args,pre=None,auto=None,cwd=R):
    K,key=setup(pre,auto)
    before=snap(H+'/.claude','/tmp/out')
    dr=subprocess.run([exe,'purge',*args,'--dry-run'],cwd=cwd,env=env(),capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL)
    mid=snap(H+'/.claude','/tmp/out')
    r=subprocess.run([exe,'purge',*args,'-y'],cwd=cwd,env=env(),capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL)
    after=snap(H+'/.claude','/tmp/out')
    print(f'--- {tag}: purge {" ".join(args)}  dry_rc={dr.returncode} rc={r.returncode} dry_unchanged={before==mid}')
    print('  plan:',short(dr.stdout+dr.stderr).strip().replace('\n','\n        '))
    print('  REMOVED:',[short(x) for x in before if x not in after])
    print('  KEPT   :',[short(x) for x in after])
    if r.stderr.strip(): print('  stderr:',r.stderr.strip()[:300])
print('=== 2. purge 範圍')
purge('root',[R+'/app'])
purge('subdir',[R+'/app/sub'])
purge('worktree',[R+'/app-wt'])
purge('other-project',[R+'/app-2'])
purge('all',['--all'])
def orphan(K,key):
    os.makedirs(H+'/.claude/projects/-tmp-r-orphan/memory'); open(H+'/.claude/projects/-tmp-r-orphan/memory/MEMORY.md','w').write('m')
purge('orphan-memory-only path',[R+'/orphan'],orphan)
purge('all-with-orphan',['--all'],orphan)
def memonly(K,key):
    d=os.path.dirname(K['app'].rstrip('/'))
    for f in os.listdir(d):
        if f.endswith('.jsonl'): os.remove(d+'/'+f)
    c=json.load(open(H+'/.claude.json')); c.get('projects',{}).pop(R+'/app',None); json.dump(c,open(H+'/.claude.json','w'))
    if os.path.exists(H+'/.claude/history.jsonl'): os.remove(H+'/.claude/history.jsonl')
purge('root-with-memory-only',[R+'/app'],memonly)
print('=== 3. 連結')
def mk_out():
    os.makedirs('/tmp/out/t/topics'); 
    for f in ('MEMORY.md','topics/b.md','z'): open('/tmp/out/t/'+f,'w').write('m')
def lmem(K,key):
    mk_out(); m=K['app'].rstrip('/'); shutil.rmtree(m); os.symlink('/tmp/out/t',m)
def linner(K,key):
    mk_out(); os.symlink('/tmp/out/t/z',K['app']+'lfile'); os.symlink('/tmp/out/t',K['app']+'ldir')
def lkey(K,key):
    d=os.path.dirname(K['app'].rstrip('/')); shutil.move(d,'/tmp/out/key'); os.symlink('/tmp/out/key',d)
purge('memory-is-symlink',[R+'/app'],lmem)
purge('inner-symlinks',[R+'/app'],linner)
purge('key-is-symlink',[R+'/app'],lkey)
purge('all-key-is-symlink',['--all'],lkey)
purge('autoMemoryDirectory',[R+'/app'],None,'/tmp/out/mem')
purge('autoMemoryDirectory-all',['--all'],None,'/tmp/out/mem')
print('=== 4. 撞 key')
reset(); os.makedirs(R+'/專案'); os.makedirs(R+'/筆記')
m,_=session(R+'/專案'); session(R+'/筆記'); os.makedirs(m,exist_ok=True); open(m+'MEMORY.md','w').write('m')
for d in ('專案',):
    r=subprocess.run([exe,'purge',f'{R}/{d}','--dry-run'],cwd=R,env=env(),capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL); b=snap(H+'/.claude'); print(' plan:',short(r.stdout+r.stderr).strip().replace('\n','\n       '))
    r=subprocess.run([exe,'purge',f'{R}/{d}','-y'],cwd=R,env=env(),capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL); a=snap(H+'/.claude'); print(' rc',r.returncode,'REMOVED',[short(x) for x in b if x not in a],'KEPT',[short(x) for x in a])
sys.stdout.flush(); os._exit(0)
