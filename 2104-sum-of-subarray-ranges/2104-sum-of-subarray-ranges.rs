impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let mut ans:i64 =0;
        for i in 0..nums.len()
        {
            let mut l = nums[i];
            let mut h = nums[i];
            for mut j in i+1..nums.len(){
                l = l.min(nums[j]);
                h = h.max(nums[j]);
                ans += (h-l) as i64;
            }
        }
        ans
    }
}