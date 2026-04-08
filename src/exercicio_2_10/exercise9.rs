use std::io::{stdout, stdin, Write};
use std::ops::Div;


pub fn readjustment_salary(){

    let mut sa = String::new();
    let mut pr = String::new();

    print!("Digite o valor do seu salário: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut sa).unwrap();
    print!("De quanto será o reajuste: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut pr).unwrap();

    let sa = sa.trim().parse::<f32>().expect("Valor Inválido");
    let pr = pr.trim().parse::<f32>().expect("Valor Inválido");

    let ns:f64 = (pr / 100.0 * sa + sa) as f64;
    println!("O salário do colaborador era de R${}...\n\
    após um aumento de {}% passou para R${}", sa, pr, ns)
}