use anyhow::Result;
use std::{
  collections::HashSet,
  io::{self, Read},
};

type Number = u32;

#[derive(Debug)]
enum Button {
  App(Number),
  Div(Number),
  Mul(Number),
  Subst(Number, Number),
  Oct,
  Bksp,
}

peg::parser! {
  grammar buttons_parser() for str {

    rule enclosed_button() -> Button
      = "[" b:(subst() / app() / div() / mul() / oct() / bksp()) "]" { b }


    rule number() -> Number
      = n:$(['0'..='9']+) {? n.parse().or(Err("Cant parse number")) }

    rule _() = quiet!{[' ' | '\t' | '\n']*}

    rule subst() -> Button = f:number() "->" t:number() { Button::Subst(f,t) }
    rule app()   -> Button = d:number() { Button::App(d) }
    rule mul()   -> Button = "*" d:number() { Button::Mul(d) }
    rule div()   -> Button = "/" d:number() { Button::Div(d) }
    rule oct()   -> Button = "oct" { Button::Oct }
    rule bksp()  -> Button = "bksp" { Button::Bksp }


    pub rule button_list() -> Vec<Button>
      = _ l:(enclosed_button() ** " ") _ { l }
  }
}

fn run(button: &Button, value: &Number) -> Number {
  match button {
    Button::App(n) => value * 10 + n,
    Button::Div(n) => value / n,
    Button::Mul(n) => value * n,
    Button::Subst(x, y) => value
      .to_string()
      .replace(&x.to_string(), &y.to_string())
      .parse()
      .expect("Remains valid number after replace"),
    Button::Oct => format!("{value:o}")
      .parse()
      .expect("Remains valid number after octal"),
    Button::Bksp => value / 10,
  }
}

const MAX_VALUE: Number = 9999;

fn main() -> Result<()> {
  let mut data = String::new();
  io::stdin().read_to_string(&mut data)?;

  let buttons = buttons_parser::button_list(&data)?;

  let mut found_map: HashSet<Number> = HashSet::new();
  found_map.insert(0);

  loop {
    let new_numbers = found_map
      .iter()
      .flat_map(|v| buttons.iter().map(|b| run(b, v)))
      .filter(|v| v <= &MAX_VALUE && !found_map.contains(v))
      .collect::<HashSet<_>>();

    if new_numbers.len() < 1 {
      break;
    }

    found_map.extend(&new_numbers);
  }

  let result: Number = found_map.iter().sum();

  println!("{}", result);
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_run() {
    assert_eq!(run(&Button::App(2), &2), 22);
    assert_eq!(run(&Button::Div(2), &5), 2);
    assert_eq!(run(&Button::Mul(9), &8), 72);
    assert_eq!(run(&Button::Subst(1, 2), &1212), 2222);
    assert_eq!(run(&Button::Oct, &123), 173);
    assert_eq!(run(&Button::Oct, &173), 255);
    assert_eq!(run(&Button::Bksp, &173), 17);
    assert_eq!(run(&Button::Bksp, &179), 17);
  }
}

/*
[9] [*9] [/2] [1->9] [oct] [bksp]
*/
