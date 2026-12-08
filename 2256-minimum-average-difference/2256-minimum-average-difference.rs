impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut ans: i32 =0;
        let mut total: i64 =0;
        let mut left: i64 =0;
        let mut best =i64::MAX;
        for i in &nums
        {
            total+=*i as i64;
        }
        for i in 0..n
        {
            left+=nums[i] as i64;
            let a : i64 = (left/(i+1)as i64);
            let b : i64 = (total-left)/(n-(i)-1).max(1) as i64;
            let diff: i64 = a.abs_diff(b) as i64;
            if diff < best
            {
                best=diff;
                ans=i as i32;
            } 
        }
        ans
    }
}