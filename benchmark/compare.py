"""Compare complete geometry rebuilds after one warm-up. No painting or file I/O."""
from pathlib import Path
import sys, re, statistics, subprocess
rust=Path(sys.argv[1] if len(sys.argv)>1 else "target/release/knotter-rs").resolve()
cpp=Path(__file__).with_name("original-bench").resolve()
print("side,passes,trial,cpp_ms,rust_ms,bounds")
for side,passes in [(5,2000),(25,80),(50,30)]:
    timings=[[],[]]
    for i in range(5):
        dimensions=set()
        for impl in ([0,1] if i%2==0 else [1,0]):
            args=([rust,"--bench"] if impl else [cpp])+[str(side),str(passes)]
            output=subprocess.check_output(args,text=True)
            ms,box=re.search(r"([.0-9]+) ms/pass, bounds ([.0-9]+ x [.0-9]+)",output).groups()
            timings[impl].append(float(ms));dimensions.add(box)
        assert len(dimensions)==1,dimensions
        print(f"{side},{passes},{i+1},{timings[0][-1]},{timings[1][-1]},{box}",flush=True)
    a,b=[statistics.median(t) for t in timings]
    print(f"{side} x {side}: median {a:.4f} ms for Qt, {b:.4f} ms for Rust, {a/b:.1f}x", file=sys.stderr)
