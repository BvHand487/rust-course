fn optimize_temperature(room_temp: i32, eco_mode_level: i32) -> i64
{
    if eco_mode_level > 2 {
        (room_temp as i64) - 3
    }
    else {
        (room_temp as i64) + 1
    }
}

fn main()
{
    let mut current_temp = 21;
    
    current_temp += 2;

    let current_temp = optimize_temperature(current_temp, 1);

    println!("{current_temp}");
}