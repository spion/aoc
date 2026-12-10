use anyhow::{Result, bail};
use rayon::prelude::*;
use std::{
  collections::{HashMap, HashSet},
  io::{self, Read},
};
use strum::VariantArray;

#[derive(Clone, Copy, VariantArray, Debug, PartialEq, Eq, Hash)]
enum Tile {
  // Binary scheme: above-left-below-right
  #[strum(serialize = "#")]
  Obs = 0b0000,
  #[strum(serialize = ".")]
  Dmg = 0b1111,
  #[strum(serialize = "|")]
  Ver = 0b1010,
  #[strum(serialize = "-")]
  Hor = 0b0101,
  #[strum(serialize = "F")]
  BR = 0b0011,
  #[strum(serialize = "7")]
  BL = 0b0110,
  #[strum(serialize = "L")]
  AR = 0b1001,
  #[strum(serialize = "J")]
  AL = 0b1100,
}

impl Tile {
  pub fn from_char(c: char) -> Result<Tile> {
    match c {
      '#' => Ok(Tile::Obs),
      '.' => Ok(Tile::Dmg),
      '|' => Ok(Tile::Ver),
      '-' => Ok(Tile::Hor),
      'F' => Ok(Tile::BR),
      '7' => Ok(Tile::BL),
      'L' => Ok(Tile::AR),
      'J' => Ok(Tile::AL),
      _ => bail!("Error"),
    }
  }

  pub fn can_neighbor_h(self, t: Tile) -> bool {
    let left_prong_t = (t as u8 & 0b0100) >> 2;
    let right_prong_self = self as u8 & 0b0001;
    return left_prong_t == right_prong_self || Tile::Dmg == self || Tile::Dmg == t;
  }

  pub fn can_neighbor_v(self, t: Tile) -> bool {
    let bottom_prong_self = (self as u8 & 0b0010) >> 1;
    let top_prong_t = (t as u8 & 0b1000) >> 3;
    return bottom_prong_self == top_prong_t || Tile::Dmg == self || Tile::Dmg == t;
  }

  pub fn connect_h(self, t: Tile) -> bool {
    let left_prong_t = (t as u8 & 0b0100) >> 2;
    let right_prong_self = self as u8 & 0b0001;
    return left_prong_t & right_prong_self == 1;
  }

  pub fn connect_v(self, t: Tile) -> bool {
    let bottom_prong_self = (self as u8 & 0b0010) >> 1;
    let top_prong_t = (t as u8 & 0b1000) >> 3;
    return bottom_prong_self & top_prong_t == 1;
  }

  pub fn surround(self, a: Tile, l: Tile, b: Tile, r: Tile) -> bool {
    a.can_neighbor_v(self)
      && self.can_neighbor_v(b)
      && l.can_neighbor_h(self)
      && self.can_neighbor_h(r)
  }
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Board {
  board: Vec<Vec<Tile>>,
}
// Restrictions map
// left: horizontal forcers: F, L, - => -, J, 7
// right: inverse horizontal forcers
// above: vertical forcers: F, 7, | => |, L, J
// below: vertical forcers - inverse

impl Board {
  fn new(board: Vec<Vec<Tile>>) -> Board {
    Self { board }
  }
  fn get(&self, x: usize, y: usize, dx: i64, dy: i64) -> Result<Tile> {
    let x2 = x as i64 + dx;
    let y2 = y as i64 + dy;
    if x2 < 0 || y2 < 0 || x2 >= self.board[0].len() as i64 || y2 >= self.board.len() as i64 {
      bail!("Out of bounds");
    } else {
      Ok(self.board[y2 as usize][x2 as usize])
    }
  }
  fn valid(&self, x: usize, y: usize) -> Vec<Tile> {
    let a = self.get(x, y, 0, -1).unwrap_or(Tile::Obs);
    let l = self.get(x, y, -1, 0).unwrap_or(Tile::Obs);
    let b = self.get(x, y, 0, 1).unwrap_or(Tile::Obs);
    let r = self.get(x, y, 1, 0).unwrap_or(Tile::Obs);

    let remaining = Tile::VARIANTS
      .iter()
      .copied()
      .filter(|v| v.surround(a, l, b, r) && *v != Tile::Dmg && *v != Tile::Obs)
      .collect::<Vec<_>>();

    return remaining;
  }

  fn repair_half(&mut self) {
    loop {
      let mut new_ones = false;
      for y in 0..self.board.len() {
        for x in 0..self.board[0].len() {
          if self.board[y][x] != Tile::Dmg {
            continue;
          }
          match self.valid(x, y)[..] {
            [v] => {
              self.board[y][x] = v;
              new_ones = true;
            }
            _ => {}
          }
        }
      }
      if !new_ones {
        break;
      }
    }
  }

  fn clone_with_set(&self, x: usize, y: usize, v: Tile) -> Board {
    let mut c = self.clone();
    c.board[y][x] = v;
    c
  }

