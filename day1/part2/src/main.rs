// Day 1, Part 2
#[path="../../../modules/readdata.rs"]
mod readdata;
use std::env;
use std::collections::HashMap;

#[derive(Debug, Eq, Ord, PartialOrd, PartialEq)]
struct DataCount {
  text: String,
  count: i32,
}

// impl Ord for DataCount {
//   fn cmp(&self, other: &Self) -> std::cmp::Ordering {
//     let order = self.count.cmp(&other.count);
//     if order == std::cmp::Ordering::Equal {
//       self.text.cmp(&other.text)
//     } else {
//       order
//     }
//   }
// }

fn main() {
  println!("Day 1 - Part 2");
  let mut input_file:String = "../test.txt".to_string();
  let args: Vec<String> = env::args().collect();
  match args.len() {
    2 => {
      input_file = args[1].clone();
    },
  _ => {}
  }

  let data = readdata::read_input(&input_file);
  let mut data_map: HashMap<String, DataCount> = HashMap::new();
  for line in data {
    let data_count = DataCount {
      text: line.clone(),
      count: 0,
    };
    let count = data_map.entry(line.clone()).or_insert(data_count);
    count.count += 1;
  }
  let mut result = data_map.values().collect::<Vec<&DataCount>>();

  result.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.text.cmp(&b.text)));
  result.reverse();
  result.truncate(3);
  println!("Top 3 results:");
  for item in &result {
    println!("{} - {}", item.text, item.count);
  }
  let answer = result.iter().map(|item| item.text.parse::<i64>().unwrap()).product::<i64>();
  println!("Answer: {}", answer);
}
