pub fn create_small_square_matrices(side: usize) -> (Vec<i64>, Vec<i64>) {
    let mut lhs = Vec::with_capacity(side * side);
    let mut rhs = Vec::with_capacity(side * side);

    for row in 0..side {
        for col in 0..side {
            lhs.push(((row + col) % 5) as i64 - 2);
            rhs.push(((row * 2 + col * 3) % 7) as i64 - 3);
        }
    }

    (lhs, rhs)
}

pub fn plain_gemm_square(lhs: &[i64], rhs: &[i64], side: usize) -> Vec<i64> {
    let mut out = vec![0i64; side * side];

    for row in 0..side {
        for col in 0..side {
            let mut acc = 0i64;
            for inner in 0..side {
                acc += lhs[row * side + inner] * rhs[inner * side + col];
            }
            out[row * side + col] = acc;
        }
    }

    out
}
