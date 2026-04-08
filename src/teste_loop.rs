use std::io::Write;

pub fn teste(){

    loop {
        let mut bo= false;
        print!("Digite um número: ");
        let mut num = String::new();
        std::io::stdout().flush().unwrap();
        std::io::stdin().read_line(&mut num).unwrap();
        for i in 'A'..'z' {
            if num.contains(i) {
                bo = false;
                break
            } else { bo = true }
        }
        if bo {
            let num = num.trim().parse::<u32>().expect("not numbers");
            println!("{}", num + 10);
            break;
        }
    }
}


//let bo = if num > 0 { true } else { false }; #operador ternary