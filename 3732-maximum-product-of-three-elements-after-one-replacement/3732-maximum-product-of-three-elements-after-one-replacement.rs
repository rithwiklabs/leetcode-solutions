impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut a:i64=0;
        let mut b:i64=0;
        for mut x  in nums
        {
            x=x.abs();
            if x as i64 > a
            {
                b = a;
                a = x as i64;
            }
            else if x as i64 > b
            {
                b = x as i64;
            }
        }
        a * b * 100_000
    }
}