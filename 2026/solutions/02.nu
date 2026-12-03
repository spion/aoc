#!/usr/bin/env -S nu --stdin

use std repeat

let $map = "roygbv"

def distance [from, to] {
  let d = ($map | str index-of $to) - ($map | str index-of $from)
  if ($d > 0) { $d } else { $d + ($map | str length) }
}

def travel [] {
  $in | zip ($in | skip 1) | each {|x| distance $x.0 $x.1 } | math sum
}


let pt2_optimal_order = $map | str reverse

def main [$part: int] {
  if $part == 1 {
    $in | split chars | travel
  } else {
    $in | split chars | uniq -c | sort-by {|x| $pt2_optimal_order | str index-of $x.value } | each {|v| $v.value | repeat $v.count } | flatten | travel
  }
}


#6362 too low
