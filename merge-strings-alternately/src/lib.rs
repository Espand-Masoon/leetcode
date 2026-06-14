use std::cmp;

pub fn merge_alternately(word1: String, word2: String) -> String {
    let shorter_len: usize = cmp::min(word1.len(), word2.len());
    let mut word1_iter = word1.chars();
    let mut word2_iter = word2.chars();
    let mut output = String::new();

    for _ in 0..shorter_len {
        output.push(word1_iter.next().unwrap());
        output.push(word2_iter.next().unwrap());
    }

    output.push_str(word1_iter.as_str());
    output.push_str(word2_iter.as_str());

    output
}

#[cfg(test)]
mod test {
    use super::merge_alternately;

    #[test]
    fn test_1() {
        let word1 = String::from("abc");
        let word2 = String::from("pqr");
        assert_eq!(merge_alternately(word1, word2), "apbqcr");
    }

    #[test]
    fn test_2() {
        let word1 = String::from("ab");
        let word2 = String::from("pqrs");
        assert_eq!(merge_alternately(word1, word2), "apbqrs");
    }

    #[test]
    fn test_3() {
        let word1 = String::from("abcd");
        let word2 = String::from("pq");
        assert_eq!(merge_alternately(word1, word2), "apbqcd");
    }
}
