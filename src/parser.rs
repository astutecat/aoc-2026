use nom::character::complete::digit1;
use nom::character::complete::newline;
use nom::combinator::map_res;
use nom::multi::separated_list0;
use nom::{IResult, Parser};
use std::str;

fn number(input: &str) -> IResult<&str, u64> {
    map_res(digit1, str::parse).parse(input)
}

pub fn one_number_per_line(input: &str) -> IResult<&str, Vec<u64>> {
    separated_list0(newline, number).parse(input)
}
