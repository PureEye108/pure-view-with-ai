import sys,json,os,re,names as n
T=json.load(open('/home/claude/t/exam.json'));r=[0]*3;s=[0,0];tot=0;ver={};no=[];wr=[]
for l in open(sys.argv[1]):
    p=l.rstrip('\n').split('|')
    if len(p)<5:print('?',l[:100]);continue
    f=os.path.basename(p[0]);v=p[2].split('(')[0];L=[x.rsplit(' ',1)[0].split(' / ') for x in p[3].split('; ')];sc=[x[2] if len(x)>2 else '' for x in L];t=n.S[n.find(T[f],'')] if n.find(T[f],'') is not None else T[f]
    tot+=1;k=p[1]+' '+v;ver[k]=ver.get(k,0)+1
    if p[1]=='bird':
        r[0]+=sc[0]==t;r[1]+=t in sc[:3]
        if v=='Sure':s[0]+=1;s[1]+=sc[0]!=t;wr+=[(f,t,sc[0])] if sc[0]!=t else []
    else:no.append(f)
print('photos',tot,'first right %.1f'%(100*r[0]/tot),'in three %.1f'%(100*r[1]/tot),'sure',s[0],'wrong when sure',s[1],ver,'\nno bird',no[:10],'\nwrong',wr)
