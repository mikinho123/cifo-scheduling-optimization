use rand::Rng;
use crate::individual::{Individual, Fitness, repair};
use crate::selection::{rank_sort, rank_sample};
use crate::crossover::uniform_crossover;
use crate::mutation::binary_mutation;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Optim {
    Max,
    Min,
}

pub struct Population {
    pub individuals: Vec<Individual>,
    pub size: usize,
    pub optim: Optim,
    pub gen: usize,
    pub fitnesses: Vec<f64>,
    pub history: Vec<Fitness>,
}

impl Population {
    pub fn new(size: usize, optim: Optim) -> Self {
        let mut rng = rand::thread_rng();
        let individuals = (0..size).map(|_| Individual::random(&mut rng)).collect();
        Population {
            individuals,
            size,
            optim,
            gen: 1,
            fitnesses: Vec::new(),
            history: Vec::new(),
        }
    }

    pub fn evolve(&mut self, gens: usize, xo_prob: f64, mut_prob: f64, patience: usize) {
        let mut rng = rand::thread_rng();
        let mut no_improve = 0usize;
        let mut best_so_far = f64::NEG_INFINITY;

        for _ in 0..gens {
            // Elitism: preserve best before generating new population
            let elite = self.best().clone();

            // Sort once per generation for rank selection
            rank_sort(&mut self.individuals, self.optim);

            let mut new_pop: Vec<Individual> = Vec::with_capacity(self.size);

            while new_pop.len() < self.size {
                let p1 = rank_sample(&self.individuals, &mut rng);
                let p2 = rank_sample(&self.individuals, &mut rng);

                let (mut o1_repr, mut o2_repr) = if rng.gen::<f64>() < xo_prob {
                    uniform_crossover(&p1.representation, &p2.representation, &mut rng)
                } else {
                    (p1.representation.clone(), p2.representation.clone())
                };

                if rng.gen::<f64>() < mut_prob {
                    binary_mutation(&mut o1_repr, &mut rng);
                }
                if rng.gen::<f64>() < mut_prob {
                    binary_mutation(&mut o2_repr, &mut rng);
                }

                repair(&mut o1_repr, &mut rng);
                repair(&mut o2_repr, &mut rng);

                new_pop.push(Individual::new(o1_repr));
                if new_pop.len() < self.size {
                    new_pop.push(Individual::new(o2_repr));
                }
            }

            // Replace worst with elite if elite is better
            let worst_idx = self.worst_idx(&new_pop);
            match self.optim {
                Optim::Max => {
                    if elite.fitness.score > new_pop[worst_idx].fitness.score {
                        new_pop[worst_idx] = elite;
                    }
                }
                Optim::Min => {
                    if elite.fitness.score < new_pop[worst_idx].fitness.score {
                        new_pop[worst_idx] = elite;
                    }
                }
            }

            self.individuals = new_pop;

            let (current, fitness_snapshot) = {
                let best = self.best();
                (best.fitness.score, best.fitness.clone())
            };
            self.print_gen(&fitness_snapshot);
            self.fitnesses.push(current);
            self.history.push(fitness_snapshot);
            if current > best_so_far {
                best_so_far = current;
                no_improve = 0;
            } else {
                no_improve += 1;
            }

            if no_improve >= patience {
                println!(
                    "Early stopping at generation {} — no improvement for {} generations.",
                    self.gen, patience
                );
                break;
            }

            self.gen += 1;
        }
    }

    fn best(&self) -> &Individual {
        match self.optim {
            Optim::Max => self.individuals.iter()
                .max_by(|a, b| a.fitness.score.partial_cmp(&b.fitness.score).unwrap())
                .unwrap(),
            Optim::Min => self.individuals.iter()
                .min_by(|a, b| a.fitness.score.partial_cmp(&b.fitness.score).unwrap())
                .unwrap(),
        }
    }

    fn worst_idx(&self, pop: &[Individual]) -> usize {
        match self.optim {
            Optim::Max => pop.iter().enumerate()
                .min_by(|(_, a), (_, b)| a.fitness.score.partial_cmp(&b.fitness.score).unwrap())
                .map(|(i, _)| i).unwrap(),
            Optim::Min => pop.iter().enumerate()
                .max_by(|(_, a), (_, b)| a.fitness.score.partial_cmp(&b.fitness.score).unwrap())
                .map(|(i, _)| i).unwrap(),
        }
    }

    fn print_gen(&self, f: &Fitness) {
        println!(
            "--- Generation {} ---\n\
             Fitness:                    {:.2}\n\
             Distributed Workers:        {}\n\
             Consecutive Shifts:         {}\n\
             Shifts in 2 Days:           {}\n\
             Shifts Not Filled:          {}\n\
             Holidays Violated:          {}\n\
             Skilled Shifts Failed:      {}\n\
             Preferences Met:            {}\n\
             Preferences Not Met:        {}\n",
            self.gen,
            f.score, f.distributed_workers, f.consecutive_shifts,
            f.shifts_2_days, f.shifts_wrong_filled, f.holidays_not_met,
            f.skilled_shifts_failed, f.preferences_met, f.preferences_not_met,
        );
    }
}
