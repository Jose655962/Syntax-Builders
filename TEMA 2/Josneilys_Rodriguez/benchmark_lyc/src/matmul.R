args <- commandArgs(trailingOnly = TRUE)
n <- if (length(args) > 0) as.integer(args[1]) else 200L
A <- matrix(0, nrow = n, ncol = n); B <- matrix(0, nrow = n, ncol = n); C <- matrix(0, nrow = n, ncol = n)
for (i in 1:n) for (j in 1:n) { A[i, j] <- ((i - 1 + j - 1) %% 10) + 1; B[i, j] <- (((i - 1) * 2 + j - 1) %% 10) + 1 }
t0 <- proc.time()[["elapsed"]]
for (i in 1:n) for (j in 1:n) { s <- 0; for (k in 1:n) s <- s + A[i, k] * B[k, j]; C[i, j] <- s }
dt <- proc.time()[["elapsed"]] - t0
cat(sprintf("R n=%d elapsed=%.4fs checksum=%.0f\n", n, dt, C[1, 1]))
