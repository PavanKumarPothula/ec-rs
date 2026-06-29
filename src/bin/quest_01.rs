ec::solution!(1);

#[allow(unused_variables)]
pub fn part_one(notes: &str) -> Option<String> {
    let (names, instructions) = notes.split_once("\n").unwrap();
    let mut names_slice = names.split(",");
    let names_length = names_slice.clone().count() as u8;
    //println!("names:{names}");
    //println!("instructions:{instructions}");
    //println!("names_length:{names_length}");
    let acc = instructions.trim().split(",").fold(0, |acc: u8, val| {
        let (dir, steps) = val.split_at(1);
        //println!("dir:{dir}");
        //println!("dir:{steps}");
        match dir {
            "L" => acc.saturating_sub(steps.parse::<u8>().unwrap()),
            "R" => u8::min(
                names_length-1,
                acc.saturating_add(steps.parse::<u8>().unwrap()),
            ),
            _ => panic!("WHAT!"),
        }
    });
    //println!("Final Val:{acc}");
    Some(names_slice.nth(acc.into()).unwrap().to_string())
}

#[allow(unused_variables)]
pub fn part_two(notes: &str) -> Option<String> {
    None
}

#[allow(unused_variables)]
pub fn part_three(notes: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec::read_example_file;

    #[test]
    fn test_part_one() {
        let result = part_one(&read_example_file(1, 1));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&read_example_file(1, 2));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_three() {
        let result = part_three(&read_example_file(1, 3));
        assert_eq!(result, None);
    }
}
