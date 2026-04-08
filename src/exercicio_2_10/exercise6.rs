use std::io::{stdin, stdout, Write, Read};


pub fn values_square(){

    let mut a = String::new();
    let mut b = String::new();

    print!("Digite valor de A: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut a).unwrap();
    print!("Digite valor de B: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut b).unwrap();

    let a = a.trim().parse::<i32>().expect("Valor invalido");
    let b = b.trim().parse::<i32>().expect("Valor invalido");

    let result = (a - b).pow(2);
    println!("resultado = {}", result);
    println!("Aperte ENTER para encerrar!");
    stdin().read(&mut [0u8]).unwrap();
}