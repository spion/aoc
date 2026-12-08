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
  expanded: HashMap<String, (Number, Number)>,
  extra_paths: HashMap<String, Vec<Locator>>,
}

impl Finder {
  pub fn new(data: HashMap<String, Locator>) -> Finder {
    let extra_base_paths = Self::expanded_paths(&data);
    let extra_from_paths = Self::expanded_delta_paths(&extra_base_paths);
    // merge
    let extra_paths = extra_base_paths
      .into_iter()
      .chain(extra_from_paths.into_iter())
      .into_group_map()
      .into_iter()
      .map(|(k, v)| (k, v.into_iter().flatten().collect()))
      .collect::<HashMap<String, Vec<Locator>>>();

    Self {
      data,
      expanded: HashMap::new(),
      extra_paths,
    }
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
      Locator::Extrapolate(t1, t2) => {
        let (t1x, t1y) = self.find_thing_rec(t1);
        let (t2x, t2y) = self.find_thing_rec(t2);

        (t1x + (t2x - t1x), t1y + (t2y - t1y))
      }
    }
  }

  fn expanded_paths(data: &HashMap<String, Locator>) -> HashMap<String, Vec<Locator>> {
    data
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
      .into_group_map()
  }

  fn expanded_delta_paths(data: &HashMap<String, Vec<Locator>>) -> HashMap<String, Vec<Locator>> {
    // for every From locator, any Extrapolate locator that references it can be used to create a new From locator in the opposite direction

    data
      .iter()
      .flat_map(|(k, v)| v.iter().map(move |x| (k, x)))
      .flat_map(|(located_item, v)| match v {
        Locator::From(dx, dy, from_item) => data
          .iter()
          .flat_map(|(k, v)| v.iter().map(move |x| (k, x)))
          .flat_map(|(extrapolated_item, other_v)| match other_v {
            Locator::Extrapolate(t1, t2) if (t1 == located_item && t2 == from_item) => {
              vec![
                ((
                  t2.clone(),
                  Locator::From(*dx, *dy, extrapolated_item.clone()),
                )),
                ((
                  extrapolated_item.clone(),
                  Locator::From(-dx, -dy, t2.clone()),
                )),
              ]
            }

            Locator::Extrapolate(t1, t2) if (t2 == located_item && t1 == from_item) => {
              // located_item is the second item in the Extrapolate, and from_item is the
              // first item, so we can create a new From locator for the other item
              println!(
                "Delta extrapolate: {} -> {} -> {}",
                t1, t2, extrapolated_item
              );
              vec![
                (
                  t2.clone(),
                  Locator::From(-dx, -dy, extrapolated_item.clone()),
                ),
                (
                  extrapolated_item.clone(),
                  Locator::From(*dx, *dy, t2.clone()),
                ),
              ]
            }
            _ => vec![],
          })
          .collect::<Vec<_>>(),
        _ => vec![],
      })
      .into_group_map()
  }

  pub fn find_one_level(&self, loc: &Locator) -> Result<(Number, Number)> {
    let r = match loc {
      Locator::At(a, b) => (*a, *b),
      Locator::Between(t1, t2) => {
        let (t1x, t1y) = self.expanded.get(t1).ok_or(anyhow!("none"))?;
        let (t2x, t2y) = self.expanded.get(t2).ok_or(anyhow!("none"))?;
        ((t1x + t2x) / 2, (t1y + t2y) / 2)
      }
      Locator::From(dx, dy, t) => {
        let (tx, ty) = self.expanded.get(t).ok_or(anyhow!("none"))?;
        (tx + dx, ty + dy)
      }
      Locator::Extrapolate(t1, t2) => {
        let (t1x, t1y) = self.expanded.get(t1).ok_or(anyhow!("none"))?;
        let (t2x, t2y) = self.expanded.get(t2).ok_or(anyhow!("none"))?;

        (t1x + (t2x - t1x) / 2, t1y + (t2y - t1y) / 2)
      }
    };

    Ok(r)
  }

  fn resolve_more(&mut self) -> bool {
    let mut found = false;
    let items = self.data.iter().chain(
      self
        .extra_paths
        .iter()
        .flat_map(|(k, v)| v.iter().map(move |x| (k, x))),
    );
    for (k, v) in items {
      if let Ok(v) = self.find_one_level(v)
        && !self.expanded.contains_key(k)
      {
        found = true;
        println!("Found {}: {:?}", k, v);
        self.expanded.insert(k.clone(), v);
      }
    }
    found
  }

  pub fn expand(&mut self) {
    while self.resolve_more() {}
  }

  pub fn get_from_resolved(&self, x: &str) -> Option<(Number, Number)> {
    self.expanded.get(x).copied()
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

  println!("{:?}", finder.find_thing_rec("SHOVEL"));
  println!("----");
  finder.expand();

  let x = finder
    .get_from_resolved("X")
    .ok_or(anyhow!("Could not find X"))?;
  println!("X: {:?}", x);

  Ok(())
}
