use std::io::Write;

pub fn par_impar(){
    loop {
        let mut entrada = String::new();
        print!("digite um numero: ");
        std::io::stdout().flush().unwrap();
        std::io::stdin().read_line(&mut entrada).unwrap();
        match entrada.trim().parse::<u16>() {
            Ok(vlr) => {
                if vlr % 2 == 0 {println!("{} numero par", vlr) }
                else { print!("{} numero impar", vlr) }
                break
            }
            Err(..) => {print!("valor invalido, tente novamente...\n")}
        }
    }
}