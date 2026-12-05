// Day 3, Part 1
#[path="../../../modules/readdata.rs"]
mod readdata;
#[path="../../modules/Point.rs"]
mod point;
use std::env;

fn main() {
  println!("Day 3 - Part 1");
  let mut input_file:String = "../test.txt".to_string();
  let args: Vec<String> = env::args().collect();
  match args.len() {
    2 => {
      input_file = args[1].clone();
    },
  _ => {}
  }

  let data = readdata::read_input(&input_file);
  let mut line_num = 0;
  let mut points: Vec<point::Point> = Vec::new();
  for line in data {
    line_num += 1;
    for (col_num, c) in line.chars().enumerate() {
      if c == '#' {
        let point = point::Point { x: col_num, y: line_num };
        points.push(point);
      }
    }
  }

  let mut square_count = 0;
  for point in &points {
    let col_points = points.iter().filter(|p| p.x == point.x && p.y > point.y).collect::<Vec<&point::Point>>();
    // println!("Point ({}, {}) has {} points below it in the same column", point.x, point.y, col_points.len());
    for second_point in col_points {
      let size = second_point.y - point.y;
      if check_square(&point, size, &points) {
        square_count += 1;
      }
    }
  }
  println!("Total squares found: {}", square_count);
}

fn check_square(point: &point::Point, size: usize, points: &Vec<point::Point>) -> bool {
  let bottom_left_exists: bool = points.iter().any(|p| p.x == point.x && p.y == point.y + size);
  let bottom_right_exists: bool = points.iter().any(|p| p.x == point.x + size && p.y == point.y + size);
  let top_right_exists: bool = points.iter().any(|p| p.x == point.x + size && p.y == point.y);
  bottom_left_exists && bottom_right_exists && top_right_exists
}