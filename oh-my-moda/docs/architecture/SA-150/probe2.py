"""SA-150：模型切換 hooks。bwrap 斷網、假 HOME、loopback stub。"""
import json,os,re,subprocess,sys,threading,time,shlex
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; part=sys.argv[2]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); tag=self.path.split('/')[2]; c=C[tag]
        if 'count_tokens' not in self.path:
            last=json.dumps(b['messages'][-1])
            c['reqs'].append((b.get('model'),'ADDCTX' in json.dumps(b),b.get('max_tokens')))
        if c.get('fail') and c['fail'] in b.get('model',''):
            x=json.dumps({'type':'error','error':{'type':c.get('etype','overloaded_error'),'message':'x'}}).encode(); self.send_response(c.get('code',529)); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x); return
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':50000,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ok'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); srv.daemon_threads=True; threading.Thread(target=srv.serve_forever,daemon=True).start()
HOOK='''import json,sys,time
d=json.load(sys.stdin); n=sys.argv[1]; open(sys.argv[2],'a').write(json.dumps([n,d])+'\\n')
spec=json.loads(sys.argv[3])
time.sleep(spec.get('sleep',0))
if 'out' in spec: print(spec['out'] if isinstance(spec['out'],str) else json.dumps(spec['out']))
if 'err' in spec: print(spec['err'],file=sys.stderr)
sys.exit(spec.get('code',0))
'''
N=[0]
def setup(hooks,extra_settings=None):
    N[0]+=1; tag=f'{part}{N[0]}'; base=f'/tmp/{tag}'; h=base+'/h'; w=base+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w); C[tag]={'reqs':[]}
    open(base+'/hook.py','w').write(HOOK)
    hj={}
    for i,(ev,spec,opt) in enumerate(hooks):
        matcher=opt.pop('matcher',None); ent={'type':'command','command':f'/usr/bin/python3 -I {base}/hook.py {ev}#{i} {base}/log {shlex.quote(json.dumps(spec))}',**opt}
        g={'hooks':[ent]}
        if matcher is not None: g['matcher']=matcher
        hj.setdefault(ev,[]).append(g)
    json.dump({'hooks':hj,**(extra_settings or {})},open(h+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'projects':{w:{'hasTrustDialogAccepted':True}},'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/t/{tag}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'10' if part=='d' else '0'}
    return tag,base,w,env
def log(base):
    return [json.loads(l) for l in open(base+'/log')] if os.path.exists(base+'/log') else []
def brief(d):
    return {k:v for k,v in d.items() if k not in ('session_id','transcript_path','cwd','prompt_id','effort','context_window','hook_event_name','permission_mode')}
def cr(i,model): return {'type':'control_request','request_id':f'r{i}','request':{'subtype':'set_model','model':model}}
def um(t): return {'type':'user','message':{'role':'user','content':t}}
def sj(name,hooks,steps,args=(),settings=None,stub=None,show_payload=True):
    tag,base,w,env=setup(hooks,settings); C[tag].update(stub or {})
    p=subprocess.Popen([exe,'-p','--input-format','stream-json','--output-format','stream-json','--verbose',*args],cwd=w,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    lines=[]; 
    def rd():
        for l in p.stdout: lines.append(l)
    t=threading.Thread(target=rd,daemon=True); t.start()
    for s in steps:
        want=sum(1 for l in lines if '"type":"result"' in l or '"type":"control_response"' in l)+1
        p.stdin.write(json.dumps(s)+'\n'); p.stdin.flush()
        dl=time.time()+40
        while time.time()<dl and sum(1 for l in lines if '"type":"result"' in l or '"type":"control_response"' in l)<want: time.sleep(.1)
        time.sleep(.6)
    p.stdin.close()
    try: p.wait(30)
    except subprocess.TimeoutExpired: p.kill()
    t.join(5); err=p.stderr.read()
    out=[]
    for l in lines:
        m=json.loads(l)
        if m['type']=='control_response': out.append('ctl:'+json.dumps(m['response'],ensure_ascii=False)[:200])
        elif m['type']=='result': out.append('result:'+str(m.get('subtype'))+' '+str(m.get('result'))[:120])
        elif m['type']=='system' and m.get('subtype')!='init': out.append('sys:'+json.dumps({k:v for k,v in m.items() if k not in('uuid','session_id','type')},ensure_ascii=False)[:220])
        elif m['type']=='user': out.append('user:'+json.dumps(m['message']['content'],ensure_ascii=False)[:220])
    print(f'## {name} rc={p.returncode}')
    print('   reqs:',[(r[0],r[1]) for r in C[tag]['reqs']])
    for ev,d in log(base):
        print('   hook',ev,json.dumps(brief(d),ensure_ascii=False)[:420] if show_payload else '')
    for o in out: print('  ',o)
    if err.strip(): print('   err:',err.strip()[:300])
def pr(name,hooks,args,env_extra=None,stub=None,settings=None,cont=None):
    tag,base,w,env=setup(hooks,settings); C[tag].update(stub or {})
    r=None
    for a in args:
        r=subprocess.run([exe,'-p',*a],cwd=w,env=env,capture_output=True,text=True,timeout=240,stdin=subprocess.DEVNULL)
        if len(args)>1: print(f'   [{name}] run {a} rc={r.returncode} {r.stdout.strip()[:150]!r}')
        if cont: cont(w,env,base)
    print(f'## {name} rc={r.returncode} out={r.stdout.strip()[:200]!r} err={r.stderr.strip()[:200]!r}')
    print('   reqs:',[r_[0] for r_ in C[tag]['reqs']])
    for ev,d in log(base): print('   hook',ev,json.dumps(brief(d),ensure_ascii=False)[:600])
PP=[('PreModelSwitch',{},{}),('PostModelSwitch',{},{})]
def hs(**kw): return {'hookSpecificOutput':{'hookEventName':'PreModelSwitch',**kw}}
if part=='a':
    sj('set_model sonnet',list(PP),[um('one'),cr(1,'sonnet'),um('two')])
    sj('set_model 全名／同一模型／default',[('PreModelSwitch',{},{}),('PostModelSwitch',{},{})],[um('one'),cr(1,'claude-opus-5-6'),cr(2,'opus'),cr(3,'claude-haiku-5-5'),cr(4,'default'),um('two')])
    for label,spec in (('exit2',{'code':2,'err':'NOPE2'}),('deny',{'out':hs(permissionDecision='deny',permissionDecisionReason='RDENY')}),('ask',{'out':hs(permissionDecision='ask',permissionDecisionReason='RASK')}),('allow',{'out':hs(permissionDecision='allow')}),('decision-block',{'out':{'decision':'block','reason':'RBLOCK'}}),('continue-false',{'out':{'continue':False,'stopReason':'RSTOP'}}),('exit1',{'code':1,'err':'E1'}),('badjson',{'out':'{oops'}),('plain',{'out':'hello'}),('sysmsg+ctx',{'out':{'systemMessage':'SYSMSG',**hs(additionalContext='ADDCTX-pre')}}),('updatedInput',{'out':hs(permissionDecision='allow',updatedInput={'to_model':'claude-haiku-5-5'})})):
        sj('Pre '+label,[('PreModelSwitch',spec,{}),('PostModelSwitch',{},{})],[um('one'),cr(1,'sonnet'),um('two')],show_payload=False)
    sj('Pre timeout',[('PreModelSwitch',{'sleep':5},{'timeout':2}),('PostModelSwitch',{},{})],[um('one'),cr(1,'sonnet'),um('two')],show_payload=False)
    sj('Pre onFailure=block exit1',[('PreModelSwitch',{'code':1},{'onFailure':'block'})],[um('one'),cr(1,'sonnet'),um('two')],show_payload=False)
    sj('deny+allow',[('PreModelSwitch',{'out':hs(permissionDecision='allow')},{}),('PreModelSwitch',{'out':hs(permissionDecision='deny',permissionDecisionReason='D')},{})],[cr(1,'sonnet'),um('two')],show_payload=False)
    sj('ask+allow',[('PreModelSwitch',{'out':hs(permissionDecision='allow')},{}),('PreModelSwitch',{'out':hs(permissionDecision='ask',permissionDecisionReason='A')},{})],[cr(1,'sonnet'),um('two')],show_payload=False)
    for label,out in (('decision-block',{'decision':'block','reason':'PB'}),('ctx+sysmsg',{'systemMessage':'PSYS','hookSpecificOutput':{'hookEventName':'PostModelSwitch','additionalContext':'ADDCTX-post'}}),('continue-false',{'continue':False,'stopReason':'PS'})):
        sj('Post '+label,[('PostModelSwitch',{'out':out},{})],[um('one'),cr(1,'sonnet'),um('two')],show_payload=False)
if part=='b':
    ms=['','*','claude-sonnet-5-6','sonnet','claude-sonnet.*','claude-opus.*','claude-opus-5-6','control','sdk','user','slash_command','model_command']
    sj('matcher',[('PreModelSwitch',{},{'matcher':m}) for m in ms],[cr(1,'sonnet')],show_payload=False); print('   matcher 索引',dict(enumerate(ms)))
    ifs=['Bash(*)','PreModelSwitch','zzz','']
    sj('if',[('PreModelSwitch',{},{'if':v}) for v in ifs],[cr(1,'sonnet')],show_payload=False); print('   if 索引',dict(enumerate(ifs)))
    pr('-p /model',list(PP),[['/model sonnet']])
    pr('-p --model 啟動',list(PP),[['hi','--model','sonnet']])
    pr('--fallback-model 529',list(PP),[['hi','--model','opus','--fallback-model','sonnet']],stub={'fail':'opus'})
    pr('404 not_found + fallback',list(PP),[['hi','--model','opus','--fallback-model','sonnet']],stub={'fail':'opus','code':404,'etype':'not_found_error'})
    SS=[('SessionStart',{},{}),*PP]
    pr('resume 同模型',[('SessionStart',{},{}),*PP],[['hi','--model','sonnet'],['again','--continue','--model','sonnet']])
    pr('resume 換模型',[('SessionStart',{},{}),*PP],[['hi','--model','sonnet'],['again','--continue','--model','haiku']])
    pr('resume 不帶 --model',[('SessionStart',{},{}),*PP],[['hi','--model','sonnet'],['again','--continue']])
    pr('fork',[('SessionStart',{},{})],[['hi'],['again','--continue','--fork-session']])
    def age(w,env,base):
        for root,_,fs in os.walk(env['HOME']+'/.claude/projects'):
            for f in fs:
                if f.endswith('.jsonl'):
                    p=os.path.join(root,f); s=open(p).read()
                    s=re.sub(r'"timestamp":"\d{4}-\d\d-\d\d',lambda m:'"timestamp":"2026-12-30',s); open(p,'w').write(s); t=time.time()-2*86400; os.utime(p,(t,t))
    pr('resume 閒置兩天',[('SessionStart',{},{})],[['hi'],['again','--continue']],cont=age)
if part=='c':
    def T(*a,env=None): return subprocess.run(['/usr/bin/tmux','-S','/tmp/tm',*a],capture_output=True,text=True,env=env).stdout
    def tui(name,hooks,keys,settings=None,args=()):
        tag,base,w,env=setup(hooks,settings)
        T('kill-server')
        T('new-session','-d','-s','s','-x','200','-y','50','-c',w,shlex.join([exe,'--permission-mode','default',*args]),env=env)
        time.sleep(4); print(f'## TUI {name}',flush=True)
        for k,wait,show in keys:
            if k.startswith('='): T('send-keys','-t','s','-l',k[1:])
            elif k: T('send-keys','-t','s',k)
            time.sleep(wait)
            if show:
                sc=[l.rstrip() for l in T('capture-pane','-p','-t','s').splitlines() if l.strip()]
                print(f'   --- after {k!r}\n'+'\n'.join('   | '+l[:180] for l in sc[-14:]))
        print('   reqs:',[r[0] for r in C[tag]['reqs']])
        for ev,d in log(base): print('   hook',ev,json.dumps(brief(d),ensure_ascii=False)[:600])
    say=lambda t:[('='+t,1,False),('Enter',3,False)]
    cmd=lambda t,show=True:[('='+t,1,False),('Enter',3,show)]
    tui('/model sonnet（先有一回合）',list(PP),say('hi')+cmd('/model sonnet')+say('two'))
    tui('/model 同一模型',list(PP),say('hi')+cmd('/model opus'))
    ask=[('PreModelSwitch',{'out':hs(permissionDecision='ask',permissionDecisionReason='RASK')},{}),('PostModelSwitch',{},{})]
    tui('ask → Enter',list(ask),say('hi')+cmd('/model sonnet')+[('Enter',3,True)]+say('two'))
    tui('ask → Esc',list(ask),say('hi')+cmd('/model sonnet')+[('Escape',3,True)]+say('two'))
    tui('deny',[('PreModelSwitch',{'out':hs(permissionDecision='deny',permissionDecisionReason='RDENY')},{}),('PostModelSwitch',{},{})],say('hi')+cmd('/model sonnet')+say('two'))
    for k in ('Escape','C-c'):
        tui(f'慢 hook 時按 {k}',[('PreModelSwitch',{'sleep':8},{}),('PostModelSwitch',{},{})],say('hi')+[('=/model sonnet',1,False),('Enter',2,True),(k,8,True)]+say('two'))
    tui('/model 選單',list(PP),[('=/model',1,False),('Enter',3,True),('Down',1,False),('Enter',3,True),('Enter',2,True)])
if part=='d':
    pr('529×N + --fallback-model（重試 10）',list(PP),[['hi','--model','opus','--fallback-model','sonnet','--output-format','stream-json','--verbose']],stub={'fail':'opus'})
    deny=[('PreModelSwitch',{'out':hs(permissionDecision='deny',permissionDecisionReason='RDENY')},{}),('PostModelSwitch',{},{})]
    pr('529 fallback + Pre deny',list(deny),[['hi','--model','opus','--fallback-model','sonnet']],stub={'fail':'opus'})
if part=='e':
    for label,dec in (('ask','ask'),('deny','deny')):
        pr('-p /model '+label,[('PreModelSwitch',{'out':hs(permissionDecision=dec,permissionDecisionReason='R'+dec)},{})],[['/model sonnet']])
    pr('-p /model exit1',[('PreModelSwitch',{'code':1},{})],[['/model sonnet']])
    sj('deny+ask',[('PreModelSwitch',{'out':hs(permissionDecision='ask',permissionDecisionReason='A')},{}),('PreModelSwitch',{'out':hs(permissionDecision='deny',permissionDecisionReason='D')},{})],[cr(1,'sonnet')],show_payload=False)
    sj('timeout 未設 onFailure，只有 Post',[('PostModelSwitch',{'sleep':5},{'timeout':2})],[um('one'),cr(1,'sonnet'),um('two')],show_payload=False)
os._exit(0)
