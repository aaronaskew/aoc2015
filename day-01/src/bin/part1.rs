fn main() {
    let input = include_str!("input.txt");
    let output = process(input);
    dbg!(output);
}

fn process(input: &str) -> String {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|ch| match ch {
                    '(' => 1,
                    ')' => -1,
                    _ => panic!("invalid character"),
                })
                .sum::<i32>()
        })
        .sum::<i32>()
        .to_string()
}

#[cfg(test)]
mod tests {

    // use super::*;

    #[test]
    fn example() {}
}
