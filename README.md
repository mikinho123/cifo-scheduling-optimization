# Worker Shift Scheduling with Genetic Algorithms — Python & Rust

A worker shift-scheduling problem (hospital settings) solved with **genetic algorithms**,
first explored in Python with a full grid search and statistical analysis, then
re-implemented in **Rust** for the best-found configuration.

Original Python work: group project for the **Computational Intelligence** course,
MSc in Data Science and Advanced Analytics, NOVA IMS (2023).
Rust rewrite: personal optimization project.

## The problem

Assign workers to shifts across a planning horizon, subject to:

- shifts that must be filled (understaffing is penalized),
- maximum consecutive shifts and shifts within 2-day windows,
- holidays and skilled-shift requirements,
- worker shift preferences.

Two difficulty settings are provided: a **private hospital** (easy) and a **public
hospital** (medium/hard), in `python/data_easy.py` and `python/data_medium_hard.py`.

The representation is binary (worker × shift × day), and the fitness function
aggregates the penalties above (see the sample run log in `rust/output.txt`).

## `python/` — original project

Built on the `charles` genetic-algorithm framework provided by the course
(`charles.py`, extended by the group with a results-logging `store` method).

| File | Contents |
|---|---|
| `selection.py` | Selection methods: tournament, fitness-proportionate, ranking |
| `crossover.py` | Crossover methods: cycle, PMX, single-point, uniform |
| `mutation.py` | Mutation methods: swap, inversion, binary |
| `scheduling_problem.py` | The problem representation, fitness function and best algorithm |
| `grid_search_combinations.py` | Grid search over selection/crossover/mutation combinations (35 runs × 100 generations each) |
| `grid_search_parameter_tuning.py` | Tuning of crossover/mutation probabilities for the best combination |
| `Statistical Analysis.ipynb` | Statistical comparison of all runs to select the best algorithm |
| `*_grid_search.zip`, `*_parameter_tuning.zip` | Raw fitness results of every run (CSV) |
| `DELIVERY_NOTES.md` | Original delivery notes (anonymized) |

## `rust/` — rewrite

A from-scratch Rust implementation of the best configuration found in the Python
experiments, with:

- early stopping (patience-based) instead of a fixed generation count,
- evolution history plotting with `plotters` (`evolution_plot.png`),
- a detailed per-generation fitness breakdown (`output.txt` is a sample run log).

Run it with:

```bash
cd rust
cargo run --release
```

Dependencies: `rand`, `plotters` (see `Cargo.toml`).

## Notes

- The original group report PDF is not included in this repo (it names the other
  group members); the delivery notes in `python/DELIVERY_NOTES.md` describe each
  file's role.
- The `charles` framework originates from the NOVA IMS Computational Intelligence
  course; the selection, crossover, mutation, problem and analysis code is the
  group's own work.
