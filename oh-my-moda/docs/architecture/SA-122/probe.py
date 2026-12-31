"""SA-122：PreSkillShellCommand。bwrap 內、假 HOME、loopback stub。"""
import json,os,shutil,subprocess,sys,threading,time,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; C={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            m=json.dumps(b['messages'],ensure_ascii=False); C['msgs'].append(m)
            sub='CHILDGO' in json.dumps(b['messages'][0]) and 'GOMAIN' not in m
            if C['via']=='tool' and 'tool_result' not in m: call=('Skill',{'skill':C['name']})
            elif C['via']=='sub' and not sub and 'tool_result' not in m: call=('Agent',{'description':'d','prompt':'CHILDGO','subagent_type':'ag'})
        blk={'type':'tool_use','id':'t1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ok'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
HOOK='''import json,sys,time,os
d=sys.stdin.read(); open('/tmp/w/log','a').write('HOOK '+d.strip()+'\\n')
b=json.load(open('/tmp/w/beh.json'))
sel=b.get('only')
if sel and sel not in json.loads(d).get('command',d): sys.exit(0)
time.sleep(b.get('sleep',0)); sys.stdout.write(b.get('out','')); sys.stderr.write(b.get('err','')); sys.exit(b.get('rc',0))
'''
def run(tag,beh={},matcher=None,hk=None,allowed=True,perm=None,via='slash',body=None,layer='user',trust=True,extra=None,show=False,events=False):
    shutil.rmtree('/tmp/w',ignore_errors=True); shutil.rmtree('/tmp/h',ignore_errors=True)
    for d in ('/tmp/w/.claude/skills/s1','/tmp/w/.claude/commands','/tmp/w/.claude/agents','/tmp/h/.claude','/tmp/w/.git'): os.makedirs(d)
    subprocess.run(['/usr/bin/git','init','-q','/tmp/w'])
    body=body or 'X= !`/tmp/w/cmd.sh one`\n'
    open('/tmp/w/cmd.sh','w').write('#!/usr/bin/bash\necho $1 >>/tmp/w/log; echo OUT-$1\n'); os.chmod('/tmp/w/cmd.sh',0o755)
    fm='---\nname: s1\ndescription: d\n'+('allowed-tools: Bash(/tmp/w/cmd.sh:*)\n' if allowed else '')+'---\n'
    open('/tmp/w/.claude/skills/s1/SKILL.md','w').write(fm+body)
    open('/tmp/w/.claude/commands/c1.md','w').write(('---\nallowed-tools: Bash(/tmp/w/cmd.sh:*)\n---\n')+body)
    open('/tmp/w/.claude/agents/ag.md','w').write('---\nname: ag\ndescription: d\nskills: [s1]\n---\nagent\n')
    plug='/tmp/w/plug'; os.makedirs(plug+'/.claude-plugin'); os.makedirs(plug+'/skills/s2'); json.dump({'name':'pl','version':'1.0.0'},open(plug+'/.claude-plugin/plugin.json','w'))
    open(plug+'/skills/s2/SKILL.md','w').write(fm.replace('name: s1','name: s2')+body)
    open('/tmp/w/hook.py','w').write(HOOK); json.dump(beh,open('/tmp/w/beh.json','w'))
    entry={'hooks':[hk or {'type':'command','command':'/usr/bin/python3 -I /tmp/w/hook.py','timeout':3}]}
    if matcher is not None: entry['matcher']=matcher
    hooks={'PreSkillShellCommand':[entry]}
    if events:
        for e in ('UserPromptSubmit','UserPromptExpansion','PreToolUse','PermissionRequest','PermissionDenied','PostToolUse'): hooks[e]=[{'hooks':[{'type':'command','command':f'echo EVENT {e} >>/tmp/w/log'}]}]
    st={'hooks':hooks}
    if perm: st['permissions']=perm
    if extra: st.update(extra)
    if layer=='user': json.dump(st,open('/tmp/h/.claude/settings.json','w'))
    else: json.dump(st,open('/tmp/w/.claude/settings.json','w'))
    json.dump({'projects':{'/tmp/w':{'hasTrustDialogAccepted':trust}}},open('/tmp/h/.claude.json','w'))
    name={'plugin':'pl:s2','cmd':'c1'}.get(via,'s1')
    C.clear(); C.update(msgs=[],via='slash' if via in('slash','plugin','cmd') else via,name='s1')
    prompt={'tool':'go','sub':'GOMAIN'}.get(via,'/'+name)
    env={'HOME':'/tmp/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    a=[exe,'-p',prompt]+(['--plugin-dir',plug] if via=='plugin' else [])
    r=subprocess.run(a,cwd='/tmp/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    log=open('/tmp/w/log').read().split('\n') if os.path.exists('/tmp/w/log') else []
    hookn=sum(l.startswith('HOOK') for l in log); ran=[l for l in log if l in('one','two')]
    allm=' '.join(C['msgs']); seg=sorted(set(re.findall(r'X= (?:[^"\\]|\\.){0,160}',allm)))
    print(f"{tag:22} hook={hookn} ran={ran} rc={r.returncode} reqs={len(C['msgs'])} body={seg[:2]} out={r.stdout.strip()[:220]!r} err={r.stderr.strip()[:220]!r}",flush=True)
    if show: print('\n'.join('   '+l[:900] for l in log if l))
def J(**k): return json.dumps(k)
def H(**k): return J(hookSpecificOutput=dict(hookEventName='PreSkillShellCommand',**k))
two='X= !`/tmp/w/cmd.sh one` Y= !`/tmp/w/cmd.sh two`\n'
run('capture',show=True)
for v in ('tool','plugin','cmd','sub'): run('via-'+v,via=v,show=True)
run('order',events=True,show=True); run('order-tool',via='tool',events=True,show=True)
run('two-capture',body=two,show=True); run('two-deny-2nd',{'rc':2,'err':'NO','only':'cmd.sh two'},body=two,show=True)
run('two-deny-1st',{'rc':2,'err':'NO','only':'cmd.sh one'},body=two)
for tag,beh in [('exit2',{'rc':2,'err':'REASON2'}),('exit1',{'rc':1,'err':'E1'}),('exit3-json-deny',{'rc':1,'out':H(permissionDecision='deny',permissionDecisionReason='R')}),('pd-deny',{'out':H(permissionDecision='deny',permissionDecisionReason='WHYDENY')}),('pd-allow',{'out':H(permissionDecision='allow')}),('pd-ask',{'out':H(permissionDecision='ask',permissionDecisionReason='WHYASK')}),('pd-defer',{'out':H(permissionDecision='defer')}),('decision-block',{'out':J(decision='block',reason='WHYBLOCK')}),('decision-approve',{'out':J(decision='approve')}),('continue-false',{'out':J(**{'continue':False,'stopReason':'STOPR'})}),('updatedInput',{'out':H(permissionDecision='allow',updatedInput={'command':'/tmp/w/cmd.sh two'})}),('plain-text',{'out':'hello'}),('bad-json',{'out':'{oops'}),('wrong-event',{'out':J(hookSpecificOutput={'hookEventName':'PreToolUse','permissionDecision':'deny'})}),('timeout',{'sleep':8})]:
    run(tag,beh)
    run(tag+'-tool',beh,via='tool') if tag in ('exit2','pd-deny','timeout','exit1','continue-false') else None
run('spawn-fail',hk={'type':'command','command':'/nonexistent/x'})
run('onFailure-block',{'rc':1},hk={'type':'command','command':'/usr/bin/python3 -I /tmp/w/hook.py','onFailure':'block'})
run('timeout-onFail',{'sleep':8},hk={'type':'command','command':'/usr/bin/python3 -I /tmp/w/hook.py','timeout':2,'onFailure':'block'})
for m in ('','*','s1','Skill','Bash','echo','echo .*','/tmp/w/cmd.sh one','.*cmd.*','Bash(/tmp/w/cmd.sh:*)','nomatch','pl:s2'): run('matcher:'+m,matcher=m)
for m in ('s1','Bash','s2','pl:s2'): run('plugin-matcher:'+m,matcher=m,via='plugin')
for c in ('Bash(/tmp/w/cmd.sh *)','Bash(zzz *)','Skill(s1)'): run('if:'+c,hk={'type':'command','command':'/usr/bin/python3 -I /tmp/w/hook.py','if':c})
run('type-prompt',hk={'type':'prompt','prompt':'deny everything $ARGUMENTS'}); run('type-agent',hk={'type':'agent','prompt':'x'})
run('noallowed-nohookout',allowed=False); run('noallowed-hookallow',{'out':H(permissionDecision='allow')},allowed=False)
run('noallowed-hookallow-tool',{'out':H(permissionDecision='allow')},allowed=False,via='tool')
run('perm-deny',perm={'deny':['Bash(/tmp/w/cmd.sh:*)']}); run('perm-ask',perm={'ask':['Bash(/tmp/w/cmd.sh:*)']}); run('skill-deny',perm={'deny':['Skill(s1)']},via='tool')
run('disableAllHooks',{'rc':2},extra={'disableAllHooks':True}); run('disableSkillShell',{'rc':2},extra={'disableSkillShellExecution':True})
run('project-trusted',{'rc':2},layer='project'); run('project-untrusted',{'rc':2},layer='project',trust=False)
os._exit(0)
