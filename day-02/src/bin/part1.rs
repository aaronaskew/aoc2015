use std::collections::HashMap;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::tag,
    character::complete::{self, alpha1, line_ending},
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};

fn main() {
    let input = include_str!("input.txt");
    let output = process(input);
    dbg!(output);
}

fn process(input: &str) -> String {
    let mut circuits = parse(input).expect("should parse");

    // dbg!(circuits);

    todo!()
}

fn parse(input: &str) -> IResult<&str, HashMap<String, impl WireInput>> {
    let (input, v) = separated_list1(line_ending, circuit).parse(input)?;

    Ok((input, v.into_iter().collect()))
}

fn circuit(input: &str) -> IResult<&str, (String, impl WireInput)> {
    let (input, (wire_input, wire)) =
        separated_pair(input_parser, tag(" -> "), alpha1).parse(input)?;

    Ok((input, (wire.into(), parsed_input)))
}

fn input_parser(input: &str) -> IResult<&str, Input> {
    alt((gate, wire, value)).parse(input)
}

fn gate(input: &str) -> IResult<&str, Gate> {
    let (input, gate) = alt((
        separated_pair(input_parser, tag(" AND "), input_parser).map(|(a, b)| Gate::And(a, b)),
        separated_pair(input_parser, tag(" OR "), input_parser).map(|(a, b)| Gate::Or(a, b)),
        separated_pair(input_parser, tag(" LSHIFT "), input_parser)
            .map(|(a, b)| Gate::LShift(a, b)),
        separated_pair(input_parser, tag(" RSHIFT "), input_parser)
            .map(|(a, b)| Gate::RShift(a, b)),
        preceded(tag("NOT "), input_parser).map(Gate::Not),
    ))
    .parse(input)?;

    Ok((input, gate))
}

fn wire(input: &str) -> IResult<&str, Input> {
    let (input, wire) = alpha1.parse(input)?;

    Ok((input, Input::Wire(wire.into())))
}

fn value(input: &str) -> IResult<&str, Input> {
    let (input, val) = complete::u16(input)?;

    Ok((input, Input::Value(val)))
}

trait WireInput {

}


#[derive(Debug)]
enum Input {
    Wire(String),
    Value(u16),
}

impl WireInput for Input {}

#[derive(Debug)]
enum Gate {
    And(Input, Input),
    Or(Input, Input),
    LShift(Input, Input),
    RShift(Input, Input),
    Not(Input),
}

impl WireInput for Gate {}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn example() {
        let input = "123 -> x
456 -> y
x AND y -> d
x OR y -> e
x LSHIFT 2 -> f
y RSHIFT 2 -> g
NOT x -> h
NOT y -> i";

        let result = "d: 72
e: 507
f: 492
g: 114
h: 65412
i: 65079
x: 123
y: 456";

        assert_eq!(process(input), result);
    }
}
