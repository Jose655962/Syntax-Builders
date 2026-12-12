import sys
import time
n = int(sys.argv[1]) if len(sys.argv) > 1 else 200
A = [[(i + j) % 10 + 1 for j in range(n)] for i in range(n)]
B = [[(i * 2 + j) % 10 + 1 for j in range(n)] for i in range(n)]
C = [[0] * n for _ in range(n)]

t0 = time.perf_counter()
[C[i].__setitem__(j, sum(A[i][k] * B[k][j] 
 for k in range(n))) 
     for i in range(n) 
         for j in range(n)]
dt = time.perf_counter() - t0
print(f"Python n={n} elapsed={dt:.4f}s checksum={C[0][0]}")
