const STRONG_PASSWORD_OFFSET: usize = 100000000000000;

pub struct PasswordGenerator<'a> {
    seed: &'a str,
    password_start: usize,
    password_length: usize,
}

impl<'a> PasswordGenerator<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut values = input
            .lines()
            .map(|line| line.split_once(": ").expect("Invalid line").1);

        let seed = values.next().expect("Invalid seed line");
        let password_start = values
            .next()
            .expect("Invalid seed line")
            .parse()
            .expect("Invalid start");
        let password_length = values
            .next()
            .expect("Invalid seed line")
            .parse()
            .expect("Invalid length");

        Self {
            seed,
            password_length,
            password_start,
        }
    }

    pub fn generate_weak_password(&self) -> String {
        self.generate_password(self.password_start)
    }

    pub fn generate_strong_password(&self) -> String {
        self.generate_password(self.password_start + STRONG_PASSWORD_OFFSET)
    }

    fn generate_password(&self, start_position: usize) -> String {
        (start_position..start_position + self.password_length)
            .map(|position| self.get_char_at(position))
            .collect()
    }

    fn get_char_at(&self, mut position: usize) -> char {
        while position > self.seed.len() {
            let step = self.get_step(position);
            let lower = ((step * (step - 1)) / 2) + self.seed.len();
            position = step * 2 + lower - position;
        }

        self.seed.chars().nth(position - 1).unwrap()
    }

    fn get_step(&self, position: usize) -> usize {
        // Triangle root
        ((1 + 8 * (position - self.seed.len() - 1)).isqrt() - 1) / 2 + 1
    }
}
