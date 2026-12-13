impl Solution {
    fn shift(ch: char, idx: u8) -> char
    {
        (b'a'+(ch as u8 - b'a' + idx ) % 26) as char
    }
    pub fn replace_digits(s: String) -> String {
        let mut ans=String::new();
        let c: Vec<char>=s.chars().collect();
        for i in (0..c.len()).step_by(2)
        {
            ans.push(c[i]);
            if(i+1<c.len())
            {
                ans.push(Self::shift(c[i],c[i+1].to_digit(10).unwrap() as u8));
            }
        }
        ans

    }
}