use rand::Rng;
use crate::individual::Individual;
use crate::population::Optim;

/// Rank selection — assumes the population is already sorted (worst→best for Max).
/// Returns a clone of the selected individual.
pub fn rank_sample(individuals: &[Individual], rng: &mut impl Rng) -> Individual {
    let n = individuals.len();
    let total = (n * (n + 1) / 2) as f64;
    let spin = rng.gen_range(0.0..total);
    let mut position = 0.0;
    for (rank, ind) in individuals.iter().enumerate() {
        position += (rank + 1) as f64;
        if position > spin {
            return ind.clone();
        }
    }
    individuals.last().unwrap().clone()
}

/// Sort the population in place for rank selection (worst→best for Max, worst→best for Min).
pub fn rank_sort(individuals: &mut Vec<Individual>, optim: Optim) {
    match optim {
        Optim::Max => individuals.sort_by(|a, b| {
            a.fitness.score.partial_cmp(&b.fitness.score).unwrap()
        }),
        Optim::Min => individuals.sort_by(|a, b| {
            b.fitness.score.partial_cmp(&a.fitness.score).unwrap()
        }),
    }
}

pub fn tournament_sample(individuals: &[Individual], size: usize, optim: Optim, rng: &mut impl Rng) -> Individual {
    let tournament: Vec<&Individual> = (0..size)
        .map(|_| &individuals[rng.gen_range(0..individuals.len())])
        .collect();
    match optim {
        Optim::Max => tournament.iter().max_by(|a, b| a.fitness.score.partial_cmp(&b.fitness.score).unwrap()).unwrap().clone().clone(),
        Optim::Min => tournament.iter().min_by(|a, b| a.fitness.score.partial_cmp(&b.fitness.score).unwrap()).unwrap().clone().clone(),
    }
}

pub fn fps_sample(individuals: &[Individual], optim: Optim, rng: &mut impl Rng) -> Individual {
    let min_score = individuals.iter().map(|i| i.fitness.score).fold(f64::INFINITY, f64::min);
    let offset = if min_score < 0.0 { -min_score } else { 0.0 };

    match optim {
        Optim::Max => {
            let total: f64 = individuals.iter().map(|i| i.fitness.score + offset).sum();
            let spin = rng.gen_range(0.0..total);
            let mut pos = 0.0;
            for ind in individuals {
                pos += ind.fitness.score + offset;
                if pos > spin {
                    return ind.clone();
                }
            }
            individuals.last().unwrap().clone()
        }
        Optim::Min => {
            let max_joint = individuals.iter().map(|i| i.fitness.score + offset).fold(f64::NEG_INFINITY, f64::max);
            let total: f64 = individuals.iter()
                .map(|i| (max_joint - (i.fitness.score + offset)) / (max_joint + 1e-4))
                .sum();
            let spin = rng.gen_range(0.0..total);
            let mut pos = 0.0;
            for ind in individuals {
                pos += (max_joint - (ind.fitness.score + offset)) / (max_joint + 1e-4);
                if pos > spin {
                    return ind.clone();
                }
            }
            individuals.last().unwrap().clone()
        }
    }
}
