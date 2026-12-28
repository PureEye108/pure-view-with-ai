import sys,io,contextlib
with contextlib.redirect_stdout(io.StringIO()):
    from e2 import *
F=np.load('feat.npy');S=F@F.T;np.fill_diagonal(S,-1);S[obs[:,None]==obs[None]]=-1
for nm,ms,w,b,su in(('light',['trace'],(.75,),.6,.98),('medium',['trace','osea'],(.5,.3),.45,.90),('heavy',['trace','b25'],(.3,.3),.45,.95)):
    base=sum(q*P[m] for q,m in zip(w,ms))+b*PR['region']
    for ix,pn in((TU,'tune'),(EX,'exam')):
        for LK,LF in((1,0),(.55,10),(.55,15),(.6,10),(.6,15),(.6,20),(.65,15),(.65,20),(.65,30),(.7,20),(.7,30)):
            A=base[ix].copy()
            for j,i in enumerate(ix):
                for k in np.where(S[i]>LK)[0]:
                    pass
                m={}
                for k in np.where(S[i]>LK)[0]:m[t[k]]=max(m.get(t[k],0),S[i,k])
                for k,q in m.items():A[j,k]+=(q-LK)*LF
            p=np.exp(lse(A));top=p.argmax(1);c=p.max(1);ok=top==t[ix];s=c>=su
            print(nm,pn,LK,LF,'right',round(ok.mean()*100,1),'sure',round(s.mean()*100,1),'wrong when sure',round((~ok[s]).mean()*100,2))