  fn get_possible_next_states(&self, allow_loop: bool) -> Vec<Board> {
    let mut v: Vec<Self> = vec![];

    for y in 0..self.board.len() {
      for x in 0..self.board[0].len() {
        if self.board[y][x] != Tile::Dmg {
          continue;
        }
        let options = self.valid(x, y);

        // all but Dmg and Obs possible, skip unconstrained tile
        if options.len() == (Tile::VARIANTS.len() - 2) {
          continue;
        }
        if v.len() > 0 && options.len() > v.len() {
          continue;
        }
        v = options
          .iter()
          .map(|o| self.clone_with_set(x, y, *o))
          .filter(|b| allow_loop || !b.has_loop(x, y))
          .collect();
      }
    }
    v
  }

  fn connected_neighbors(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
    let t1 = self.board[y][x];
    let a = self.get(x, y, 0, -1).unwrap_or(Tile::Obs);
    let l = self.get(x, y, -1, 0).unwrap_or(Tile::Obs);
    let b = self.get(x, y, 0, 1).unwrap_or(Tile::Obs);
    let r = self.get(x, y, 1, 0).unwrap_or(Tile::Obs);
    let mut xs: Vec<(usize, usize)> = vec![];
    if a.connect_v(t1) && a != Tile::Dmg {
      xs.push((x, y - 1));
    }
    if t1.connect_v(b) && b != Tile::Dmg {
      xs.push((x, y + 1));
    }
    if l.connect_h(t1) && l != Tile::Dmg {
      xs.push((x - 1, y));
    }
    if t1.connect_h(r) && r != Tile::Dmg {
      xs.push((x + 1, y));
    }
    xs
  }

  fn has_loop(&self, x: usize, y: usize) -> bool {
    let start: (usize, usize) = (x, y);

    let mut current = [start].into_iter().collect::<HashSet<_>>();
    let mut passed = current.clone();

    loop {
      let newones = current
        .iter()
        .flat_map(|(x, y)| self.connected_neighbors(*x, *y))
        .filter(|item| !passed.contains(item))
        .collect::<Vec<_>>();

      match newones[..] {
        [a, b] if a == b => return true,
        [_, _] => {}
        _ => break,
      }

      current = newones.into_iter().collect();
      passed.extend(current.clone());
    }
    false
  }

  fn repair_full(&self) -> Option<Board> {
    let mut current_states = [self.clone()].into_iter().collect::<HashSet<_>>();

    let mut remaining_items = self
      .board
      .iter()
      .map(|l| l.iter().filter(|v| **v == Tile::Dmg).count())
      .sum::<usize>();

    loop {
      let possible_next_states = current_states
        .par_iter()
        .map(|s| s.get_possible_next_states(remaining_items == 1))
        .flatten()
        .collect::<HashSet<_>>();
      if possible_next_states.len() < 1 {
        break;
      }
      remaining_items -= 1;
      current_states = possible_next_states;
    }
    current_states
      .into_iter()
      .filter(|b| b.is_singlepath())
      .next()
  }

  fn is_singlepath(&self) -> bool {
    // If its a single connection link, we should be able to reach
    // every non obstruction from it.
    let start: (usize, usize) = (0, 0);

    let mut current = [start].into_iter().collect::<HashSet<_>>();
    let mut passed = current.clone();

    loop {
      let newones = current
        .iter()
        .flat_map(|(x, y)| self.connected_neighbors(*x, *y))
        .filter(|item| !passed.contains(item))
        .collect::<HashSet<_>>();
      if newones.len() < 1 {
        break;
      }
      passed.extend(newones.clone());
      current = newones;
    }
    passed.len()
      == self
        .board
        .iter()
        .flat_map(|l| l)
        .filter(|v| **v != Tile::Obs)
        .count()
  }

  fn price(&self) -> u64 {
    let prices: HashMap<Tile, u64> = [
      (Tile::Ver, 2),
      (Tile::Hor, 3),
      (Tile::BR, 5),
      (Tile::BL, 7),
      (Tile::AR, 11),
      (Tile::AL, 13),
    ]
    .into_iter()
    .collect();

    let mut sum: u64 = 0;
    for y in 0..self.board.len() {
      for x in 0..self.board[0].len() {
        let v = self.board[y][x];
        let base_price = prices.get(&v).unwrap_or(&0);
        sum += ((1 + y + x * 1000) as u64) * base_price;
      }
    }
    sum
  }
}
fn main() -> Result<()> {
  let mut data = String::new();
  io::stdin().read_to_string(&mut data)?;

  let board_data = data
    .trim()
    .lines()
    .map(|l| {
      l.chars()
        .map(|c| Tile::from_char(c).expect("valid"))
        .collect::<Vec<_>>()
    })
    .collect::<Vec<_>>();

  let mut board = Board::new(board_data);
  board.repair_half();
  let price = board.price();
  println!("{}", price);

  let f_board = board.repair_full();
  println!("{:?}", f_board.map(|b| b.price()));
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_tile() {
    assert!((Tile::Obs).can_neighbor_h(Tile::BR));
    assert!((Tile::BR).surround(Tile::Obs, Tile::Obs, Tile::Dmg, Tile::Dmg));
    assert!((Tile::BR).can_neighbor_h(Tile::Hor));
    assert!((Tile::Hor).can_neighbor_h(Tile::BL));
    assert!((Tile::Obs).can_neighbor_v(Tile::Hor));
    assert!((Tile::Hor).can_neighbor_v(Tile::Dmg));

    assert!((Tile::Hor).surround(Tile::Obs, Tile::BR, Tile::Dmg, Tile::BL));
  }
}
