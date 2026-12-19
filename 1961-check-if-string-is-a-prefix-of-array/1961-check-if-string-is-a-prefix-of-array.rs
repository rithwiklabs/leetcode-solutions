impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut res = String::new();
        for w in &words
        {
            res+=w;
            if res == s{
                return true;
            }
        }
        false
    }
}