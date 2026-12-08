mod drills;

use drills::strings::uppercase;
use drills::strings::lowercase;
use drills::strings::trim;
use drills::strings::trim_mut;
use drills::strings::normalize;
use drills::strings::contains;
use drills::strings::replace;


struct Ingot {
    name: String,
    weight: u32,
}

impl Ingot {
    fn new(name: String, weight: u32) -> Self {
        Self { name, weight }
    }

    fn heavier(&self, other: &Self) -> bool {
        self.weight > other.weight
    }

    fn scale(&mut self, amount: u32) {
        self.weight *= amount;
    } 

    fn into_name(self) -> String {
        self.name
    }
}

enum MatterState {
    Solid,
    Liquid,
    Gas
}

fn describe(state: &MatterState) -> String {
    match state {
        MatterState::Solid => String::from("solid"),
        MatterState::Liquid => String::from("liquid"),
        MatterState::Gas => String::from("gas")
    }
}
//Macro	Purpose
// println!()	Display a value
// assert_eq!()	Verify two values are equal
// assert_ne!()	Verify two values are not equal
// assert!()	Verify a condition is true
// dbg!()	Inspect a value while debugging

fn main() {
    let metals = ["iron", "gold", "silver", "platinum", "palladium"];
    let start = &metals[0..2];

    println!("Hello, world!");
    println!("{} {}", start[0], start.len());

    let ore = String::from("ore");
    let view: &str = &ore[0..3];
    println!("{}", view);

    for ch in ore.chars() {
        println!("{ch}")
    }

    let name: String = String::from("calcium");
    let weight1 = 2_345;
    let metal1 = Ingot { name, weight:weight1 };

    println!("{}, {}", metal1.name, metal1.weight);

    let wood = Ingot::new(String::from("wood"), 9_123);
    let metal = Ingot::new(String::from("metal"), 10_101);

    println!("wood heavier than metal? {}", wood.heavier(&metal));

    let input = "hello";
    let output = uppercase(input);
    println!("{}", output);
    

    // Drills

    // uppercase
    let _uppercase: String = String::from("hello");
    let uppercase_result: String = uppercase(&_uppercase);
    println!("result: {}", uppercase_result);
    assert_eq!(uppercase_result, "HELLO");

    let _world = uppercase("world");
    assert_eq!(_world, "WORLD");
    println!("assert world: {}", _world);


    // lowercase
    let _helloworld = "HELLO WORLD";
    let lowered = lowercase(_helloworld);
    assert_eq!(lowered, "hello world");
    println!("assert HELLO WORLD - {}",lowered);

    // normalize

    let normalized = normalize("   HELLO WORLD   ");
    assert_eq!(normalized, "hello world");
    println!("assert HELLO WORLD - {}",normalized);

    let contains1 = contains("something", "x");
    let contains2 = contains("hello x", "x");

    println!("contains x? {}", contains1);
    println!("contains x? {}", contains2);

    // replace

    let mut repl: String = replace("hello there", "there", "world");
    println!("{repl}");

    if contains(&repl, "world"){
        println!("contains world");
        repl = String::from("Changed  ");

    }
    println!("{repl}");
    trim_mut(&mut trim(&repl))
    

}

