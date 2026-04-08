use std::io;
use std::io::Write;

pub fn trocar_values(){
    let mut verificar = false;
    print!("Digite numero A: ");
    let mut a = String::new();
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut a).expect("Valor não numerico...");
    print!("Digite numero B: ");
    let mut b = String::new();
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut b).expect("Valor não numerico...");
    for i in 'A'..'z'  {
        if a.contains(i) && b.contains(i) {verificar = false }
        else { verificar = true; }
    }
    if verificar {
        let a = a.trim().parse::<i32>().unwrap();
        let b = b.trim().parse::<i32>().unwrap();
        println!("valor de A={} e valor de B={} antes da conversão", a, b);
        let (a,b) = (b, a);
        println!("valor de A={} e valor de B={} depois da conversão", a, b)
    }



}