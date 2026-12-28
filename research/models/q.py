import onnx,numpy as np,sys,gc
from onnx import numpy_helper as nh,helper as h,TensorProto as T
def w8(src,dst):
    # weights are stored with 8 bits and one factor per row; the calculation itself stays exact
    g=onnx.load(src);G=g.graph;new=[];nodes=[]
    cons={}
    for n in G.node:
        for i,x in enumerate(n.input):cons.setdefault(x,[]).append((n,i))
    for t in list(G.initializer):
        a=nh.to_array(t)
        if a.dtype==np.float32 and a.size>100000 and a.ndim>=2:
            n,i=cons[t.name][0]
            ax=0 if n.op_type in('Conv','Gemm','Gather') else a.ndim-1   # one factor for every output
            if n.op_type=='Gemm' and any(q.name=='transB' and q.i for q in n.attribute):ax=0
            m=np.abs(a).max(axis=tuple(k for k in range(a.ndim) if k!=ax));m[m==0]=1;s=(m/127).astype(np.float32)
            sh=[1]*a.ndim;sh[ax]=-1;q=np.clip(np.round(a/s.reshape(sh)),-127,127).astype(np.int8);nm=t.name
            new+=[nh.from_array(q,nm+'_q'),nh.from_array(s,nm+'_s'),nh.from_array(np.zeros(len(s),np.int8),nm+'_z')]
            nodes.append(h.make_node('DequantizeLinear',[nm+'_q',nm+'_s',nm+'_z'],[nm],axis=ax));G.initializer.remove(t)
    old=list(G.node);del G.node[:];G.node.extend(nodes+old);G.initializer.extend(new);print(len(nodes),{o.version for o in g.opset_import});onnx.save(g,dst)
if __name__=='__main__':w8(*sys.argv[1:3])
