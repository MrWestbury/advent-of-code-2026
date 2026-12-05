// Day 3, Part 2
#[path="../../../modules/readdata.rs"]
mod readdata;
#[path="../../modules/Point.rs"]
mod point;
use std::env;
use point::Point;

fn main() {
  println!("Day 3 - Part 2");
  let mut input_file:String = "../test.txt".to_string();
  let args: Vec<String> = env::args().collect();
  match args.len() {
    2 => {
      input_file = args[1].clone();
    },
  _ => {}
  }

  let data = readdata::read_input(&input_file);
  let mut line_num: isize = 0;
  let mut points: Vec<point::Point> = Vec::new();
  for line in data {
    line_num += 1;
    for (col_num, c) in line.chars().enumerate() {
      if c == '#' {
        let point = point::Point { x: col_num as isize, y: line_num };
        points.push(point);
      }
    }
  }

  let mut square_count = 0;
  for point in &points {
    let col_points = points.iter().filter(|p| p.x >= point.x && p.y > point.y).collect::<Vec<&point::Point>>();
    // println!("Point ({}, {}) has {} points below it in the same column", point.x, point.y, col_points.len());
    for second_point in col_points {
      if check(&point, &second_point, &points) {
        square_count += 1;
      }
    }
  }
  println!("Total squares found: {}", square_count);
}

fn check(point1: &point::Point, point2: &point::Point, points: &Vec<point::Point>) -> bool {
  let result: bool;
  if point1.x == point2.x {
    result = check_square(point1, point2, points);
  } else {
    result = check_rotated(point1, point2, points);
  }
  return result;
}

fn check_square(point1: &point::Point, point2: &point::Point, points: &Vec<point::Point>) -> bool {
  let size = point2.y - point1.y;
  let bottom_left_exists: bool = points.iter().any(|p| p.x == point1.x && p.y == point1.y + size);
  let bottom_right_exists: bool = points.iter().any(|p| p.x == point1.x + size && p.y == point1.y + size);
  let top_right_exists: bool = points.iter().any(|p| p.x == point1.x + size && p.y == point1.y);
  bottom_left_exists && bottom_right_exists && top_right_exists
}

fn check_rotated(point1: &point::Point, point2: &point::Point, points: &Vec<point::Point>) -> bool {
  let delta_x: i32 = (point2.x as i32 - point1.x as i32).into();
  let delta_y: i32 = (point2.y as i32 - point1.y as i32).into();

  if delta_x < 0 {
    // Substract in y calc as y goes positive as we go down
    let point3 = Point{ x: point1.x + delta_y as isize, y: point1.y - delta_x as isize };
    let point4 = Point{ x: point2.x + delta_y as isize, y: point2.y - delta_x as isize };
    let bottom_left_exist: bool = points.iter().any(|p| *p == point3 );
    let bottom_right_exist: bool = points.iter().any(|p| *p == point4 );
    return bottom_left_exist && bottom_right_exist;
  } else {
    let point3 = Point{ x: point1.x - delta_y as isize, y: point1.y + delta_x as isize };
    let point4 = Point{ x: point2.x - delta_y as isize, y: point2.y + delta_x as isize };
    let bottom_left_exist: bool = points.iter().any(|p| *p == point3);
    let bottom_right_exist: bool = points.iter().any(|p| *p == point4);
    return bottom_left_exist && bottom_right_exist;
  }
}
