// Assignment 1: Electricity Bill Calculator

use std::io;

fn main() {
    println!("Enter your energy consumption in kWh:");

    let mut user_input = String::new();
    io::stdin().read_line(&mut user_input).expect("Failed to read input");

    let consumption: i32 = user_input.trim().parse().expect("Please enter a valid number");

    let rate = if consumption > 200 {
        30
    } else if consumption > 100 {
        25
    } else {
        20
    };

    let bill = consumption * rate;

    println!("\nEnergy Consumption: {} kWh", consumption);
    println!("Rate per kWh: ₦{}", rate);
    println!("Total Amount: ₦{}", bill);
}
