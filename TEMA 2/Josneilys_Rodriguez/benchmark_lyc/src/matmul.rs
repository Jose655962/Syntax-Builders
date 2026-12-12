use std::env; 
use std::time::Instant;
fn main() {
    let n: usize = env::args()
    .nth(1)
      .and_then(|s| s
         .parse().ok()).unwrap_or(200);
    let mut a = vec![vec![0i64; n]; n]; 
    let mut b = vec![vec![0i64; n]; n]; 
    let mut c = vec![vec![0i64; n]; n];
    for i in 0..n { 
         for j in 0..n { a[i][j] = ((i + j) % 10 + 1) as i64; 
                         b[i][j] = ((i * 2 + j) % 10 + 1) as i64; 
                        
                        }                     
                    }
    let t0 = Instant::now();
    for i in 0..n {
         for j in 0..n { 
             let mut s = 0i64; 
             for k in 0..n { s += a[i][k] * b[k][j]; } c[i][j] = s; 
                 }      
            }
    let dt = t0.elapsed().as_secs_f64();
    println!("Rust n={} elapsed={:.4}s checksum={}", n, dt, c[0][0]);
}
