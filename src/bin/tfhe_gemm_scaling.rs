use std::error::Error;
use std::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;
use tfhe::prelude::{FheDecrypt, FheTryEncrypt};
use tfhe::{ClientKey, ConfigBuilder, FheInt64, ServerKey, generate_keys, set_server_key};
use tfhe_benchmarks::common::{create_small_square_matrices, plain_gemm_square};

struct Tfhe {
    client_key: ClientKey,
    server_key: ServerKey,
}

impl Tfhe {
    fn new() -> Self {
        let config = ConfigBuilder::default();
        let (client_key, server_key) = generate_keys(config);

        Self {
            client_key,
            server_key,
        }
    }

    fn encrypt_scalars(&self, data: &[i64]) -> Result<Vec<FheInt64>, Box<dyn Error>> {
        data.iter()
            .map(|&value| FheInt64::try_encrypt(value, &self.client_key).map_err(Into::into))
            .collect()
    }

    fn decrypt_scalars(&self, data: &[FheInt64]) -> Vec<i64> {
        data.iter()
            .map(|value| value.decrypt(&self.client_key))
            .collect()
    }

    fn gemm_square(&self, lhs: &[FheInt64], rhs: &[FheInt64], side: usize) -> Vec<FheInt64> {
        let mut out = Vec::with_capacity(side * side);

        for row in 0..side {
            for col in 0..side {
                let mut acc = (&lhs[row * side]) * (&rhs[col]);
                for inner in 1..side {
                    acc += (&lhs[row * side + inner]) * (&rhs[inner * side + col]);
                }
                out.push(acc);
            }
        }

        out
    }
}

fn run_single_gemm_case(tfhe: &Tfhe, side: usize) -> Result<(), Box<dyn Error>> {
    let mut stdout = io::stdout().lock();
    writeln!(
        stdout,
        "tfhe single gemm baseline | size={}x{} status=starting",
        side, side
    )?;
    stdout.flush()?;

    let (lhs_clear, rhs_clear) = create_small_square_matrices(side);
    let lhs_encrypted = tfhe.encrypt_scalars(&lhs_clear)?;
    let rhs_encrypted = tfhe.encrypt_scalars(&rhs_clear)?;
    let expected = plain_gemm_square(&lhs_clear, &rhs_clear, side);

    let start = Instant::now();
    let result =
        black_box(tfhe.gemm_square(black_box(&lhs_encrypted), black_box(&rhs_encrypted), side));
    let elapsed = start.elapsed();

    let recovered = tfhe.decrypt_scalars(&result);
    assert_eq!(recovered, expected, "tfhe {side}x{side} GEMM mismatch");

    writeln!(
        stdout,
        "tfhe single gemm baseline | size={}x{} runtime_us={:.2} runtime_ms={:.3}",
        side,
        side,
        elapsed.as_secs_f64() * 1_000_000.0,
        elapsed.as_secs_f64() * 1_000.0,
    )?;
    stdout.flush()?;

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let tfhe = Tfhe::new();
    set_server_key(tfhe.server_key.clone());

    for side in [1usize, 2, 4, 8] {
        run_single_gemm_case(&tfhe, side)?;
    }

    Ok(())
}
