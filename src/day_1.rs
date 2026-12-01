/// Count top
fn solution(input: &[usize]) -> usize {
    type Item = usize;
    type Count = usize;
    let mut tracker = std::collections::HashMap::<Item, Count>::new();

    for item in input {
        tracker
            .entry(*item)
            .and_modify(|i| {
                *i += 1;
            })
            .or_insert(1);
    }

    let tracker = tracker.into_iter().map(|(item, count)| (count, item)).fold(
        // so it's ordered by count
        std::collections::BTreeMap::<Count, Vec<Item>>::new(),
        |mut v, (count, item)| {
            v.entry(count)
                .and_modify(|vec| vec.push(item))
                .or_insert(vec![item]);
            v
        },
    );

    // rev since this is otherwise a min-heap
    // tracker.values().flatten().rev().take(3).product()

    // part 2 asks for the inverse ordering
    tracker.values().flatten().take(3).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_solution_check() {
        let input = TEST_INPUT
            .trim()
            .split('\n')
            .map(str::parse::<usize>)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let result = solution(&input);
        assert_eq!(result, 186276);
    }

    #[test]
    fn actual_solution_check() {
        let input = include_str!("../input/day_1")
            .trim()
            .split('\n')
            .map(str::parse::<usize>)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        dbg!(solution(&input));
        panic!()
    }

    const TEST_INPUT: &str = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
}
