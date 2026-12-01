#!/usr/bin/env -S nu --stdin

def main [part: int] {
  let reversed = $part == 1
  $in | lines | into int | uniq -c | sort-by count --reverse=$reversed | take 3 | select value | math product
}
