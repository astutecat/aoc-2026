use nom::character::complete::anychar;
use nom::character::complete::digit1;
use nom::character::complete::newline;
use nom::combinator::map_res;
use nom::error::ErrorKind;
use nom::multi::many1;
use nom::multi::separated_list0;
use nom::{IResult, Parser};
use std::str;
use strum_macros::EnumCount;

pub enum MapItem {
    Ground,
    Tree,
}

#[derive(Copy, Clone, Hash, Eq, PartialEq)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

pub fn parse_map(input: &str) -> IResult<&str, Vec<Vec<MapItem>>> {
    separated_list0(newline, map_row).parse(input)
}

fn map_row(input: &str) -> IResult<&str, Vec<MapItem>> {
    many1(map_item).parse(input)
}

fn map_item(input: &str) -> IResult<&str, MapItem> {
    let (rest, char) = anychar(input)?;
    match char {
        '.' => Ok((rest, MapItem::Ground)),
        '#' => Ok((rest, MapItem::Tree)),
        _ => Err(nom::Err::Error(nom::error::Error::new(
            input,
            ErrorKind::OneOf,
        ))),
    }
}

// Day 2 parsers.

#[derive(Copy, EnumCount, Clone, Hash, Eq, PartialEq)]
pub enum TrackWaypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

fn track_waypoint(input: &str) -> IResult<&str, TrackWaypoint> {
    let (rest, char) = anychar(input)?;
    match char {
        'r' => Ok((rest, TrackWaypoint::Red)),
        'o' => Ok((rest, TrackWaypoint::Orange)),
        'y' => Ok((rest, TrackWaypoint::Yellow)),
        'g' => Ok((rest, TrackWaypoint::Green)),
        'b' => Ok((rest, TrackWaypoint::Blue)),
        'v' => Ok((rest, TrackWaypoint::Violet)),
        _ => Err(nom::Err::Error(nom::error::Error::new(
            input,
            ErrorKind::OneOf,
        ))),
    }
}

pub fn parse_track_program(input: &str) -> IResult<&str, Vec<TrackWaypoint>> {
    many1(track_waypoint).parse(input)
}

// Day 1 parsers.

fn number(input: &str) -> IResult<&str, u64> {
    map_res(digit1, str::parse).parse(input)
}

pub fn one_number_per_line(input: &str) -> IResult<&str, Vec<u64>> {
    separated_list0(newline, number).parse(input)
}
