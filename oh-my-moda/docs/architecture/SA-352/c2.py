def raw(tag):
    b=[b for b in C.get('reqs',[]) if 'tools' in b][0]
    print('   RAW',json.dumps([{'role':m['role'],'content':[{k:(v[:60] if isinstance(v,str) else v) for k,v in x.items()} for x in m['content']] if isinstance(m['content'],list) else m['content'][:60]} for m in b['messages']],ensure_ascii=False)[:2500])
def transcript():
    for f in glob.glob(H+'/.claude/projects/*/*.jsonl'):
        for l in open(f):
            j=json.loads(l)
            if j.get('type')=='user': print('   TR',json.dumps({k:j[k] for k in ('isMeta','origin','promptSource') if k in j}),json.dumps(j['message']['content'])[:120])
run('raw-multi','/mcp__s__multi',show=False); raw('m'); transcript()
run('raw-basic','/mcp__s__p x',show=False); raw('b'); transcript()
def hang(extra):
    setup(); C.clear(); t=time.time()
    try:
        r=subprocess.run([exe,'-p','/mcp__s__hang','--mcp-config',H+'/mcp.json','--strict-mcp-config'],cwd=W,env=ENV(extra),capture_output=True,timeout=130,stdin=subprocess.DEVNULL,text=True)
        print('## hang',extra,r.returncode,repr(r.stdout[:200]),'secs',int(time.time()-t),'reqs',len(C.get('reqs',[])))
    except subprocess.TimeoutExpired: print('## hang',extra,'still waiting after 130s reqs',len(C.get('reqs',[])))
hang({'MCP_TOOL_TIMEOUT':'3000','MCP_TIMEOUT':'3000'}); hang({})
run('die','/mcp__s__die',show=False)
run('dot-prompt','/mcp__s__a_b',show=False); run('dot-prompt-raw','/mcp__s__a.b',show=False)
run('ups-block','/mcp__s__p q',show=False,settings={'hooks':{}}) 
def blockrun(ev):
    setup(); C.clear()
    st=json.load(open(H+'/.claude/settings.json')); st['hooks'][ev]=[{'hooks':[{'type':'command','command':'echo NOPE >&2; exit 2'}]}]; json.dump(st,open(H+'/.claude/settings.json','w'))
    r=subprocess.run([exe,'-p','/mcp__s__p q','--mcp-config',H+'/mcp.json','--strict-mcp-config'],cwd=W,env=ENV({}),capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    print('## block',ev,r.returncode,repr(r.stdout[:300]),repr(r.stderr[:200]),'reqs',len(C.get('reqs',[])),'get',read(W+'/mcp.log').count('prompts/get'))
blockrun('UserPromptSubmit'); blockrun('UserPromptExpansion')
def projrun(tag,st=None):
    setup(settings=st); C.clear()
    shutil.copy(H+'/mcp.json',W+'/.mcp.json')
    r=subprocess.run([exe,'-p','/mcp__s__p q'],cwd=W,env=ENV({}),capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    print('## proj',tag,r.returncode,repr(r.stdout[:200]),'spawned',os.path.exists(W+'/mcp.log'),'reqs',len(C.get('reqs',[])),'get',read(W+'/mcp.log').count('prompts/get'))
projrun('unapproved'); projrun('rejected',{'disabledMcpjsonServers':['s']}); projrun('enabled',{'enableAllProjectMcpServers':True})
tui('missing',['=/mcp__s__p','Enter','W3','SNAP'])
tui('err',['=/mcp__s__err','Enter','W3','SNAP'])
tui('unknown',['=/mcp__s__nope','Enter','W4','SNAP'])
tui('menu',['=/mcp__s','W2','SNAP'])
tui('empty',['=/mcp__s__empty','Enter','W4','SNAP'])
tui('hang-esc',['=/mcp__s__hang','Enter','W5','SNAP','Escape','W3','SNAP'])
tui('connecting',['=/mcp__s__p q','Enter','W1','SNAP','W9','SNAP'],mode='slow')
tui('submitted',['=/mcp__s__p q','Enter','W4','SNAP'])
