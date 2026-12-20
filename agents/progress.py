"""Staged and per-commit progress policy. No product assertions."""
import re, subprocess, sys
from collections import Counter


def git(*args):
    return subprocess.check_output(['git',*args],text=True).strip()


def require(ok,reason):
    if not ok:
        sys.exit('progress: '+reason)


def blob(rev,path):
    if rev is None:
        return b''
    p=subprocess.run(['git','show',rev+':'+path],capture_output=True)
    require(p.returncode==0,'missing '+path)
    return p.stdout


def check(before,after):
    changes={}
    for name in ['README.md','agents/BOARD.md','agents/WORKLOG.md']:
        old,new=blob(before,name),blob(after,name)
        require(new.strip() and old!=new, 'update '+name)
        changes[name]=(old,new)
    old,new=changes['agents/WORKLOG.md']
    require(new.startswith(old),'worklog must be append-only')
    prefix,*entries=re.split(r'^## ',new[len(old):].decode(),flags=re.M)
    require(not prefix.strip() or (not old and prefix.strip()=='# Engineering record'),'unexpected worklog prefix')
    key=r'(\d{4}-\d\d-\d\d · [A-Z]\d+\.\d+)'
    prev,now=(s.decode() for s in changes['README.md'])
    def progress(s):
        return Counter(re.findall(r'^- '+key+r' — (.+)$',s.partition('## Progress\n')[2],re.M))
    added=progress(now)-progress(prev)
    required=Counter()
    for (k,line),count in added.items():
        required[k]+=count
    require(entries and required,'append dated progress and worklog')
    row=r'^- \[([ x])\] ([A-Z]\d+\.\d+) · (\w+) · '
    def roadmap_text(s):
        return s.split('## Live roadmap\n',1)[-1].partition('## Progress\n')[0]
    roadmap=roadmap_text(now)
    ids=re.findall(row,roadmap,re.M)
    candidates=re.findall(r'^[ \t]*[-*+][ \t]*\[',roadmap,re.M)
    require(len(ids)==len(candidates),'malformed roadmap checkbox')
    labels={i for _,i,_ in ids}
    missing={i for _,i,_ in re.findall(row,roadmap_text(prev),re.M)}-labels
    require(not missing,'missing roadmap IDs: '+', '.join(sorted(missing)))
    require(len(ids)==len(labels),'duplicate roadmap ID')
    parents=dict(re.findall(r'^### ([A-Z]\d+) · .+ · (\w+)$',roadmap,re.M))
    states=('active','ready','blocked','deferred','unverified','done')
    for mark,i,state in ids:
        require(state in states and (mark=='x')==(state=='done'),'checkbox '+i)
        require(i.split('.')[0] in parents,'missing parent '+i)
    for parent,state in parents.items():
        children=[v for _,i,v in ids if i.startswith(parent+'.')]
        require(state in states and children and (state=='done')==all(v=='done' for v in children),'parent status '+parent)
    board=set(re.findall(r'(?<![\w.])[A-Z]\d+\.\d+\b(?!\.\d)',changes['agents/BOARD.md'][1].decode()))
    for entry in entries:
        m=re.match(key+r' · [^\n]+ · [^\n]+ · (active|paused|blocked|done)\n',entry)
        require(m,'log header')
        k=m[1]; ident=k.split(' · ')[1];required[k]-=1
        require(ident in labels and ident in board,'unknown or unlisted ID '+ident)
        fields=['Work','Evidence','Blockers','Next']
        require(len(entry[m.end():].rstrip().splitlines())==len(fields),'unexpected worklog content')
        for field in fields:
            require(re.search(r'^- '+field+r': [^\s].*$',entry,re.M),'missing '+field)
    require(not any(required.values()),'progress and record dates/IDs must match')


args=sys.argv[1:]
if not args:
    exists=subprocess.run(['git','rev-parse','--verify','-q','HEAD'],stdout=subprocess.DEVNULL).returncode==0
    check('HEAD' if exists else None,'')
else:
    require(len(args)==2,'expected BASE TIP')
    base,tip=args
    span=tip if not base.strip('0') else base+'..'+tip
    for rev in git('rev-list','--reverse','--no-merges',span).splitlines():
        parent=git('show','-s','--format=%P',rev)
        check(parent or None,rev)
print('progress: structural checks passed')
