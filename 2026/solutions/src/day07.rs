use anyhow::Result;
use itertools::Itertools;
use std::{
  collections::{HashMap, HashSet},
  io::{self, Read},
};

use good_lp::{
  self, Expression, ProblemVariables, Solution, SolverModel, Variable, constraint, microlp,
  variable,
};

use peg;

use crate::parser::thing_locations;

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

fn main() -> Result<()> {
  let mut data = String::new();
  io::stdin().read_to_string(&mut data)?;

  let thing_locations_list = parser::thing_locations(&data)?;

  let mut vars = HashMap::<String, (Variable, Variable)>::new();
  let mut p = ProblemVariables::new();

  fn relevant_subset(
    thing_locations_list: Vec<(String, Locator)>,
    starting_points: &Vec<String>,
  ) -> HashSet<String> {
    let grouped = thing_locations_list
      .iter()
      .into_group_map_by(|(k, _)| k.clone());
    let mut relevant = HashSet::<String>::new();
    let mut to_visit = starting_points.clone().into_iter().collect::<HashSet<_>>();
    while to_visit.len() > 0 {
      let mut next_round = HashSet::<String>::new();
      for current in to_visit {
        let adding = grouped
          .get(&current)
          .iter()
          .flat_map(|v| {
            v.iter()
              .map(|(k, l)| match l {
                Locator::At(_, _) => vec![k.clone()],
                Locator::Between(t1, t2) => vec![k.clone(), t1.clone(), t2.clone()],
                Locator::From(_, _, t) => vec![k.clone(), t.clone()],
              })
              .flatten()
          })
          .collect::<HashSet<_>>()
          .into_iter()
          .filter(|x| !relevant.contains(x))
          .collect::<HashSet<_>>();
        next_round.extend(adding);
      }
      relevant.extend(next_round.clone());
      to_visit = next_round;
    }
    relevant
  }

  fn relevant_v2(thing_locations_list: Vec<(String, Locator)>) -> HashSet<String> {
    return thing_locations_list
      .iter()
      .map(|(k, l)| match l {
        Locator::At(_, _) => vec![k.clone()],
        Locator::Between(t1, t2) => vec![k.clone(), t1.clone(), t2.clone()],
        Locator::From(_, _, t) => vec![k.clone(), t.clone()],
      })
      .flatten()
      .collect::<HashSet<_>>();
  }

  fn create_vars(
    p: &mut ProblemVariables,
    vars: &mut HashMap<String, (Variable, Variable)>,
    thing: &str,
  ) {
    if vars.contains_key(thing) {
      return;
    }
    let (vx, vy) = (p.add(variable().min(0)), p.add(variable().min(0)));
    vars.insert(thing.to_owned(), (vx, vy));
  }

  // step 1: add all the variables
  let vars_subset = relevant_v2(
    thing_locations_list.clone(),
    // &vec!["X".to_owned(), "SHOVEL".to_owned()],
  );

  vars_subset
    .iter()
    .for_each(|thing| create_vars(&mut p, &mut vars, thing));

  //step 2: add all the constraints
  let mut model = p.minimise(0).using(microlp);
  for (thing, locator) in thing_locations_list.iter() {
    if !vars_subset.contains(thing) {
      continue;
    }
    match locator {
      Locator::At(x, y) => {
        let (vx, vy) = vars.get(thing).unwrap();
        let con1 = constraint!(*vx == *x);
        let con2 = constraint!(*vy == *y);
        model = model.with(con1).with(con2);
      }
      Locator::Between(t1, t2) if vars_subset.contains(t1) && vars_subset.contains(t2) => {
        let (vx, vy) = vars.get(thing).unwrap();
        let (t1x, t1y) = vars.get(t1).unwrap();
        let (t2x, t2y) = vars.get(t2).unwrap();
        let con1 = constraint!(*vx == (*t1x + *t2x) / 2);
        let con2 = constraint!(*vy == (*t1y + *t2y) / 2);
        model = model.with(con1).with(con2);
      }
      Locator::From(dx, dy, t) if vars_subset.contains(t) => {
        let (vx, vy) = vars.get(thing).unwrap();
        let (tx, ty) = vars.get(t).unwrap();
        let con1 = constraint!(*vx == *tx + *dx);
        let con2 = constraint!(*vy == *ty + *dy);
        model = model.with(con1).with(con2);
      }
      _ => {}
    }
  }

  let solution = model.solve().unwrap();
  let (xx, xy) = vars.get("X").unwrap();

  println!(
    "{:?}",
    (solution.value(*xx) as Number, solution.value(*xy) as Number)
  );

  Ok(())
}
