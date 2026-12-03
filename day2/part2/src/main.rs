// Day 2, Part 2
#[path="../../../modules/readdata.rs"]
mod readdata;
use std::env;
use std::collections::HashMap;
use std::cmp::Ordering;

fn main() {
  println!("Day 2 - Part 2");
  let mut input_file:String = "../test.txt".to_string();
  let args: Vec<String> = env::args().collect();
  match args.len() {
    2 => {
      input_file = args[1].clone();
    },
  _ => {}
  }

  let data = readdata::read_input(&input_file);

  let mut lookup:HashMap<String, i32> = HashMap::new();
  let sequence: Vec<char> = Vec::from(['r','o','y','g','b','v']);
  for (first_idx, &first_char) in sequence.iter().enumerate() {
    for (second_idx, &second_char) in sequence.iter().enumerate() {
      let distance:i32 =match first_idx.cmp(&second_idx) {
        Ordering::Equal => 6,
        Ordering::Less => (second_idx - first_idx) as i32,
        Ordering::Greater => (6 + second_idx - first_idx) as i32,
      };
      lookup.insert(format!("{}{}", first_char, second_char), distance);
    }
  }

  for line in &data {
    let r_count = "r".repeat(line.chars().filter(|&c| c == 'r').count());
    let o_count = "o".repeat(line.chars().filter(|&c| c == 'o').count());
    let y_count = "y".repeat(line.chars().filter(|&c| c == 'y').count());
    let g_count = "g".repeat(line.chars().filter(|&c| c == 'g').count());
    let b_count = "b".repeat(line.chars().filter(|&c| c == 'b').count());
    let v_count = "v".repeat(line.chars().filter(|&c| c == 'v').count());
    let new_program = format!("{}{}{}{}{}{}", r_count, v_count, b_count, g_count, y_count, o_count);
    println!("Line {}: {}", line, get_program_length(&new_program, &lookup));
  }
}

fn get_program_length(line: &str, lookup: &HashMap<String, i32>) -> i32 {
  let process_line = format!("r{}", line);
  let mut line_segments:Vec<i32> = Vec::new();
  for idx in 0..process_line.len()-1 {
    let segment = &process_line[idx..idx+2]; 
    if let Some(value) = lookup.get(segment) {
      line_segments.push(*value);
    }
  }
  line_segments.iter().sum::<i32>()
}