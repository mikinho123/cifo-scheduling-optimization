use plotters::prelude::*;
use crate::individual::Fitness;

const LABELS: [&str; 9] = [
    "Overall Fitness",
    "Distributed Workers",
    "Consecutive Shifts",
    "Shifts in 2 Days",
    "Shifts Not Filled",
    "Holidays Violated",
    "Skilled Shifts Failed",
    "Preferences Met",
    "Preferences Not Met",
];

fn extract(f: &Fitness, idx: usize) -> f64 {
    match idx {
        0 => f.score,
        1 => f.distributed_workers as f64,
        2 => f.consecutive_shifts as f64,
        3 => f.shifts_2_days as f64,
        4 => f.shifts_wrong_filled as f64,
        5 => f.holidays_not_met as f64,
        6 => f.skilled_shifts_failed as f64,
        7 => f.preferences_met as f64,
        8 => f.preferences_not_met as f64,
        _ => unreachable!(),
    }
}

pub fn plot_history(history: &[Fitness], path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new(path, (1600, 1200)).into_drawing_area();
    root.fill(&WHITE)?;

    let title = format!("GA Evolution — Hard Dataset ({} generations)", history.len());
    root.titled(&title, ("sans-serif", 18))?;

    let areas = root.split_evenly((3, 3));
    let n = history.len();

    for (idx, (area, &label)) in areas.iter().zip(LABELS.iter()).enumerate() {
        let values: Vec<f64> = history.iter().map(|f| extract(f, idx)).collect();

        let min_v = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max_v = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let margin = ((max_v - min_v) * 0.05).max(1.0);

        let mut chart = ChartBuilder::on(area)
            .caption(label, ("sans-serif", 13))
            .margin(15)
            .x_label_area_size(30)
            .y_label_area_size(55)
            .build_cartesian_2d(0usize..n, (min_v - margin)..(max_v + margin))?;

        chart.configure_mesh()
            .x_desc("Generation")
            .light_line_style(&WHITE.mix(0.3))
            .draw()?;

        chart.draw_series(LineSeries::new(
            values.iter().enumerate().map(|(i, &v)| (i, v)),
            &BLUE,
        ))?;
    }

    root.present()?;
    println!("Plot saved to {}", path);
    Ok(())
}
