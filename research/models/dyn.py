from onnxruntime.quantization import quantize_dynamic,QuantType
import sys
quantize_dynamic(sys.argv[1],sys.argv[2],weight_type=QuantType.QInt8,per_channel=True,op_types_to_quantize=['MatMul'],use_external_data_format=False)
