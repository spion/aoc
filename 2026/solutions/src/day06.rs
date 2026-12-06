use anyhow::Result;
use std::{
  collections::{HashMap, HashSet},
  io::{self, Read},
};

use itertools::Itertools;

type Number = i32;

peg::parser! {
  grammar parser() for str {

    rule _() = quiet!{[' ' | '\t' | '\n']*}

    rule __() = quiet!{[' ' | '\t' | '\n']+}
    rule number() -> Number
      = n:$(['0'..='9']+) {? n.parse().or(Err("Cant parse number")) }

    rule light_list() -> Vec<Number> = l:(number() ** ",") { l }
    rule light_links() -> Vec<(Number, Number)>
      = from:number() "-" l:light_list() { l.into_iter().flat_map(|v| vec![(from, v), (v, from)]).collect() }


    pub rule all_light_links() -> Vec<(Number, Number)> = _ l:(light_links() ** __) _ {
      l.into_iter().flat_map(|v| v).collect()
    }
  }
}

const L1_C: (Number, Number) = (47, 30);
const L2_C: (Number, Number) = (29, 59);
const L3_C: (Number, Number) = (56, 35);

// For part 2 we need two functions
// fn1: compute the coordinates of a square, given an orientation.
// The orientation is the top-left point, its chosen neighbor along X axis, and its chosen neighbor along Y axis
// The computation involves walking the square until reaching square_items.len() / 4 distance from a corner, then changing direction
//
// fn2: compute the orientation of an inner square, given the orientation of an outer square or None (to pick an orientation for outermost)
// None is for the outermost square, and here we simply make a choice.
// With those two functions, we can compute the coordinates of all squares by

// Then from L1, given its (xr, yr), and knowing its (xp, yp), we need to decide whether
// xr = yp; xr = L - yp, xr = xp, xr = L - xp
//
// Once thats decided, and we have whether xr is along xp or yp respectively, then yr = (yp|xp) or L - (yp|xp)
// The main issue is whether this will be enough (why get 3 coordinates if yes?) so there might be gap in thinking here.
// I think there are multiple solutions depending on rotation (4 possibilities) and flip horizontal/vertical
//

fn non_visited_links(
  v: &Number,
  links: &HashMap<Number, Vec<(Number, Number)>>,
  visited: &HashSet<Number>,
) -> Vec<Number> {
  links
    .get(v)
    .expect("everything has links")
    .iter()
    .filter(|(_, v)| !visited.contains(v))
    .map(|(_, v)| *v)
    .collect()
}

fn move_dir(coord: (Number, Number), direction: (Number, Number)) -> (Number, Number) {
  match (coord, direction) {
    ((x, y), (dx, dy)) => (x + dx, y + dy),
  }
}

fn autogen_reference(
  compute_set: &HashSet<Number>,
  links: &HashMap<Number, Vec<(Number, Number)>>,
  outer: &HashSet<Number>,
) -> (Number, Number, Number) {
  let corner = compute_set
    .iter()
    .filter(|v| non_visited_links(v, links, outer).len() == 2)
    .next()
    .expect("At least one corner");
  let neighbors = non_visited_links(corner, links, outer);
  (*corner, neighbors[0], neighbors[1])
}

fn compute_coordinates(
  maybe_reference: &Option<(Number, Number, Number)>,
  corner_xy: &Option<(Number, Number)>,
  compute_set: &HashSet<Number>,
  links: &HashMap<Number, Vec<(Number, Number)>>,
  outer: &HashSet<Number>,
) -> HashMap<Number, (Number, Number)> {
  let corner_coords = corner_xy.unwrap_or((0, 0));

  let reference = match maybe_reference {
    Some((a, b, c)) => (*a, *b, *c),
    None => autogen_reference(compute_set, links, outer),
  };
  let (corner, dx, dy) = reference;
  let (cx, cy) = corner_coords;
  let mut coordinates = HashMap::from([(corner, (cx, cy)), (dx, (cx + 1, cy)), (dy, (cx, cy + 1))]);
  let side_len = compute_set.len() / 4;
  let direction_list = [(1, 0), (0, 1), (-1, 0), (-1, -1)];
  let mut current_light = dx;
  let mut current_coordinate = (cx + 1, cy);
  let mut current_direction = 0;
  for current_coord_count in 2..compute_set.len() - 1 {
    let next_light = non_visited_links(&current_light, links, outer)
      .iter()
      .filter(|l| !coordinates.contains_key(l))
      .next()
      .map(|v| *v);

    match next_light {
      Some(light) => {
        let next_coordinate = move_dir(current_coordinate, direction_list[current_direction]);
        coordinates.insert(light, next_coordinate);
        if current_coord_count % side_len == 0 {
          current_direction = (current_direction + 1) % 4
        }
        current_coordinate = next_coordinate;
        current_light = light;
      }
      None => {
        break;
      }
    }
  }

  return coordinates;
}

