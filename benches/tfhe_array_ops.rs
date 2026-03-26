use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use rand::{Rng, thread_rng};
use std::hint::black_box;
use tfhe::prelude::{FheDecrypt, FheTryEncrypt};
use tfhe::{ClientKey, ConfigBuilder, FheInt64Array, ServerKey, generate_keys, set_server_key};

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

    fn encrypt(&self, data: &[i64]) -> Result<FheInt64Array, Box<dyn std::error::Error>> {
        let res = FheInt64Array::try_encrypt(data, &self.client_key)?;
        Ok(res)
    }

    fn operate(&self, encrypted: &FheInt64Array) -> FheInt64Array {
        encrypted * encrypted
    }

    fn decrypt(&self, encrypted: &FheInt64Array) -> Vec<i64> {
        encrypted.decrypt(&self.client_key)
    }
}

fn create_random_vector(length: usize) -> Vec<i64> {
    let mut rng = thread_rng();
    (0..length).map(|_| rng.r#gen()).collect()
}

pub fn tfhe_array_ops_benchmark(c: &mut Criterion) {
    for batch_size in [1usize, 2, 4, 8] {
        let tfhe = Tfhe::new();
        let data = create_random_vector(batch_size);

        c.bench_function(&format!("tfhe-i64-array-encrypt-data-{batch_size}"), |b| {
            b.iter_batched(
                || data.clone(),
                |data| black_box(tfhe.encrypt(&data)),
                BatchSize::SmallInput,
            )
        });

        let encrypted_data = tfhe.encrypt(&data).unwrap();
        set_server_key(tfhe.server_key.clone());

        c.bench_function(&format!("tfhe-i64-array-operate-data-{batch_size}"), |b| {
            b.iter_batched(
                || encrypted_data.clone(),
                |data| black_box(tfhe.operate(&data)),
                BatchSize::SmallInput,
            )
        });

        let product_data = tfhe.operate(&encrypted_data);

        c.bench_function(&format!("tfhe-i64-array-decrypt-data-{batch_size}"), |b| {
            b.iter_batched(
                || product_data.clone(),
                |data| black_box(tfhe.decrypt(&data)),
                BatchSize::SmallInput,
            )
        });
    }
}

criterion_group! {
    name = benches;
    config = Criterion::default().sample_size(10).measurement_time(std::time::Duration::from_secs(5));
    targets = tfhe_array_ops_benchmark
}
criterion_main!(benches);
