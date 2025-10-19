// Assignment 2: Electricity Bill Discount

fn main() {
    let bill: f64 = 12_000.0;
    let discount = if bill > 10_000.0 {
        0.15
    } else if bill > 5_000.0 {
        0.10
    } else {
        0.0
    };

    let discount_amount = bill * discount;
    let final_amount = bill - discount_amount;

    println!("Original Bill Amount: ₦{}", bill);
    println!("Discount: {}%", discount * 100.0);
    println!("Final Amount after discount: ₦{}", final_amount);
}
