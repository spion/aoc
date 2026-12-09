use anyhow::Result;
use std::io::{self, Read};

fn extend(s: &str, maxl: usize) -> String {
  let mut sv = s.to_owned();
  let mut k = 0;
  while sv.len() < maxl {
    let sub = &sv[k..(k + k + 1)].chars().rev().collect::<String>();
    sv += sub;
    k += 1;
  }
  sv
}

fn main() -> Result<()> {
  let mut data = String::new();
  io::stdin().read_to_string(&mut data)?;

  let vals = data
    .trim()
    .split("\n")
    .map(|v| v.split(":").skip(1).next().unwrap())
    .collect::<Vec<_>>();

  let seed = vals[0].trim();
  let offset: usize = vals[1].trim().parse()?;
  let plen: usize = vals[2].trim().parse()?;

  let news = extend(seed, offset + plen + 1);

  //println!("{}", news);
  println!("{}", &news[(offset - 1)..(offset + plen)]);

  let real_offset = offset + 100000000000000;

  // n * (n + 1) /  2 = real_offset + seed.length()

  let total_added = real_offset - seed.len();

  let mut min_it = ((8 * (total_added + 1)).isqrt() - 1) / 2;

  if min_it * (min_it + 1) / 2 < total_added {
    min_it += 1;
  }

  println!("{}", min_it);

  let big_s = extend(&seed, seed.len() + min_it * 2);

  let big_substr = big_s[seed.len() + min_it..(seed.len() + 2 * min_it)]
    .chars()
    .rev()
    .collect::<String>();

  let big_start = (min_it - 1) * min_it / 2;
  //let big_end = min_it * (min_it + 1) / 2;

  let big_real_offset = real_offset - big_start;

  println!(
    "{}",
    &big_substr[(big_real_offset)..(big_real_offset + plen)]
  );

  Ok(())
}
