use anyhow::{Result, anyhow, bail};
use itertools::Itertools;
use std::{
  collections::{HashMap, HashSet},
  io::{self, Read},
};

use peg;

type Number = i32;

#[derive(Debug, Clone)]
enum Locator {
  At(Number, Number),
  Between(String, String),
  From(Number, Number, String),
  Extrapolate(String, String),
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
  expanded: HashMap<String, Vec<Locator>>,
}

impl Finder {
  pub fn new(data: HashMap<String, Locator>) -> Finder {
    Self {
      data: data,
      expanded: HashMap::new(),
    }
  }

  pub fn known_keys(&self) -> HashSet<String> {
    self
      .data
      .keys()
      .chain(self.expanded.keys())
      .map(|x| x.clone())
      .collect::<HashSet<_>>()
  }

  pub fn expand(&mut self) {
    let candidates = self
      .data
      .iter()
      .flat_map(|(k, v)| match v {
        Locator::From(dx, dy, t) => {
          vec![(t.clone(), Locator::From(0 - dx, 0 - dy, k.clone()))]
        }
        Locator::Between(t1, t2) => {
          vec![
            (t1.clone(), Locator::Extrapolate(t2.clone(), k.clone())),
            (t2.clone(), Locator::Extrapolate(t1.clone(), k.clone())),
          ]
        }
        _ => vec![],
      })
      .into_group_map();

    self.expanded = candidates;
  }

  fn resolve_loc(&self, l: &Locator, new_visited: &HashSet<String>) -> Result<(Number, Number)> {
    println!("Resolving {:?}", l);
    let c = match l {
      Locator::At(a, b) => (*a, *b),
      Locator::Between(t1, t2) => {
        let (t1x, t1y) = self.find_thing_v(t1, &new_visited)?;
        let (t2x, t2y) = self.find_thing_v(t2, &new_visited)?;
        ((t1x + t2x) / 2, (t1y + t2y) / 2)
      }
      Locator::From(dx, dy, t) => {
        let (tx, ty) = self.find_thing_v(t, &new_visited)?;
        (tx + dx, ty + dy)
      }
      Locator::Extrapolate(t1, t2) => {
        let (t1x, t1y) = self.find_thing_v(t1, &new_visited)?;
        let (t2x, t2y) = self.find_thing_v(t2, &new_visited)?;

        (t1x + (t2x - t1x) / 2, t1y + (t2y - t1y) / 2)
      }
    };

    println!("Success resolving {:?}: {:?}", l, c);

    Ok(c)
  }

  pub fn find_thing_v(&self, x: &str, visited: &HashSet<String>) -> Result<(Number, Number)> {
    if visited.contains(x) {
      bail!("Circular");
    }

    let mut new_visited = visited.clone();
    new_visited.insert(x.to_string());

    println!("Candidates for {}", x);
    let v = self
      .data
      .get(x)
      .ok_or(anyhow!("Not found"))
      .and_then(|v| self.resolve_loc(v, &new_visited))
      .or_else(|_| {
        self
          .expanded
          .get(x)
          .ok_or(anyhow!("Not found"))
          .and_then(|v| {
            v.iter()
              .filter_map(|item| self.resolve_loc(item, &new_visited).ok())
              .next()
              .ok_or(anyhow!("All failed"))
          })
      })?;

    println!("Resolved {}: {:?}", x, v);
    Ok(v)
  }

  pub fn find_thing(&self, x: &str) -> (Number, Number) {
    self
      .find_thing_v(x, &HashSet::new())
      .expect("Still not found")
  }
}

fn main() -> Result<()> {
  let mut data = String::new();
  io::stdin().read_to_string(&mut data)?;

  let thing_locations_list = parser::thing_locations(&data)?;

  let locs = thing_locations_list
    .into_iter()
    .collect::<HashMap<String, Locator>>();

  let mut finder = Finder::new(locs);

  println!("{:?}", finder.find_thing("SHOVEL"));
  println!("----");
  finder.expand();
  //println!("{:?}", finder.find_thing("X"));

  println!("{:?}", finder.find_thing("X"));

  for k in finder.known_keys() {
    match finder.find_thing_v(&k, &HashSet::new()) {
      Ok(v) => println!("{} is known: {:?}", k, v),
      Err(_) => println!("{} is not known", k),
    }
  }

  Ok(())
}
