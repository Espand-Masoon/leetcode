// Solution 1
// fn find_the_difference(s: String, t: String) -> char {
//     let mut s_vec: Vec<char> = s.chars().collect();
//     s_vec.sort();
//     let s_iter = s_vec.into_iter().peekable();
//
//     let mut t_vec: Vec<char> = t.chars().collect();
//     t_vec.sort();
//     let mut t_iter = t_vec.into_iter().peekable();
//
//     for s_char in s_iter {
//         if s_char != *t_iter.peek().unwrap() {
//             return t_iter.next().unwrap();
//         }
//
//         t_iter.next();
//     }
//
//     t_iter.next().unwrap()
// }

// Solution 2
fn find_the_difference(s: String, t: String) -> char {
    let mut accummulator: u8 = 0;
    for char in s.bytes().chain(t.bytes()) {
        accummulator = accummulator ^ char;
    }

    accummulator as char
}

#[cfg(test)]
mod tests {
    use super::find_the_difference;

    #[test]
    fn test_1() {
        let s = String::from("abcd");
        let t = String::from("abcde");
        let output = find_the_difference(s, t);
        assert_eq!(output, 'e');
    }

    #[test]
    fn test_2() {
        let s = String::from("");
        let t = String::from("y");
        let output = find_the_difference(s, t);
        assert_eq!(output, 'y');
    }
}
