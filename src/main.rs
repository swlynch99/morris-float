use morris_float::MorrisF32;
use rand::Rng;

fn main() {
    let iters = 1u32 << 16;

    let mut sum = 0u64;
    let mut mfs = MorrisF32::default();
    let mut rng = rand::rng();

    for _ in 0..iters {
        let value = rng.random::<u32>();

        sum += value as u64;
        mfs += value;
    }

    println!("ref value: {sum}");
    println!("mfs value: {mfs}");
}
