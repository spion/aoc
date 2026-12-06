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

    rule subst() -> Button = from:number() "->" to:number() { Button::Subst(from, to) }
    rule app()   -> Button = d:number() { Button::App(d) }
    rule mul()   -> Button = "*" n:number() { Button::Mul(n) }
    rule div()   -> Button = "/" n:number() { Button::Div(n) }
    rule oct()   -> Button = "oct" { Button::Oct }
    rule bksp()  -> Button = "bksp" { Button::Bksp }


    pub rule button_list() -> Vec<Button>
      = _ l:(enclosed_button() ** " ") _ { l }
  }
}

fn press(button: &Button, value: &Number) -> Number {
  match button {
    Button::App(d) => value * 10 + d,
    Button::Div(n) => value / n,
    Button::Mul(n) => value * n,
    Button::Subst(from, to) => value
      .to_string()
      .replace(&from.to_string(), &to.to_string())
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

  let mut reached_numbers = HashSet::from([0]);
  let mut reached_previously = reached_numbers.clone();

  loop {
    let newly_reached = reached_previously
      .iter()
      .flat_map(|v| buttons.iter().map(|b| press(b, v)))
      .filter(|v| v <= &MAX_VALUE && !reached_numbers.contains(v))
      .collect::<HashSet<_>>();

    if newly_reached.is_empty() {
      break;
    }

    reached_numbers.extend(&newly_reached);
    reached_previously = newly_reached;
  }

  let result: Number = reached_numbers.iter().sum();

  println!("{}", result);
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_press() {
    assert_eq!(press(&Button::App(2), &2), 22);
    assert_eq!(press(&Button::Div(2), &5), 2);
    assert_eq!(press(&Button::Mul(9), &8), 72);
    assert_eq!(press(&Button::Subst(1, 2), &1212), 2222);
    assert_eq!(press(&Button::Oct, &123), 173);
    assert_eq!(press(&Button::Oct, &173), 255);
    assert_eq!(press(&Button::Bksp, &173), 17);
    assert_eq!(press(&Button::Bksp, &179), 17);
  }
}

/*
[9] [*9] [/2] [1->9] [oct] [bksp]
*/
