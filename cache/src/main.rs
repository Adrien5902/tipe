use rand::random;
use std::time::{Duration, Instant};

struct Particle {
    x: f32,
    y: f32,
}

struct Particles {
    xs: Vec<f32>,
    ys: Vec<f32>,
}

fn main() {
    println!("Temps moyen 1: {}s", particles1());
    println!("Temps moyen 2: {}s", particles2());
}

const N: usize = 150;
const N_PARTICLES: usize = 1000;

fn particles1() -> f64 {
    (0..N)
        .map(|_| {
            let particles: Vec<Particle> = (0..N_PARTICLES)
                .map(|_| Particle {
                    x: random(),
                    y: random(),
                })
                .collect();

            time(|| {
                let _xs_diffs: Vec<Vec<f32>> = (0..N_PARTICLES)
                    .map(|i| {
                        (0..N_PARTICLES)
                            .map(|j| particles[i].x - particles[j].x)
                            .collect()
                    })
                    .collect();
                let _ys_diffs: Vec<Vec<f32>> = (0..N_PARTICLES)
                    .map(|i| {
                        (0..N_PARTICLES)
                            .map(|j| particles[i].y - particles[j].y)
                            .collect()
                    })
                    .collect();
            })
            .as_secs_f64()
        })
        .sum::<f64>()
        / N as f64
}

fn particles2() -> f64 {
    (0..N)
        .map(|_| {
            let particles: Particles = Particles {
                xs: (0..N_PARTICLES).map(|_| random()).collect(),
                ys: (0..N_PARTICLES).map(|_| random()).collect(),
            };

            time(|| {
                let _xs_diffs: Vec<Vec<f32>> = (0..N_PARTICLES)
                    .map(|i| {
                        (0..N_PARTICLES)
                            .map(|j| particles.xs[i] - particles.xs[j])
                            .collect()
                    })
                    .collect();
                let _ys_diffs: Vec<Vec<f32>> = (0..N_PARTICLES)
                    .map(|i| {
                        (0..N_PARTICLES)
                            .map(|j| particles.ys[i] - particles.ys[j])
                            .collect()
                    })
                    .collect();
            })
            .as_secs_f64()
        })
        .sum::<f64>()
        / N as f64
}

fn time<F: Fn() -> ()>(f: F) -> Duration {
    let t1 = Instant::now();
    f();
    let t2 = Instant::now();
    t2 - t1
}
