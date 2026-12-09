use std::collections::HashMap;//importing HashMap from standard library
const MAX_POINTS: u32 = 100_000; //always immutable - type is required


fn main() {
    println!("Hello, world!");
    println!("This is my first rust program");
    let mut x : i32 = 5; //mutable variable can be changed after set
    println!("x is {}", x);//{} curly brace is a placeholder
    x = 6;
    println!("x is {}", x);
    println!("The maximum points is {}", MAX_POINTS);

    //shadowing
    let y : i32 = 5;
    println!("y is {}", y);

    let y : i32 = y + 1; //shadowing allows you to reuse the same variable name
    println!("y is {}", y);

    // scalars
    let age : u32 = 21;//unsigned integer - cannot be negative
    let num : i32 = -108; //signed integer - can be negative
    let temperature : f64 = 47.4; //floating point number
    let is_active : bool = true; //boolean
    let grade : char = 'A'; //character
    println!("age : {}, num : {}, temperature : {}, is_active : {}, grade : {}", age, num, temperature, is_active, grade);

    // compound types

    //tuple
    let person : (&str, u32) = ("Pratik", 21);
    println!("Name : {}, Age : {}", person.0, person.1);

    //array
    let scores: [i32; 3] = [90, 85, 80];
    println!("Scores : {}, {}, {}", scores[0], scores[1], scores[2]);

    // Use of functions
    greet("Pratik");
    
    let sum = add(5, 10);
    println!("Sum : {}", sum);

    // control flow

    let number : i32 = 7;

    if number % 2 ==0 { println!("{} is even", number); }
    else { println!("{} is odd", number); }

    let label : &str = if number % 2 == 0 { "even" } else { "odd" };
    println!("{} is {}", number, label);

    //loop
    let mut count : i32 = 0;
    let result : i32 = loop {
        count += 1;
        if count == 10 {
            break count * 2 //break can return a value
        }
    };
    println!("Result : {}", result);

    let mut n: i32 = 3;
    while n != 0 {
        println!("{}!", n);
        n -= 1;
    }

    for i in 1..4 {
        println!("{}!", i);
    }
    
    for score in scores{
        println!("Score : {}", score);
    }

    //Ownership
    let s1 = String::from("hello");// create a heap allocated growable string
    let s2 = s1; //s1 is moved to s2 and s1
    println!("s2 is {}", s2);
    //println!("s1 is {}", s1); //this will give an error as s1 is no longer valid
    let s3 = s2.clone(); //clone creates a deep copy of the string
    println!("s3 is {}", s3);
    println!("s2 is {}", s2);

    //Refrence
    let s4 = String::from("hello");// owned string created in main
    let len = calculate_length(&s4); //pass reference of s4 to calculate_length
    println!("The length of '{}' is {}.", s4, len);

    //enums
    let light = TrafficLight::Yellow;

    match light {
        TrafficLight::Red => println!("Stop!"),
        TrafficLight::Yellow => println!("Caution!"),
        TrafficLight::Green => println!("Go!"),
    }// exhaustive matching - all variants must be handled
    //enum can also have data associated with each variant

    let circle = shape::Circle(5.0);
    let rectangle = shape::Rectangle(10.0, 20.0);

    println!("Area of circle: {}", area(&circle));
    println!("Area of rectangle: {}", area(&rectangle));

    //using enum value again
    println!("Area of circle: {}", area(&circle));
    println!("Area of rectangle: {}", area(&rectangle));

    //Error handling
    let user_id = 1;
    match find_user(user_id) {
        Some(name) => println!("User found: {}", name),
        None => println!("User not found"),
    }

    //Result handling
    let result = divide(10.0, 2.0);
    match result {
        Ok(value) => println!("Result: {}", value),
        Err(error) => println!("Error: {}", error),
    }
    let result = divide(10.0, 0.0);
    match result {
        Ok(value) => println!("Result: {}", value),
        Err(error) => println!("Error: {}", error),
    }

    //Growable array - vector
    let mut  score_map: Vec <i32> = Vec::new();
    score_map.push(90);
    score_map.push(85);
    score_map.push(80);

    for scoress in &score_map {
        println!("Score: {}", scoress);
    }

    //Hashmaps
    let mut  ages: HashMap<String, u32> = HashMap::new();
    ages.insert(String::from("Pratik"), 21);
    ages.insert(String::from("Babit"), 22);

    if let Some(age) = ages.get("Pratik") {
        println!("Pratik's age is {}", age);
    } else {
        println!("Pratik's age is not found");
    }  

    for (name, age) in &ages {
        println!("{} is {} years old.", name, age);
    }

    let numbers = vec![34, 50, 25, 100, 65];
    let result = largest(&numbers);
    println!("The largest number is {}", result);
}

fn calculate_length(s: &String) -> usize { //s is a reference to a String
    s.len() //return length of string
}


fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn add(a : i32, b : i32) -> i32{
    a + b // line without an ; is an expression and value automatically returned without using return keyword
}

 enum TrafficLight{//enum is a type that can be any one of several variants
        Red,
        Yellow,
        Green
    }

enum shape{
        Circle(f64), //tuple variant
        Rectangle(f64, f64), //tuple variant
    }

fn area(s: &shape) -> f64 {
    match s {
        shape::Circle(radius) => 3.14 * radius * radius,
        shape::Rectangle(width, height) => width * height,
       // _ -> 0.0, //default case
    }
}

fn find_user(id: u32) -> Option<String> {
    if id == 1 {
        Some(String::from("Pratik"))
    } else if id == 2 {
        Some(String::from("Babit"))
    } else {
        None
    }
}

fn divide(n : f64, d : f64) -> Result<f64, String> {
    if d == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(n / d)
    }
}

fn largest(list: &[i32]) -> i32 {
    let mut largest = list[0];

    for &number in list.iter() {
        if number > largest {
            largest = number;
        }
    }

    largest
}