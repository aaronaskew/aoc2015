fn main() {
    let input = include_str!("input.txt");
    let output = process(input);
    dbg!(output);
}

fn process(input: &str) -> String {
    let mut floor = 0;

    for (i, ch) in input.chars().enumerate() {
        floor += match ch {
            '(' => 1,
            ')' => -1,
            _ => panic!(),
        };

        if floor < 0 {
            return (i + 1).to_string();
        }
    }

    "".to_string()
}

#[cfg(test)]
mod tests {

    // use super::*;

    #[test]
    fn example() {}
}
