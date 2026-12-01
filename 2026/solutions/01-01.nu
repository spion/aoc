#!/usr/bin/env -S nu --stdin

def main [] {
  $in | lines | into int | uniq -c | sort-by count --reverse | take 3 | select value | math product
}
