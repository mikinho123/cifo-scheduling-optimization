mod data;
mod individual;
mod selection;
mod crossover;
mod mutation;
mod population;
mod plot;

use population::{Population, Optim};

fn main() {
    let mut pop = Population::new(100, Optim::Max);

    pop.evolve(
        100_000,  // upper bound — early stopping will trigger first
        1.0,      // xo_prob
        0.6,      // mut_prob  (best from grid search)
        350,      // patience
    );

    if let Err(e) = plot::plot_history(&pop.history, "evolution_plot.png") {
        eprintln!("Failed to generate plot: {}", e);
    }
}
