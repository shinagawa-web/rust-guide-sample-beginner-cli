pub struct Counter {
    pub lines: usize,
    pub chars: usize,
    pub bytes: usize,
}

impl Counter {
    pub fn count(content: &str) -> Counter {
        let lines = content.lines().count();
        let chars = content.len(); 
        let bytes = content.len();
        Counter { lines, chars, bytes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_lines_chars_bytes() {
        let content = "hello\nworld\n";
        let c = Counter::count(content);
        assert_eq!(c.lines, 2);
        assert_eq!(c.chars, 12);
        assert_eq!(c.bytes, 12);
    }

}
