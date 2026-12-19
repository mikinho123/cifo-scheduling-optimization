use rand::Rng;
use rand::seq::SliceRandom;
use crate::data::*;

#[derive(Clone, Debug)]
pub struct Fitness {
    pub score: f64,
    pub distributed_workers: i32,
    pub consecutive_shifts: i32,
    pub shifts_2_days: i32,
    pub shifts_wrong_filled: i32,
    pub holidays_not_met: i32,
    pub skilled_shifts_failed: i32,
    pub preferences_met: i32,
    pub preferences_not_met: i32,
}

#[derive(Clone, Debug)]
pub struct Individual {
    pub representation: Vec<u8>,
    pub fitness: Fitness,
}

impl Individual {
    pub fn new(representation: Vec<u8>) -> Self {
        let fitness = compute_fitness(&representation);
        Individual { representation, fitness }
    }

    pub fn random(rng: &mut impl Rng) -> Self {
        Individual::new(get_representation(rng))
    }
}

fn get_representation(rng: &mut impl Rng) -> Vec<u8> {
    let total_indexes = TOTAL_SHIFTS * WORKERS;
    let mut repr = vec![0u8; total_indexes];

    let total_workers_shifts: i32 = WORKERS_PER_SHIFT.iter().sum();
    let perfect_per_worker = (total_workers_shifts / WORKERS as i32) as usize;

    let mut placed = 0usize;

    for worker in 0..WORKERS {
        let start = TOTAL_SHIFTS * worker;
        let mut indices: Vec<usize> = (start..start + TOTAL_SHIFTS).collect();
        indices.shuffle(rng);
        for &pos in indices.iter().take(perfect_per_worker) {
            repr[pos] = 1;
            placed += 1;
        }
    }

    let total_needed = total_workers_shifts as usize;
    while placed < total_needed {
        let pos = rng.gen_range(0..total_indexes);
        if repr[pos] == 0 {
            repr[pos] = 1;
            placed += 1;
        }
    }

    repr
}

pub fn compute_fitness(repr: &[u8]) -> Fitness {
    let mut score = 0.0f64;
    let mut distributed_workers = 0i32;
    let mut consecutive_shifts = 0i32;
    let mut shifts_2_days = 0i32;
    let mut shifts_wrong_filled = 0i32;
    let mut holidays_not_met = 0i32;
    let mut skilled_shifts_failed = 0i32;
    let mut preferences_met = 0i32;
    let mut preferences_not_met = 0i32;

    let calendars: Vec<&[u8]> = (0..WORKERS)
        .map(|i| &repr[i * TOTAL_SHIFTS..(i + 1) * TOTAL_SHIFTS])
        .collect();

    let min_shifts = 4.0 * DAYS as f64 / 7.0;
    let max_shifts = 6.0 * DAYS as f64 / 7.0;

    for i in 0..WORKERS {
        let working: f64 = calendars[i].iter().map(|&x| x as f64).sum();
        if working >= min_shifts && working <= max_shifts {
            score += 1000.0;
            distributed_workers += 1;
        }
    }

    for i in 0..WORKERS {
        let cal = calendars[i];
        for j in 0..TOTAL_SHIFTS - 1 {
            if cal[j] == 1 && cal[j + 1] == 1 {
                score -= 100.0;
                consecutive_shifts += 1;
            }
        }
    }

    let two_day_window = 2 * SHIFTS;
    for i in 0..WORKERS {
        let cal = calendars[i];
        let mut start = 0;
        while start + two_day_window <= TOTAL_SHIFTS {
            let span: i32 = cal[start..start + two_day_window].iter().map(|&x| x as i32).sum();
            if span > 3 {
                score -= 100.0;
                shifts_2_days += 1;
            }
            start += two_day_window;
        }
    }

    for shift in 0..TOTAL_SHIFTS {
        let count: i32 = (0..WORKERS)
            .map(|w| repr[shift + w * TOTAL_SHIFTS] as i32)
            .sum();
        if count != WORKERS_PER_SHIFT[shift] {
            score -= 300.0;
            shifts_wrong_filled += 1;
        }
    }

    for i in 0..WORKERS {
        let cal = calendars[i];
        for j in 0..TOTAL_SHIFTS {
            if HOLIDAYS[i][j] == 1 && cal[j] == 1 {
                score -= 100.0;
                holidays_not_met += 1;
            }
        }
    }

    for i in 0..WORKERS {
        let cal = calendars[i];
        for &(shift, required) in &SKILLED_SHIFTS {
            if cal[shift] == 1 && (required & WORKER_SKILLS[i]) != required {
                score -= 200.0;
                skilled_shifts_failed += 1;
            }
        }
    }

    for i in 0..WORKERS {
        let cal = calendars[i];
        for j in 0..TOTAL_SHIFTS {
            let pref = PREFERENCES[i][j];
            let scheduled = cal[j];
            if (pref == 1 && scheduled == 1) || (pref == -1 && scheduled == 0) {
                preferences_met += 1;
            } else if (pref == -1 && scheduled == 1) || (pref == 1 && scheduled == 0) {
                preferences_not_met += 1;
            }
        }
    }

    Fitness {
        score,
        distributed_workers,
        consecutive_shifts,
        shifts_2_days,
        shifts_wrong_filled,
        holidays_not_met,
        skilled_shifts_failed,
        preferences_met,
        preferences_not_met,
    }
}

pub fn repair(repr: &mut Vec<u8>, rng: &mut impl Rng) {
    // Holiday repair: move any shift assigned on a worker's holiday to a free non-holiday slot.
    for i in 0..WORKERS {
        for j in 0..TOTAL_SHIFTS {
            let idx = i * TOTAL_SHIFTS + j;
            if HOLIDAYS[i][j] == 1 && repr[idx] == 1 {
                let candidates: Vec<usize> = (0..TOTAL_SHIFTS)
                    .filter(|&k| HOLIDAYS[i][k] == 0 && repr[i * TOTAL_SHIFTS + k] == 0)
                    .collect();
                if !candidates.is_empty() {
                    let swap_to = candidates[rng.gen_range(0..candidates.len())];
                    repr[idx] = 0;
                    repr[i * TOTAL_SHIFTS + swap_to] = 1;
                }
            }
        }
    }

    // Skilled shift repair: replace any worker at a skilled shift they can't cover
    // with one who has the required skills and isn't already at that shift.
    for &(shift_idx, required) in &SKILLED_SHIFTS {
        for i in 0..WORKERS {
            let idx = i * TOTAL_SHIFTS + shift_idx;
            if repr[idx] == 1 && (WORKER_SKILLS[i] & required) != required {
                let candidates: Vec<usize> = (0..WORKERS)
                    .filter(|&w| {
                        w != i
                            && (WORKER_SKILLS[w] & required) == required
                            && repr[w * TOTAL_SHIFTS + shift_idx] == 0
                    })
                    .collect();
                if !candidates.is_empty() {
                    let replacement = candidates[rng.gen_range(0..candidates.len())];
                    repr[idx] = 0;
                    repr[replacement * TOTAL_SHIFTS + shift_idx] = 1;
                }
            }
        }
    }
}
