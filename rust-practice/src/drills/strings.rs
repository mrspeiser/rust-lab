pub fn uppercase(input: &str) -> String {
    input.to_uppercase()
}

pub fn lowercase(input: &str) -> String {
    input.to_lowercase()
}

pub fn trim(input: &str) -> String {
    input.trim().to_string()
}

pub fn trim_mut(input: &mut String){
    *input = input.trim().to_string()
}

pub fn normalize(input: &str) -> String {
    lowercase(&trim(&input))
}

pub fn contains(input: &str, term: &str) -> bool {
    input.contains(&term)
}

pub fn replace(input: &str, find: &str, replace: &str) -> String {
    input.replace(&find, &replace).to_string()
}

pub fn append(input: &mut String, suffix: &str){
    input.push_str(suffix)
}

pub fn text_lengths(input: &str) -> (usize, usize) {
    (input.len(), input.chars().count())
}

pub fn split_whitespace(input: &str) -> Vec<&str> {
    input.split_whitespace().collect()
}

pub fn split_words<'a>(input: &'a str, delimiter: &str) -> Vec<&'a str> {
    input.split(delimiter).filter(|word| !word.is_empty()).collect()
}

pub fn join_words(words: &[&str], separator: &str) -> String {
    words.join(&separator).to_string()
}

pub fn reverse(input: &str) -> String {
    input.chars().rev().collect()
}

pub fn first_char(input: &str) -> Option<char> {
    input.chars().next()
}

pub fn parse_integer(input: &str) -> Option<i32>{
    input.parse().ok()
}

pub fn format_label(name: &str, count: usize) -> String {
    format!("{name}: {count} exercises")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uppercase() {
        assert_eq!(uppercase("hello"), "HELLO");
        assert_eq!(uppercase("Rust"), "RUST");
        assert_eq!(uppercase(""), "");
    }

    #[test]
    fn test_lowercase(){
        assert_eq!(lowercase("HELLO"), "hello");
    }

    #[test]
    fn test_replace(){
        assert_eq!(replace("hello there", "there", "world"), "hello world");
        assert_eq!(replace("a-b-c", "-", "/"), "a/b/c");
    }

    #[test]
    fn test_append(){
        let mut s: String = String::from("hello");
        append(&mut s, " world");
        assert_eq!(s, "hello world");
    }

    #[test]
    fn test_text_length(){
        let t1 = "rust";
        let t2 = "é";
        let t3 = "🚀";
        assert_eq!(text_lengths(t1), (4,4));
        assert_eq!(text_lengths(t2), (2, 1));
        assert_eq!(text_lengths(t3), (4, 1));
    }

    #[test]
    fn test_split(){
        let split: Vec<&str> = split_whitespace("hello world");
        assert_eq!(split, ["hello", "world"]);

        let word: &str = "a-b-c";
        let words: Vec<&str> = split_words(&word, "-");
        assert_eq!(words, ["a","b","c"]);

        let word2 = String::from("1/2/3/4/5");
        assert_eq!(split_words(&word2, "/"), ["1","2","3","4","5"])

    }

    #[test]
    fn test_join_words(){
        let joined: String = join_words(&["a","b","c"], "-");
        assert_eq!(joined, "a-b-c");

        let unjoined: Vec<&str> = vec!["123", "abc", "foo bar"];
        let join2: String = join_words(&unjoined, " ");
        assert_eq!(join2, "123 abc foo bar");
    }

}