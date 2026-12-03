#!/usr/bin/env -S nu --stdin

def pt1 [] {
  let lines = $in | lines | each { split chars }

  let line_count = $lines | length
  
  $lines
  | enumerate
  | each {|l|
    $l.item
    | enumerate
    | where $it.item == "#"
    | get index
    | combinations 2
    | where {|c| $l.index + ($c.1 - $c.0) < $line_count }
    | where {|c|
      let next_content = $lines | get ($l.index + ($c.1 - $c.0))
      ($next_content | get $c.0) == "#" and ($next_content | get $c.1) == "#"
    }
    | length
  }
  | math sum
}


def to_coordinates [matrix, symbol] {
  $matrix
  | enumerate
  | each {|l|
    $l.item
    | enumerate
    | where $it.item == $symbol
    | each {|v| {x: $v.index, y: $l.index} }
  }
  | flatten
}

def main [part] {
  let lines = $in | lines | each { split chars }
  def is_pound [x y] {
    if $x < 0 or $y < 0 { return false }
    ($lines | get -o $y | get -o $x) == "#"
  }
  let coord_list = to_coordinates $lines "#" 

  $coord_list
  | combinations 2
  | where {|c|
    ($c.0.x < $c.1.x) and (($c.0.y == $c.1.y) or (($part == 2) and ($c.0.y < $c.1.y)))
  }
  | where {|c|
    let dx = $c.1.x - $c.0.x
    let dy = $c.1.y - $c.0.y

    let x1 = $c.0.x - $dy
    let y1 = $c.0.y + $dx

    let x2 = $c.1.x - $dy
    let y2 = $c.1.y + $dx

    (is_pound $x1 $y1) and (is_pound $x2 $y2)
  }
  | length
}

