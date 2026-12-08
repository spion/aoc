use anyhow::Result;
use std::{
  collections::HashMap,
  io::{self, Read},
};

use good_lp::{
  self, Expression, ProblemVariables, Solution, SolverModel, Variable, constraint, microlp,
  variable,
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

  pub fn lp_solve(&self) -> (Number, Number) {
    let mut vars = HashMap::<String, (Variable, Variable)>::new();
    let mut p = ProblemVariables::new();
    fn create_vars(
      p: &mut ProblemVariables,
      vars: &mut HashMap<String, (Variable, Variable)>,
      thing: &str,
    ) {
      if vars.contains_key(thing) {
        return;
      }
      let (vx, vy) = (
        p.add(variable().min(0).integer()),
        p.add(variable().min(0).integer()),
      );
      vars.insert(thing.to_owned(), (vx, vy));
    }

    // step 1: add all the variables
    self.data.iter().for_each(|(thing, locator)| match locator {
      Locator::At(_, _) => create_vars(&mut p, &mut vars, thing),
      Locator::Between(other1, other2) => {
        create_vars(&mut p, &mut vars, thing);
        create_vars(&mut p, &mut vars, other1);
        create_vars(&mut p, &mut vars, other2);
      }
      Locator::From(_, _, other) => {
        create_vars(&mut p, &mut vars, thing);
        create_vars(&mut p, &mut vars, other);
      }
    });

    //step 2: add all the constraints
    let mut model = p.minimise(0).using(microlp);
    for (thing, locator) in self.data.iter() {
      match locator {
        Locator::At(x, y) => {
          let (vx, vy) = vars.get(thing).unwrap();
          let con1 = constraint!(*vx == *x);
          let con2 = constraint!(*vy == *y);
          model = model.with(con1).with(con2);
        }
        Locator::Between(t1, t2) => {
          let (vx, vy) = vars.get(thing).unwrap();
          let (t1x, t1y) = vars.get(t1).unwrap();
          let (t2x, t2y) = vars.get(t2).unwrap();
          let con1 = constraint!(*vx == (*t1x + *t2x) / 2);
          let con2 = constraint!(*vy == (*t1y + *t2y) / 2);
          model = model.with(con1).with(con2);
        }
        Locator::From(dx, dy, t) => {
          let (vx, vy) = vars.get(thing).unwrap();
          let (tx, ty) = vars.get(t).unwrap();
          let con1 = constraint!(*vx == *tx + *dx);
          let con2 = constraint!(*vy == *ty + *dy);
          model = model.with(con1).with(con2);
        }
      }
    }

    let solution = model.solve().unwrap();
    let (xx, xy) = vars.get("X").unwrap();

    (solution.value(*xx) as Number, solution.value(*xy) as Number)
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

  println!("{:?}", finder.lp_solve());

  Ok(())
}
