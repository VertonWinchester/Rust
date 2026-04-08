use std::io::{stdout, stdin, Write};

fn operation(a:f64, b:f64, c:String) -> f64 {
    return match c.trim() {
        "+" => {a + b }
        "-" => {a - b }
        "*" => {a * b }
        "/" => {a / b }
        _ => {0.0}
    }
}

pub fn new_operation(){
    let mut num = String::new();
    let mut ndois = String::new();
    let mut op = String::new();

    print!("Digite o primeiro número: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut num).unwrap();

    print!("escolha o operador \n/\n*\n-\n+\n");
    stdout().flush().unwrap();
    stdin().read_line(&mut op).unwrap();

    print!("Digite o segundo número: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut ndois).unwrap();

    let num = num.trim().parse().expect("valor invalid...");
    let ndois = ndois.trim().parse().expect("valor invalid...");
    let resuult = operation(num, ndois, op.trim().parse().unwrap());

   println!("{} {} {} = {}", num, op.trim(), ndois, resuult )
}