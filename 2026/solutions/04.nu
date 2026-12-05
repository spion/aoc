#!/usr/bin/env nu

def solve01 [] {
  let line = $in | split chars | enumerate
  let instructions = $line | where {$in.item != "?"}
  
  1..($line | length) | where {|ins_len|
    let overlap_positions = $instructions
    | update index {$in mod $ins_len}
    | group-by --to-table index
    | get items
    | where { ($in | uniq | length) > 1 }

    ($overlap_positions | length) < 1
  }
  | first
}

def main [] { help main }
def "main part1" [file] { open $file | lines | each { solve01 } | math sum }
def "main part2" [file] { open $file | lines | str join "" | solve01 }
