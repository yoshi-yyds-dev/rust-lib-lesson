mod generator;

pub fn get_randum_number() -> u8 {
    let num = generator::generate_random_number();
    num
}
