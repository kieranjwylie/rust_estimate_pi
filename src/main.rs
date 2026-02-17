use rand::Rng;
use rayon::prelude::*;
use rayon::ThreadPoolBuilder;
use std::time::Instant;
use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};

fn random_number() -> f64 {
    let mut rng: rand::prelude::ThreadRng= rand::thread_rng();
    rng.gen_range(0.0..1.0)
}

fn estimate_pi(n: u64) -> f64 {

   let counts_inside: u64 = (0..n)
        .into_par_iter()
        .map(|_| {
            let x: f64 = random_number();
            let y: f64 = random_number();

            if x*x + y*y <= 1.0 {
                1
            } else {
                0
            }
        })
        .sum(); 

    let pi: f64 = (counts_inside as f64 / n as f64) * 4.0;
    pi
}

fn main() {

    // Read in command line arguments for threads and points
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("Usage: {} <number_of_threads> <number_of_points> <output_file>", args[0]);
        std::process::exit(1);
    }
    
    let n_threads: usize = args[1].parse().expect("Please enter a valid number of threads");
    let n: u64 = args[2].parse().expect("Please enter a valid number of points");
    let output_file: &str = &args[3];
    
    // Sets up a pool for the threads
    let pool: rayon::ThreadPool = ThreadPoolBuilder::new()
        .num_threads(n_threads)
        .build()
        .unwrap();

    // Measure time
    let start = Instant::now();

    // Estimate pi using the thread pool and given number of points
    let pi: f64 = pool.install(|| estimate_pi(n));

    let duration: f64 = start.elapsed().as_secs_f64();
    //println!("Estimated value of pi: {}", pi);
    //println!("Time taken: {}", duration);
    let pi_actual: f64 = std::f64::consts::PI;
    println!("{}, {}, {}, {}, {}", pi, duration, n_threads, n, (pi-pi_actual).abs());

    // // Write results to output file
    // let file = File::create(output_file).expect("Failed to create output file");
    // let mut writer = BufWriter::new(file);
    // writeln!(writer, "{} {} {}", pi, duration, n_threads).expect("Failed to write to output file");
}
