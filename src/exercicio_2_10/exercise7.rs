use std::io::{stdin, stdout, Write, Read};


pub fn square_all_values(){

    let mut a = String::new();
    let mut b = String::new();
    let mut c = String::new();

    print!("Digite o valor A: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut a).expect("valor invalido");
    print!("Digite o valor B: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut b).expect("valor invalido");
    print!("Digite o valor C: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut c).expect("valor invalido");

    let a = a.trim().parse::<i64>().expect("valor incorreto");
    let b = b.trim().parse::<i64>().expect("valor incorreto");
    let c = c.trim().parse::<i64>().expect("valor incorreto");

    let result = (a.pow(2)) + (b.pow(2)) + (c.pow(2));
    println!("A soma dos quadrados do valores A, B e C = {}", result);
    println!("Aperte ENTER para encerrar!");
    stdin().read(&mut [0u8]).unwrap();

}