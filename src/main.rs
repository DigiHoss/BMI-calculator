// This CLI is to calculate BMI 
// BMI formulat : BMI = weight(Kgs) / (height * height)(m2)

// BMI < 18.5 => UW (Under Weight)
// BMI is between 18.5 and 24.9 => N (Normal)
// BMI >= 30 =>  (Obesity)


// import io (input and output) library
use std::io;

fn main() {
    println!("-----------BMI Calculator Program---------");
    println!("___________________________________________");

    // get height value from the user
    println!("Please enter your height in meters (m) :");
    let height: f64 = match get_input_as_f64() {
        Some(value) => value,
        None => {
            println!("Invalid input for height. Please enter a valid number !");
            return;
        }
    };

    // get weight value form the user 
    println!("Please enter your weight in kilograms (kg) :");

    let weight: f64 = match get_input_as_f64() {
        Some(value) => value,
        None => {
            println!("Invalid input for weight. Please enter a valid number");
            return;
        }
    };
    
    if height == 0.0 {
        println!("Height cannot be equal to 0");
        return;
    }

    let bmi = calculate_bmi(weight, height);
    println!("Your BMI is : {:.2}", bmi);

    let category = classify_bmi(bmi);
    println!("BMI Category is {}", category);
}


fn get_input_as_f64() -> Option<f64> {
    let mut input: String = String::new();  // creating an empty string
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input !");

    // parse::<f64>() requires the parentheses; return an Option<f64>
    match input.trim().parse::<f64>() {
       Ok(value) => Some(value),
       Err(_) => None,
    }
}

fn calculate_bmi(weight: f64, height: f64) -> f64 {
    weight / (height * height)

}
fn classify_bmi(bmi: f64) -> &'static str {
    // return a string slice to avoid allocating a String for simple literals
    if bmi < 18.5 {
        "Underweight"
    } else if bmi >= 18.5 && bmi <= 24.9 {
        "Normal"
    } else {
        "Obesity"
    }
}

