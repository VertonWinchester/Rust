use std::io::{stdin, stdout, Write, prelude::*};




pub fn num_quadrado(){
    let mut numero = String::new();
    let expoente: i64 = 2;
    print!("Digite um numero: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut numero).expect("Valor invalido");
    let numero = numero.trim().parse::<i64>().expect("valor invalido");
    println!("valo nao convertido {}", numero);
    let novo_numero:u32 = (numero.pow(expoente as u32)) as u32;
    println!("valor convertido {}", novo_numero);

}