use std::io::{stdin, stdout, Write, Read};

pub fn antecessor_sucessor(){
    print!("digite um número: ");
    stdout().flush().unwrap();
    let mut entrada = String::new();
    stdin().read_line(&mut entrada).expect("valor Inválido...");
    let entrada = entrada.trim().parse::<i32>().unwrap();
    println!("antecessor é {} e o sucessor é {}", entrada - 1, entrada + 1)
}