fn compute_next_reference(
  reference: &(Number, Number, Number),
  compute_set: &HashSet<Number>,
  links: &HashMap<Number, Vec<(Number, Number)>>,
  outer: &HashSet<Number>,
) -> (Number, Number, Number) {
  let (c1, d1x, d1y) = reference;

  let links_x = non_visited_links(d1x, links, outer);
  let links_y = non_visited_links(d1y, links, outer);

  let next_corner = links_x
    .iter()
    .filter(|v| links_y.contains(v) && c1 != *v)
    .next()
    .expect("At least one neighbor");

  let next_1_2 = non_visited_links(next_corner, links, outer)
    .iter()
    .filter(|c| *c != d1x && *c != d1y)
    .map(|c| *c)
    .collect::<Vec<_>>();

  if non_visited_links(&next_1_2[1], links, outer)
    .iter()
    .filter(|v| links_x.contains(v))
    .count()
    == 2
  {
    (*next_corner, next_1_2[1], next_1_2[0])
  } else {
    (*next_corner, next_1_2[0], next_1_2[1])
  }
}

fn merge<K: Hash + Eq + Copy, V: Copy>(
  first_context: &HashMap<K, V>,
  second_context: &HashMap<K, V>,
) -> HashMap<K, V> {
  let mut new_context = HashMap::new();
  for (key, value) in first_context.iter() {
    new_context.insert(*key, *value);
  }
  for (key, value) in second_context.iter() {
    new_context.insert(*key, *value);
  }
  new_context
}

fn main() -> Result<()> {
  let mut data = String::new();
  io::stdin().read_to_string(&mut data)?;

  let links = parser::all_light_links(&data)?
    .into_iter()
    .into_group_map_by(|(from, _)| *from);

  let all = links.iter().map(|(f, _)| *f).collect::<HashSet<_>>();
  let mut visited: HashSet<Number> = HashSet::new();

  let mut distances_edge: HashMap<Number, Number> = HashMap::new();

  let mut distance_edge = 0;

  let mut all_coordinates: HashMap<Number, (Number, Number)> = HashMap::new();

  let last_corner_coord = Some((0, 0));
  let last_reference = None;
  loop {
    let two_three_links = links
      .iter()
      .filter(|(k, _)| !visited.contains(k))
      .filter_map(|(key, chunk)| {
        let link_count = chunk.iter().filter(|(_, v)| !visited.contains(v)).count();
        if link_count < 4 && link_count > 1 {
          Some(*key)
        } else {
          None
        }
      })
      .collect::<HashSet<_>>();

    let cs = compute_coordinates(
      &last_reference,
      &last_corner_coord,
      &two_three_links,
      &links,
      &visited,
    );
    println!("{:#?}", cs);
    all_coordinates = merge(&all_coordinates, &cs);

    for light in two_three_links.iter() {
      distances_edge.insert(*light, distance_edge);
    }

    println!("{}", two_three_links.len() / 4);
    if two_three_links.len() < 1 {
      break;
    }
    distance_edge += 1;
    visited.extend(&two_three_links);
  }

  let remaining = all
    .iter()
    .filter(|v| !visited.contains(v))
    .take(1)
    .collect::<Vec<_>>();

  println!("{:?}", remaining);

  let l1_d = distances_edge.get(&1);
  let l2_d = distances_edge.get(&2);
  let l3_d = distances_edge.get(&3);

  let l2026_d = distances_edge.get(&2026);

  Ok(())
}
