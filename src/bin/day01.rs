use aoc25 as aoc_lib;

macro_rules! modulo {
    ($a:expr, $b:expr) => {
        ((($a) % $b) + $b) % $b
    };
}

fn count_rotations(lines: &[String]) -> i64 {
    let (_, count) = lines.iter().fold((50, 0), |(pos, mut count), l| {
        let mut chars = l.chars();
        let sign = match chars.next() {
            Some('L') => -1,
            Some('R') => 1,
            _ => return (pos, count),
        };

        let dist: String = chars.collect();
        let dist: i64 = dist.parse().unwrap();

        let val = pos + dist * sign;
        let new_pos = modulo!(val, 100);

        let num_rotations = dist / 100;
        count += num_rotations.abs();

        if pos != 0 {
            if new_pos == 0 {
                count += 1;
            } else if !(0..100).contains(&val) {
                count -= num_rotations;
                if sign == 1 {
                    count += val / 100;
                } else if sign == -1 {
                    count += val.abs() / 100 + 1;
                }
            }
        }

        (new_pos, count)
    });
    count
}

fn count_zeros(lines: &[String]) -> u64 {
    let (_, count) = lines.iter().fold((50, 0), |(acc, mut count), l| {
        let mut chars = l.chars();
        let sign = match chars.next() {
            Some('L') => -1,
            Some('R') => 1,
            _ => return (acc, count),
        };

        let val: String = chars.collect();
        let val: i64 = val.parse().unwrap();

        let acc = modulo!(acc + val * sign, 100);
        if acc == 0 {
            count += 1;
        }

        (acc, count)
    });
    count
}

fn main() {
    let lines = aoc_lib::read_lines("day01.txt");

    let part_1 = count_zeros(&lines);
    println!("part_1 {part_1}");

    let part_2 = count_rotations(&lines);
    println!("part_2 {part_2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() {
        let lines = aoc_lib::read_lines("day01_sample.txt");
        assert_eq!(count_rotations(&lines), 6);
    }

    #[test]
    fn rotations() {
        assert_eq!(count_rotations(&["L50".to_string(), "R50".to_string()]), 1);
        assert_eq!(count_rotations(&["R50".to_string()]), 1);
        assert_eq!(count_rotations(&["L50".to_string(), "R500".to_string()]), 6);
        assert_eq!(count_rotations(&["L150".to_string()]), 2);
        assert_eq!(count_rotations(&["L50".to_string(), "R400".to_string()]), 5);
        assert_eq!(count_rotations(&["R55".to_string(), "L5".to_string()]), 2);
        assert_eq!(count_rotations(&["R50".to_string(), "R50".to_string()]), 1);
        assert_eq!(count_rotations(&["R150".to_string()]), 2);
        assert_eq!(count_rotations(&["L1000".to_string()]), 10);
        assert_eq!(count_rotations(&["R1000".to_string()]), 10);
        assert_eq!(count_rotations(&["R125".to_string()]), 1);
        assert_eq!(count_rotations(&["L157".to_string()]), 2);
        assert_eq!(count_rotations(&["R280".to_string()]), 3);
    }
}
