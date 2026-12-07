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
    match stater {
        MatterState::Solid -> String::from("solid"),
        MatterState::Liquid -> String::from("liquid"),
        MatterState::Gas -> String::from("gas")
    }
}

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

}
