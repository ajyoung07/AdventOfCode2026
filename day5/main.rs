use std::collections::HashSet;
use std::fs;
use std::io;

fn to_octal(mut x: u64) -> u64 {
    let mut ret = 0;
    let mut place = 1;
    while x > 0 {
        ret += (x % 8) * place;
        place *= 10;
        x /= 8;
    }
    ret
}

fn replace(x: u64, a: &str, b: &str) -> u64 {
    x.to_string().replace(a, b).parse().unwrap()
}

fn main() -> io::Result<()> {
    let content = fs::read_to_string("input.txt")?;
    let buttons: Vec<&str> = content.split_whitespace().collect();

    let mut memo: Vec<HashSet<u64>> = Vec::new();
    let mut seen: HashSet<u64> = HashSet::from([0]);
    memo.push(HashSet::from([0]));

    for i in 0..3 {
        let mut curr = HashSet::new();
        for &value in &memo[i] {
            for &button in &buttons {
                let res = if button == "[oct]" {
                    to_octal(value)
                } else if button == "[bksp]" {
                    value / 10
                } else if button.contains('*') {
                    let a: u64 = button
                        .strip_prefix("[*")
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap()
                        .parse()
                        .unwrap();
                    value * a
                } else if button.contains('/') {
                    let b: u64 = button
                        .strip_prefix("[/")
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap()
                        .parse()
                        .unwrap();
                    value / b
                } else if button.contains("->") {
                    let (a, b) = button
                        .strip_prefix('[')
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap()
                        .split_once("->")
                        .unwrap();
                    replace(value, a, b)
                } else {
                    let a = button
                        .strip_prefix('[')
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap();
                    format!("{value}{a}").parse().unwrap()
                };
                curr.insert(res);
                seen.insert(res);
            }
        }
        memo.push(curr);
    }

    let sum1: u64 = seen.iter().sum();
    println!("Part one answer: {}", sum1);

    let mut memo2: Vec<HashSet<u64>> = Vec::new();
    let mut seen2: HashSet<u64> = HashSet::from([0]);
    memo2.push(HashSet::from([0]));
    let mut i = 0;
    loop {
        let mut curr = HashSet::new();
        for &value in &memo2[i] {
            for &button in &buttons {
                let res = if button == "[oct]" {
                    to_octal(value)
                } else if button == "[bksp]" {
                    value / 10
                } else if button.contains('*') {
                    let a: u64 = button
                        .strip_prefix("[*")
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap()
                        .parse()
                        .unwrap();
                    value * a
                } else if button.contains('/') {
                    let b: u64 = button
                        .strip_prefix("[/")
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap()
                        .parse()
                        .unwrap();
                    value / b
                } else if button.contains("->") {
                    let (a, b) = button
                        .strip_prefix('[')
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap()
                        .split_once("->")
                        .unwrap();
                    replace(value, a, b)
                } else {
                    let a = button
                        .strip_prefix('[')
                        .and_then(|s| s.strip_suffix(']'))
                        .unwrap();
                    format!("{value}{a}").parse().unwrap()
                };
                if res <= 9999 {
                    curr.insert(res);
                    seen2.insert(res);
                } else {
                    curr.insert(value);
                }
            }
        }
        if memo2[i] == curr {
            break;
        }
        i += 1;
        memo2.push(curr);
    }

    let sum2: u64 = seen2.iter().sum();
    println!("Part two answer: {}", sum2);

    Ok(())
}