use std::io::{stdout, stdin, Write, prelude::*};


pub fn potencia(){

   let mut one = String::new();
   let mut two = String::new();

    print!("Digite um numero: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut one).unwrap();
    print!("Digite um numero: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut two).unwrap();

    let one = one.trim().parse::<u32>().expect("valor invalido");
    let two = two.trim().parse::<u32>().expect("valor invalido");
    let result = one.pow(two);

    println!("{}", result)


}