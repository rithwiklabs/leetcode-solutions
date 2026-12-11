impl Solution {
    pub fn minimum_sum_subarray(nums: Vec<i32>, l: i32, r: i32) -> i32 {
        let mut ans=i32::MAX;
        for i in 0..nums.len()
        {
            let mut temp=0;
            for j in i..nums.len()
            {
                temp+=nums[j];
                let len=j-i+1;
                if len >= l as usize && len <= r as usize && temp>0
                {
                    ans=ans.min(temp);
                }
                if len > r as usize
                {
                    break 
                }
            }
        }
        if ans==i32::MAX { return -1 } else { return ans };
    }
}