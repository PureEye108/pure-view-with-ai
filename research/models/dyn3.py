import onnx,sys,numpy as np
from onnx import helper as h,TensorProto as T
g=onnx.load(sys.argv[1],load_external_data=False);G=g.graph;dq={n.output[0]:n for n in G.node if n.op_type=='DequantizeLinear'};out=[];drop=set();k=0
use={}
for n in G.node:
    for x in n.input:use[x]=use.get(x,0)+1
done={}
for n in G.node:
    if n.op_type=='MatMul' and n.input[1] in dq and n.input[0] not in dq:
        d=dq[n.input[1]];x=n.input[0];p=f'dq{k}_';k+=1
        out+=[h.make_node('DynamicQuantizeLinear',[x],[p+'x',p+'s',p+'z']),h.make_node('MatMulInteger',[p+'x',d.input[0],p+'z'],[p+'i']),h.make_node('Cast',[p+'i'],[p+'f'],to=T.FLOAT),h.make_node('Mul',[p+'s',d.input[1]],[p+'m']),h.make_node('Mul',[p+'f',p+'m'],[n.output[0]])]
        use[n.input[1]]-=1
    else:out.append(n)
out=[n for n in out if not(n.op_type=='DequantizeLinear' and use[n.output[0]]==0)]
del G.node[:];G.node.extend(out);onnx.save(g,sys.argv[2]);print(k)
