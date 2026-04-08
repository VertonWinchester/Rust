use std::io::stdin;


pub fn inicio() {

    let mut um= String::new();

    eprintln!("Digite um número: ");
    stdin().read_line(&mut um);
    let tres:i64 = um.trim().parse().unwrap();

    match tres {
        1 |2 |3 |4 |5 |6 |7 |8 |9| 10 => { println!("essa porra esta entre 1 e 10!") }
        12...22 => {println!("essa porra esta entre 12 e 22")}
        _ => {println!("e isso ai!")}
    }
}