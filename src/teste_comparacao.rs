

/*oproblema sempre foi que String::new()
Por padrão, há um caractere de nova linha no final da string que você precisa usar trim()
 */
pub fn inicio(){
    let mut entrada = String::new();
    println!("Digite: ");
    std::io::stdin().read_line(&mut entrada).unwrap();
    // if entrada.ne("+") {print!("ok") } // esse funcionou
    // if entrada.eq("+") {print!("ok") } // nao funciona
    // if entrada.eq_ignore_ascii_case("+") {print!("ok") } // nao funciona
    if entrada.trim() == "+" {println!("ok")}
    else { print!("nao ok") }
}