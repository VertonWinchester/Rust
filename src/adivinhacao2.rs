use rand::Rng;
use std::io;


pub fn game(){
    let aleatorio = rand::thread_rng().gen_range(1, 101);
    loop {
        println!("Escolha um número entre 1 e 100...");
        println!("Digite um número:");
        let mut usuario = String::new(); // tem que está dentro do loop
        io::stdin().read_line(&mut usuario)
            .expect("err and receiver entrant!");
        let usuario:u32 = usuario.trim().parse()
            .expect("Digite apenas números.");
        if usuario == aleatorio{
            println!("Parabéns você acertou!");
            break;
        }else if usuario > aleatorio {
            println!("Muito alto!")
        }else {
            println!("Muito baixo")
        }
    }
    print!("O número sorteado foi {}", aleatorio)
}