pub fn soma(){
    let mut aux = String::new();
    let mut um = 0;
    let mut dois= 0;
    println!("Digite um número: ");
    std::io::stdin().read_line(&mut aux);
    um = aux.parse().expect("Nao foi possivel brow");
    println!("{}", um)


}