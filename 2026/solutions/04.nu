#!/usr/bin/env -S nu --stdin

def solve01 [] {
  let line = $in | split chars | enumerate
  let len = $line | length
  let instructions = $line | where {$in.item != "?"}
  
  (1..$len) | where {|in_len|
    let overlap_positions = $instructions
    | each {|i| {pos: ($i.index mod $in_len), item: $i.item}}
    | group-by --to-table pos
    | where {|g| ($g.items | uniq | length) > 1 }

    ($overlap_positions | length) < 1
  }
  | first
}

def main [part] {
  if $part == 1 {
    $in | lines | each { solve01 } | math sum
  } else {
    $in | lines | str join "" | solve01
  }
}
