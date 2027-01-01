"""SA-420 補測：背景子代理權限詢問（Ctrl+C、順序、切 auto、詢問中改檔）。bwrap 斷網、loopback stub、假金鑰。"""
import json,os,shlex,subprocess,sys,threading,time,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; which=sys.argv[2]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def send(self,x,t='text/event-stream'):
        self.send_response(200); self.send_header('content-type',t); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
    def do_HEAD(self): self.send(b'','text/plain')
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        if 'count_tokens' in self.path: return self.send(b'{"input_tokens":1}','application/json')
        first=json.dumps(b['messages'][0]); m=json.dumps(b['messages']); sysm=json.dumps(b.get('system'))
        names=[t['name'] for t in b.get('tools',[])]
        if 'security monitor' in (sysm+m).lower() and '<block>' in sysm+m:
            C['cls']+=1; act=('text','<block>no</block>'); who='cls'
        elif names and 'CHILDGO' in first and 'MAINGO' not in first: who='child'
        elif names and 'MAINGO' in first: who='main'
        else: who='side'; act=('text','side')
        if who in ('child','main'):
            last=b['messages'][-1]['content']
            for x in last if isinstance(last,list) else []:
                if x.get('type')=='tool_result': C['log'].append((who,round(time.time()-C['t0'],1),x.get('is_error',False),json.dumps(x.get('content'),ensure_ascii=False)[:230]))
                if x.get('type')=='text' and '<task-notification>' in x.get('text',''): C['log'].append((who,'note',re.sub(r'\s+',' ',x['text'])[:400]))
            if isinstance(last,str) and '<task-notification>' in last: C['log'].append((who,'note',re.sub(r'\s+',' ',last)[:400]))
            seq=C[who]; n=C['n'+who]; C['n'+who]+=1
            if who=='child' and n==1: C['log'].append(('childraw',[(mm['role'],[(y.get('type'),str(y.get('content') or y.get('text') or y.get('input'))[:200]) for y in mm['content']] if isinstance(mm['content'],list) else str(mm['content'])[:60]) for mm in b['messages']]))
            delay,act=seq[n] if n<len(seq) else (0,('text',f'{who}-T{n+1}'))
            time.sleep(delay)
        blk={'type':'text','text':''} if act[0]=='text' else {'type':'tool_use','id':f'toolu_{who}_{C["n"+who]}','name':act[0],'input':{}}
        d={'type':'text_delta','text':act[1]} if act[0]=='text' else {'type':'input_json_delta','partial_json':json.dumps(act[1])}
        msg={'id':f'msg_{who}_{time.time_ns()}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}
        try:
            if not b.get('stream'):
                return self.send(json.dumps(dict(msg,content=[{'type':'text','text':act[1]}],stop_reason='end_turn')).encode(),'application/json')
            ev=[('message_start',{'message':msg}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn' if act[0]=='text' else 'tool_use'},'usage':{'output_tokens':1}}),('message_stop',{})]
            self.send(''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode())
        except Exception: pass
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
class T:
    def __init__(s,tag,main,child,args=(),auto=False,files={}):
        s.tag=tag; h=f'/tmp/p/{tag}/h'; w=f'/tmp/p/{tag}/w'; s.w=w; s.h=h; os.makedirs(w); os.makedirs(h+'/.claude')
        for f,c in files.items(): open(f'{w}/{f}','w').write(c)
        sub=lambda seq:[(d,(a[0],{k:(v.replace('@W',w) if isinstance(v,str) else v) for k,v in a[1].items()} if isinstance(a[1],dict) else a[1])) for d,a in seq]
        json.dump({'skipAutoPermissionPrompt':True},open(h+'/.claude/settings.json','w'))
        json.dump({'hasCompletedOnboarding':True,'theme':'dark','customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]],'rejected':[]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
        C.clear(); C.update(main=sub(main),child=sub(child),nmain=0,nchild=0,ncls=0,nside=0,cls=0,log=[],t0=time.time())
        s.env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
        if not auto: s.env['CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC']='1'
        a=[exe,'--model','claude-opus-5-5','--permission-mode','default','--allowedTools','Bash(sleep:*)',*args]
        s.tm('new-session','-d','-x','120','-y','48','-c',w,shlex.join(['env','-i',*[f'{k}={v}' for k,v in s.env.items()],*a])); time.sleep(6)
        C['t0']=time.time(); s.tm('send-keys','-l','MAINGO'); time.sleep(0.5); s.tm('send-keys','Enter')
    def tm(s,*x): return subprocess.run(['tmux','-u','-S',s.h+'/t.sock','-f','/dev/null',*x],env=getattr(s,'env',None),capture_output=True,text=True).stdout
    def lines(s): return [x.rstrip() for x in s.tm('capture-pane','-p').split('\n') if x.strip() and not x.startswith(('▔','───','╌'))]
    def wait(s,pat,t=25):
        end=time.time()+t
        while time.time()<end:
            L=s.lines()
            if any("We're changing auto mode" in l for l in L): s.tm('send-keys','Enter'); time.sleep(2); continue
            if any(pat in l for l in L): return True
            time.sleep(0.7)
        return False
    def shot(s,label,n=16):
        print(f'--- {s.tag}:{label} t={round(time.time()-C["t0"],1)}'); print('\n'.join(l[:150] for l in s.lines()[-n:]),flush=True)
    def key(s,*k,w=3):
        for x in k: s.tm('send-keys',x); time.sleep(0.6)
        time.sleep(w)
    def end(s):
        alive=bool(s.tm('list-sessions').strip()); s.tm('kill-server')
        print(f'=== {s.tag} alive={alive} main_reqs={C["nmain"]} child_reqs={C["nchild"]} classifier={C["cls"]} files={ {f:open(s.w+"/"+f).read()[:80] for f in sorted(os.listdir(s.w)) if os.path.isfile(s.w+"/"+f)} }')
        for e in C['log']: print('   LOG',e)
        sys.stdout.flush()
def ag(bg=True): return (0,('Agent',{'description':'d1','prompt':'CHILDGO','subagent_type':'general-purpose','run_in_background':bg}))
def bash(c,d=0): return (d,('Bash',{'command':c}))
def text(t,d=0): return (d,('text',t))
ASK='Do you want'
def q1():
    for tag,keys in (('ctrlc-idle',['C-c']),('esc-idle',['Escape']),('no-idle',['3'])):
        t=T(tag,[ag(),text('MAIN-DONE')],[bash('touch kidfile',2),text('CHILD-DONE')]); t.wait(ASK); t.shot('prompt'); t.key(*keys,w=5); t.shot('after')
        t.key('C-l',w=4); t.shot('later',8); t.end()
    for tag,keys in (('ctrlc-mainbusy',['C-c']),('esc-mainbusy',['Escape'])):
        t=T(tag,[ag(),bash('sleep 20'),text('MAIN-DONE')],[bash('touch kidfile',2),text('CHILD-DONE')]); t.wait(ASK); t.shot('prompt'); t.key(*keys,w=5); t.shot('after')
        time.sleep(18); t.shot('later',12); t.end()
def q2():
    for tag,md,cd in (('order-child-first',6,1),('order-main-first',1,6),('order-near-main-first',3,3.6),('order-near-child-first',3.6,3)):
        t=T(tag,[ag(),bash('touch mainfile',md),text('MAIN-DONE')],[bash('touch kidfile',cd),text('CHILD-DONE')]); t.wait(ASK); t.shot('first'); time.sleep(8); t.shot('both-pending'); t.key('1',w=4); t.shot('after-first-yes'); t.key('1',w=4); t.shot('after-second-yes',10); t.end()
def q3():
    for tag,auto in (('mode-auto',True),('mode-noauto',False)):
        t=T(tag,[ag(),text('MAIN-T2'),bash('touch mainfile2'),text('MAIN-DONE')],[bash('touch kidfile',2),bash('touch kidfile2',1),text('CHILD-DONE')],auto=auto)
        t.wait(ASK); t.shot('prompt',20); t.key('BTab',w=4); t.shot('after-shift-tab',20); t.end()
def q4():
    for who in ('main','child'):
        for kind,change in (('edit','none'),('edit','other'),('edit','target'),('write','none'),('write','other')):
            f='@W/a.txt'
            ops=[(0,('Read',{'file_path':f})),((0,('Edit',{'file_path':f,'old_string':'OLD','new_string':'NEW'})) if kind=='edit' else (0,('Write',{'file_path':f,'content':'MODEL\n'}))),text('DONE')]
            m,c=(ops,[]) if who=='main' else ([ag(),text('MAIN-DONE')],ops)
            t=T(f'chg-{who}-{kind}-{change}',m,c,files={'a.txt':'OLD\nkeep\n'}); ok=t.wait(ASK)
            time.sleep(1)
            if change!='none': open(t.w+'/a.txt','w').write('OLD\nEXTERNAL\n' if change=='other' else 'GONE\nEXTERNAL\n')
            print(f'asked={ok}'); t.key('1',w=4)
            again=any(ASK in l for l in t.lines()); print('asked_again=',again)
            t.shot('after',12); t.end()
def q8():
    sets={'new':['created']} or {'edit':['none','target','deleted','link-in','link-out'],'write':['none','other','deleted','link-in','link-out'],'new':['none','created','link-out']}
    for who in sys.argv[3:]:
        for kind,changes in sets.items():
            for change in changes:
                f='@W/a.txt'
                if kind=='edit': ops=[(0,('Read',{'file_path':f})),(0,('Edit',{'file_path':f,'old_string':'OLD','new_string':'NEW'})),text('DONE')]
                elif kind=='write': ops=[(0,('Read',{'file_path':f})),(0,('Write',{'file_path':f,'content':'MODEL\n'})),text('DONE')]
                else: ops=[(0,('Write',{'file_path':f,'content':'MODEL\n'})),text('DONE')]
                m,c=(ops,[]) if who=='main' else ([ag(),text('MAIN-DONE')],ops)
                t=T(f'{who}-{kind}-{change}',m,c,files={} if kind=='new' else {'a.txt':'OLD\nkeep\n'}); ok=t.wait(ASK); time.sleep(1)
                p=t.w+'/a.txt'; link=None
                if change in ('other','created'): open(p,'w').write('OLD\nEXTERNAL\n')
                elif change=='target': open(p,'w').write('GONE\nEXTERNAL\n')
                elif change=='deleted': os.remove(p)
                elif change.startswith('link'):
                    link=t.w+'/b.txt' if change=='link-in' else f'/tmp/p/{t.tag}/outside.txt'
                    open(link,'w').write('OLD\nkeep\n' if kind!='new' else 'LINKTARGET\n')
                    if os.path.exists(p): os.remove(p)
                    os.symlink(link,p)
                print(f'asked={ok}'); t.key('1',w=4)
                L=t.lines(); again=any(ASK in l for l in L); print('asked_again=',again)
                if again: t.shot('again',14)
                print('STATE',t.tag,'a_is_link=',os.path.islink(p),'a=',repr(open(p).read()) if os.path.exists(p) else None,'link_target=',repr(open(link).read()) if link and os.path.exists(link) else None)
                t.end()
def q9():
    for i in range(2):
        t=T(f'switch-ctl-yes-{i}',[ag(),text('MAIN-T2'),bash('touch mainfile2'),text('MAIN-DONE')],[bash('touch kidfile',2),bash('touch kidfile2',1),text('CHILD-DONE')],auto=True)
        if not t.wait(ASK): t.key('Enter',w=2); t.wait(ASK)
        t.shot('prompt',8); t.key('1',w=4); t.shot('after-yes1',9); t.wait(ASK,8); t.key('1',w=5)
        t.tm('send-keys','-l','next please'); t.key('Enter',w=8); t.shot('main-turn2',12); t.end()
globals()[which]()
os._exit(0)
