use std::io::{stdin, stdout, Write};


pub fn laco_interativo(){
    for i in 'A'..'z' {
        if !(i.is_alphabetic()) {
            println!("{}", i)
        }
    }
}