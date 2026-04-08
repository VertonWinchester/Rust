use std::io::{stdout, stdin, Write};
use std::f64::consts::PI;

pub fn value_area(){
    let mut r = String::new();
    print!("Digite o valor da área: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut r).unwrap();
    let r = r.trim().parse::<f64>().expect("valor invalido");
    let vol = PI * r.powi(2);
    println!("O resultado foi: {:5.2}", vol);
}