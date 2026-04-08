use std::io::{stdin, stdout, Write};


pub fn laco_seletivo(){
    let mut x = 1;
    loop {
        x += 1;

        if x * 10 == 100000 {
            println!("{}", x);
            break
        }
    }
}