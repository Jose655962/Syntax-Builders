# Benchmark de Multiplicación de Matrices (Lenguajes y Compiladores)

- **Entorno:** WSL2 (Ubuntu 26.04.1 LTS) en `/mnt/c/Users/User/OneDrive/Escritorio/benchmark_lyc`
- **Herramientas:** Python 3.14.4, Rscript 4.5.2, Rust (`rustc` 1.100.1 con `cargo`)
- **Mojo:** No disponible en este entorno.

## Resultados (`results/benchmark_n.txt`)

| N | Rust (-O) | Python 3.14.4 | R 4.5.2 | Checksum |
| :---: | :---: | :---: | :---: | :---: |
| 200 | 0.0134s | 0.6973s | 0.7600s | 6300 |
| 400 | 0.1346s | 6.4557s | 9.8550s | 12600 |
| 600 | 0.9694s | 24.7619s | 25.7290s | 18900 |
