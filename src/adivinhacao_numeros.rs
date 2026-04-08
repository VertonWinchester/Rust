extern crate rand;

use std::io;
use rand::Rng;
use std::str::FromStr;
use std::cmp::Ordering;

pub fn adivinhar(){
    println!("Advinhe o número!");
    let numero_secreto = rand::thread_rng().gen_range(1, 101);
    println!("O número secreto é: {}", numero_secreto);
    loop {
        println!("Digite o seu palpite.");
        let mut palpite = String::new();
        io::stdin().read_line(&mut palpite)
            .expect("Falha ao ler entrada");
        let palpite:u32 = palpite.trim().parse()
            .expect("por favor digite um número!");
        println!("Você disse: {}", palpite);
        match palpite.cmp(&numero_secreto) {
            Ordering::Less => println!("Muito baixo!"),
            Ordering::Greater => println!("Muito alto"),
            Ordering::Equal => {
                println!("Você acertou!");
                break;
            }
        }
    }
}