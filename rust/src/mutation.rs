use rand::Rng;

pub fn binary_mutation(repr: &mut Vec<u8>, rng: &mut impl Rng) {
    let idx = rng.gen_range(0..repr.len());
    repr[idx] ^= 1;
}

pub fn swap_mutation(repr: &mut Vec<u8>, rng: &mut impl Rng) {
    let i = rng.gen_range(0..repr.len());
    let j = rng.gen_range(0..repr.len());
    repr.swap(i, j);
}

pub fn inversion_mutation(repr: &mut Vec<u8>, rng: &mut impl Rng) {
    let mut i = rng.gen_range(0..repr.len());
    let mut j = rng.gen_range(0..repr.len());
    if i > j {
        std::mem::swap(&mut i, &mut j);
    }
    repr[i..j].reverse();
}
