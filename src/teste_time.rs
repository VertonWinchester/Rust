use std::time::Instant;
use std::io::{Write, Read};

pub fn tempo(){
    let start = Instant::now();
    println!("Aperte Enter para encerrar!");
    std::io::stdout().flush().unwrap();
    std::io::stdin().read(&mut [0u8]).unwrap();
    let end = Instant::now();
    let duration = end - start;
    println!("tempo {}s", duration.as_secs())
}