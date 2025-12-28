use std::fs;
use std::cmp;

fn read_ranges(filename: &str) -> Vec<String> {
    fs::read_to_string(filename)
        .unwrap()  // panic on possible file-reading errors
        .split(',')
        .map(String::from)  // make each slice into a string
        .collect()  // gather them together into a vector
}

fn find_repeateds(min: i64, max: i64, roots: Vec<String>) -> Vec<String> {

    // for root in roots, try each digit, and check that they fit in the range
    //let total_digits = max.to_string().len();

    let mut new_roots: Vec<String> = Vec::new();

    for root in roots {
        for digit in 0..=9 {
            let candidate = format!("{}{}", root, digit);

            // clip min and max and ensure candidate between bounds
            let min_clip = min.to_string()[0..candidate.len()].parse::<i64>().unwrap();
            let max_clip = max.to_string()[0..candidate.len()].parse::<i64>().unwrap();

            let value = candidate.parse::<i64>().unwrap();
            if value >= min_clip && value <= max_clip {
                new_roots.push(candidate);
            }
        }
    }

    return new_roots;
}

fn main(){
    // load ranges
    let rranges = read_ranges("./../input.txt");

    let mut invalid_ids: Vec<i64> = Vec::new();

    for rrange in rranges {
        // get subrange

        let parts: Vec<&str> = rrange.split("-").collect();
        let start = parts[0];
        let end = parts[1];

        let start_digits = start.len();
        let end_digits = end.len();
        // println!("parts: {:?} start_digits: {}, end_digits: {}", parts, start_digits, end_digits);

        let digit_iter = start_digits..=end_digits; // RangeInclusive<usize>

        for n_digits in digit_iter {
            //println!("n_digits: {}", n_digits);
            if n_digits % 2 != 0 {
                // odd number of digits cannot be palindromic
                continue;
            }
            let min = cmp::max(start.parse::<i64>().unwrap(), 10_i64.pow(n_digits as u32 - 1));
            let max = cmp::min(end.parse::<i64>().unwrap(), 10_i64.pow(n_digits as u32) - 1);

            // now call the repeateds function
            // println!("n_digits: {}, min: {}, max: {}", n_digits, min, max);
            let half_digits = n_digits / 2 -1;

            // generate our original candidate roots
            let mut roots: Vec<String> = Vec::new();
            for first_digit in 1..=9 {
                if first_digit >= min.to_string()[0..1].parse::<i64>().unwrap() && first_digit <= max.to_string()[0..1].parse::<i64>().unwrap() {
                    roots.push(format!("{}", first_digit));
                }
            }

            for _ in 1..=half_digits {
                if roots.is_empty() {
                    break;
                } else {
                    // keep iterating
                    roots = find_repeateds(min, max, roots);
                }
            }

            // finalise by doubling roots and checking they are in range
            roots = roots.iter().map(|r| format!("{}{}", r, r)).collect();

            roots.retain(|r| {
                let value = r.parse::<i64>().unwrap();
                value >= start.parse::<i64>().unwrap() && value <= end.parse::<i64>().unwrap()
            });
            // println!("final roots: {:?}", roots);

            // collect valid IDs
            for r in roots {
                invalid_ids.push(r.parse::<i64>().unwrap());
            }
        }

    }

    // println!("invalid IDs: {:?}", invalid_ids);
    // sum them
    let total: i64 = invalid_ids.iter().sum();
    println!("total invalid ID sum: {}", total);
}