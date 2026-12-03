use rand::Rng;

pub fn generate_random_number() -> u8 {
    let mut rng = rand::rng();
    let num: u8 = rng.generate();
    num
}
