
use chrono::prelude::*;
use chrono::{TimeZone, Duration};
use chrono_tz::Tz;
use chrono_tz::Brazil::Acre;
use chrono_tz::Canada::Eastern;

pub fn data_tempo(){

    let now = Utc::now();
    let local = Local::now();
    println!("{}", now);
    println!("{}", local);

    println!("\n\r");

    let utc = Utc::now();
    let acre = utc.with_timezone(&Acre);
    let local_acre = local.with_timezone(&Acre);
    let canada_eastern = local_acre.with_timezone(&Eastern);

    println!("Utc standart: {}", utc);
    println!("Local Time Zone: {}", local);
    println!("Acre time Zone{}", acre);
    println!("acre from Local Tima Zone: {}", local_acre);
    println!("Canada/Eastern time zone{}", canada_eastern);


}
