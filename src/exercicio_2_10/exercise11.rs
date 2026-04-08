use std::io::{stdout, stdin, Write};

fn soma(a:f64, b:f64) -> f64 {
    return a + b;
}
fn subtracao(a:f64, b:f64) -> f64 {
    return a - b;
}
fn divisao(a:f64, b:f64) -> f64 {
    return a / b;
}
fn mutiplicacao(a:f64, b:f64) -> f64 {
    return a * b;
}

pub fn quatro_operacoes(){
    let mut um = String::new();
    let mut dois = String::new();
    let mut op = String::new();
    let mut result = 0.0;

    print!("Digite o valor 1: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut um).unwrap();
    print!("Digite o valor 2: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut dois).unwrap();

    let um = um.trim().parse::<f64>().expect("valor invalido...");
    let dois = dois.trim().parse::<f64>().expect("valor invalido...");

    print!("eescolha a operação:  '+' '*' '/' '-' \n");
    stdout().flush().unwrap();
    stdin().read_line(&mut op).unwrap();


    if op.trim() != "+" && op.trim() == "-" && op.trim() == "*" && op.trim() == "/" { println!("opção invalida!") }
    else {
        match op.trim() {
            "+" => {println!("{} {} {} ={:4.1}", um, op.trim(), dois, soma(um, dois))}
            "-" => {println!("{} {} {} ={:4.1}", um, op.trim(), dois, subtracao(um, dois))}
            "/" => {println!("{} {} {} ={:4.1}", um, op.trim(), dois, divisao(um, dois))}
            "*" => {println!("{} {} {} ={:4.1}", um, op.trim(), dois, mutiplicacao(um, dois))}
            _ => {println!("valor invalido!")}
        }

        // if op.trim() == "+" {result = soma(um, dois) }
        // if op.trim() == "-" {result = subtracao(um, dois) }
        // if op.trim() == "*" {result = mutiplicacao(um, dois) }
        // if op.trim() == "/" {result = divisao(um, dois) }
    }
    // println!("O resultado de {} {} {} = {:4.1}", um, op, dois, result);
}