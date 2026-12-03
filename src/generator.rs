use rand::{Rng, RngExt};

pub fn generate_random_number() -> u8 {
    let mut rng = rand::rng();
    let num: u8 = rng.random();
    num
}
