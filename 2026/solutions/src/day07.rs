use anyhow::{Result, anyhow, bail};
use itertools::Itertools;
use std::{
  collections::{self, HashMap, HashSet},
  io::{self, Read},
};

use peg;

type Number = i32;

#[derive(Debug, Clone)]
enum Locator {
  At(Number, Number),
  Between(String, String),
  From(Number, Number, String),
}

peg::parser! {
  grammar parser() for str {

    rule _() = quiet!{[' ' | '\t' | '\n']*}

    rule __() = quiet!{[' ' | '\t' | '\n']+}
    rule number() -> Number
      = n:$(['0'..='9']+) {? n.parse().or(Err("Cant parse number")) }

    rule offset() -> Number = o:['+' | '-'] n:number() {
      if o == '+' { n } else { 0 - n }
    }
    rule thing() -> String = t:$(['A'..='Z']+) { t.to_owned() }

    rule location() -> Locator = location:(at() / between() / from()) { location }

    rule at() -> Locator = "at" _ x:number() "," y:number() { Locator::At(x, y) }
    rule between() -> Locator = "between" _ t1:thing() _ "and" _ t2:thing() { Locator::Between(t1, t2) }
    rule from() -> Locator = x:offset() "," y:offset() _ "from" _ t:thing() { Locator::From(x, y, t) }

    rule thing_location() -> (String, Locator) = t:thing() _ "is" _ l:location() { (t, l) }

    pub rule thing_locations() -> Vec<(String, Locator)> = _ l:(thing_location() ** __) _ { l }

  }
}

struct Finder {
  data: HashMap<String, Locator>,
}

impl Finder {
  pub fn new(data: HashMap<String, Locator>) -> Finder {
    // merge
    Self { data }
  }

  pub fn find_thing_rec(&self, x: &str) -> (Number, Number) {
    let l = self.data.get(x).expect("Can only solve for direct entries");

    match l {
      Locator::At(a, b) => (*a, *b),
      Locator::Between(t1, t2) => {
        let (t1x, t1y) = self.find_thing_rec(t1);
        let (t2x, t2y) = self.find_thing_rec(t2);
        ((t1x + t2x) / 2, (t1y + t2y) / 2)
      }
      Locator::From(dx, dy, t) => {
        let (tx, ty) = self.find_thing_rec(t);
        (tx + dx, ty + dy)
      }
    }
  }
}

fn main() -> Result<()> {
  let mut data = String::new();
  io::stdin().read_to_string(&mut data)?;

  let thing_locations_list = parser::thing_locations(&data)?;

  let locs = thing_locations_list
    .into_iter()
    .collect::<HashMap<String, Locator>>();

  let finder = Finder::new(locs);

  println!("{:?}", finder.find_thing_rec("SHOVEL"));
  println!("----");

  Ok(())
}
