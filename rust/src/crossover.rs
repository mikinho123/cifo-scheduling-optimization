use rand::Rng;

pub fn uniform_crossover(p1: &[u8], p2: &[u8], rng: &mut impl Rng) -> (Vec<u8>, Vec<u8>) {
    let mut o1 = Vec::with_capacity(p1.len());
    let mut o2 = Vec::with_capacity(p2.len());
    for (&a, &b) in p1.iter().zip(p2.iter()) {
        if rng.gen::<f64>() < 0.5 {
            o1.push(a);
            o2.push(b);
        } else {
            o1.push(b);
            o2.push(a);
        }
    }
    (o1, o2)
}

pub fn single_point_co(p1: &[u8], p2: &[u8], rng: &mut impl Rng) -> (Vec<u8>, Vec<u8>) {
    let point = rng.gen_range(1..p1.len() - 1);
    let o1 = [&p1[..point], &p2[point..]].concat();
    let o2 = [&p2[..point], &p1[point..]].concat();
    (o1, o2)
}
