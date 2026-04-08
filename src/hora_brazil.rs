use chrono::prelude::*;
use chrono::{TimeZone, Duration};
use chrono_tz::Tz;
use chrono_tz::Brazil::*;

pub fn hora_lugar(){

    let local = Local::now();
    let noronha =local.with_timezone(&DeNoronha);
    let acre =local.with_timezone(&Acre);
    let east =local.with_timezone(&East);
    let west =local.with_timezone(&West);
    let lista = [noronha, east, west, acre];
    for i in lista {
        println!("{}", i)
    }


}